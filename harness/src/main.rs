//! Brassblight development harness.
//!
//! Usage (from the repository root): cargo run -p brassblight-harness --release [-- run|status|usage]
//!   run (default): run cycles.  status: rewrite STATUS.md only.  usage: show the subscription usage.
//! Reads harness.toml, runs cycles, and stops at the human gate.

mod agent;
mod config;
mod ledger;
mod prompts;

use agent::{AgentRun, run as run_agent};
use config::Config;
use serde_json::{Value, json};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The asset orchestra (artists, reviewers, screenshots) is not built yet.
const ASSET_ORCHESTRA_READY: bool = false;

/// Paths that no agent may change. The harness reverts them after the builder.
const PROTECTED: [&str; 5] = ["harness", "harness.toml", "docs", "next-steps.md", "tools"];

fn main() {
    let root = std::env::current_dir().expect("cwd");
    if !root.join("harness.toml").exists() {
        eprintln!("Run the harness from the repository root (harness.toml not found).");
        std::process::exit(2);
    }
    let cfg = match Config::load(&root.join("harness.toml")) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("config error: {e}");
            std::process::exit(2);
        }
    };
    let limits = ledger::BudgetLimits {
        usd_per_run: cfg.budget.max_usd_per_run,
        usd_per_day: cfg.budget.max_usd_per_day,
        hours_per_run: cfg.budget.max_hours_per_run,
        session_percent: cfg.budget.max_session_percent,
        week_percent: cfg.budget.max_week_percent,
    };
    // Commands that do not start a run.
    match std::env::args().nth(1).as_deref() {
        None | Some("run") => {}
        Some("status") => {
            ledger::init_view(&root, cfg.budget.stop_on_limit(), limits);
            ledger::set_phase("STOPPED", "the harness is not running");
            println!("STATUS.md written.");
            return;
        }
        Some("usage") => {
            ledger::init_view(&root, cfg.budget.stop_on_limit(), limits);
            match agent::probe_usage(&root) {
                Ok(r) => {
                    ledger::set_phase("STOPPED", "the harness is not running");
                    println!("session (5 h): {:.0}%  resets {}", r.session_util * 100.0, ledger::fmt_time(r.session_reset));
                    println!("week (7 d):    {:.0}%  resets {}", r.week_util * 100.0, ledger::fmt_time(r.week_reset));
                    match ledger::over_threshold() {
                        Some((why, reset)) => println!("THRESHOLD REACHED: {why}. A run would wait until {}.", ledger::fmt_time(reset)),
                        None => match ledger::no_room_for_cycle() {
                            Some((why, reset)) => println!("NO ROOM FOR A CYCLE: {why}. A run would wait until {}.", ledger::fmt_time(reset)),
                            None => println!("A full cycle fits: a run would start now."),
                        },
                    }
                }
                Err(e) => {
                    eprintln!("usage probe failed: {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        Some(other) => {
            eprintln!("unknown command '{other}'. Use: run (default), status, usage");
            std::process::exit(2);
        }
    }
    // STATUS.md and the ledger may change between runs (status/usage commands); they are committed with the run.
    let dirty = git(&root, &["status", "--porcelain"]).map(|s| {
        s.lines().filter(|l| !l.ends_with("STATUS.md") && !l.ends_with("runs/ledger.jsonl")).collect::<Vec<_>>().join("\n")
    });
    match dirty {
        Ok(s) if s.trim().is_empty() => {}
        Ok(s) => {
            eprintln!("The working tree is not clean. Commit or stash these changes first:\n{s}");
            std::process::exit(2);
        }
        Err(e) => {
            eprintln!("git error: {e}");
            std::process::exit(2);
        }
    }

    ledger::init(&root, cfg.budget.stop_on_limit(), limits);

    let mut no_progress = 0;
    let mut stop_reason = String::new();
    for i in 1..=cfg.run.max_cycles {
        if let Some(reason) = ledger::budget_exceeded() {
            stop_reason = reason;
            break;
        }
        let cycle = next_cycle_number(&root);
        ledger::announce_cycle(cycle);
        let save = || {
            if let Err(e) = commit_status(&root, cfg.run.push, &format!("status: cycle {cycle:04} waits for the usage limit")) {
                eprintln!("could not commit the status before the wait: {e}");
            }
        };
        if let Err(reason) = agent::wait_for_cycle_room(&root, &save) {
            stop_reason = reason;
            break;
        }
        ledger::set_cycle(cycle);
        ledger::set_phase("RUNNING", "starting");
        eprintln!("\n=== cycle {cycle:04} ({i}/{}) ===", cfg.run.max_cycles);
        let outcome = match run_cycle(&root, &cfg, cycle) {
            Ok(o) => o,
            Err(e) => {
                let reason = if ledger::limit_hit() {
                    let _ = restore_game(&root);
                    ledger::cycle_done("usage_limit", "");
                    format!("usage limit reached in cycle {cycle:04} (on_usage_limit = \"stop\"); game changes of this cycle were reverted")
                } else {
                    format!("cycle {cycle:04} stopped: {}", e.lines().next().unwrap_or(""))
                };
                eprintln!("\nSTOP: {reason}\n{e}");
                eprintln!("See runs/cycle-{cycle:04}/ and STATUS.md for details.");
                stop_run(&root, &cfg, &reason);
                std::process::exit(1);
            }
        };
        match outcome.game_changed {
            Some(false) => no_progress += 1,
            Some(true) => no_progress = 0,
            None => {}
        }
        if no_progress >= cfg.limits.stop_after_no_progress {
            stop_reason = format!("{no_progress} cycles in a row without game changes");
            break;
        }
        if i % cfg.run.human_gate_every == 0 || i == cfg.run.max_cycles {
            stop_reason = format!("human gate after {i} cycles: read STATUS.md and next-steps.md, then run the harness again");
            break;
        }
    }
    eprintln!("\nSTOP: {stop_reason}");
    stop_run(&root, &cfg, &stop_reason);
}

/// Writes the final STATUS.md and commits/pushes it, so the human can see why the run stopped.
fn stop_run(root: &Path, cfg: &Config, reason: &str) {
    ledger::run_stop(reason);
    let dirty = git(root, &["status", "--porcelain"]).map(|s| !s.trim().is_empty()).unwrap_or(false);
    if dirty && let Err(e) = commit(root, cfg, 0, &format!("status: run stopped: {reason}"), false) {
        eprintln!("could not commit the final status: {e}");
    }
}

/// Reverts uncommitted game changes only. The ledger, STATUS.md and runs/ stay.
fn restore_game(root: &Path) -> Result<(), String> {
    git(root, &["checkout", "HEAD", "--", "game", "assets", "Cargo.toml", "Cargo.lock"])?;
    git(root, &["clean", "-fd", "--", "game", "assets"])?;
    Ok(())
}

fn limit_check() -> Result<(), String> {
    if ledger::limit_hit() { Err("usage limit reached".into()) } else { Ok(()) }
}

struct CycleOutcome {
    /// None if the builder did not run.
    game_changed: Option<bool>,
}

fn run_cycle(root: &Path, cfg: &Config, cycle: u32) -> Result<CycleOutcome, String> {
    let dir = root.join(format!("runs/cycle-{cycle:04}"));
    fs::create_dir_all(dir.join("reports")).map_err(|e| e.to_string())?;
    fs::create_dir_all(dir.join("sessions")).map_err(|e| e.to_string())?;
    let timeout = Duration::from_secs(cfg.limits.agent_timeout_minutes * 60);
    let mut summary = format!("# Cycle {cycle:04}\n\n");

    // 1. Build
    let previous = fs::read_to_string(root.join("next-steps.md")).unwrap_or_default();
    let game_changed = if previous.trim().is_empty() {
        summary += "## Build\nSkipped: no next-steps.md yet.\n\n";
        eprintln!("build: skipped (no next-steps.md)");
        None
    } else {
        let _ = fs::write(dir.join("next-steps-built.md"), &previous);
        ledger::set_phase("RUNNING", "builder");
        match build(root, cfg, &dir, &previous, timeout) {
            Ok(text) => {
                let changed = !git(root, &["status", "--porcelain", "--", "game", "assets", "Cargo.toml", "Cargo.lock"])?
                    .trim()
                    .is_empty();
                summary += &format!("## Build\nPassed the gate. Game changed: {changed}.\n\n{text}\n\n");
                Some(changed)
            }
            Err(e) => {
                limit_check()?;
                restore_game(root)?;
                summary += &format!("## Build\nFAILED. Reverted to the last good commit.\n\n{e}\n");
                let _ = fs::write(dir.join("summary.md"), &summary);
                ledger::cycle_done("build_failed", "");
                ledger::write_status();
                commit(root, cfg, cycle, &format!("cycle {cycle:04}: build failed, reverted"), false)?;
                return Err(format!("build failed after all retries: {e}"));
            }
        }
    };

    // 2. Director
    let (orchestra, reason) = if ASSET_ORCHESTRA_READY && root.join("game/render").exists() {
        director(root, cfg, &summary, timeout)
    } else {
        ("logic".to_string(), "The asset orchestra is not implemented yet. Only the logic orchestra is available.".to_string())
    };
    let _ = fs::write(dir.join("director.md"), format!("# Director\n\nOrchestra: {orchestra}\n\nReason: {reason}\n"));
    summary += &format!("## Director\nOrchestra: **{orchestra}**. {reason}\n\n");
    eprintln!("director: {orchestra}");
    if orchestra != "logic" {
        return Err("the asset orchestra is not implemented yet".into());
    }

    // 3. Logic orchestra
    ledger::set_phase("RUNNING", &format!("{} player agents", cfg.logic.player_agents));
    let (metrics, reports) = logic_orchestra(root, cfg, &dir, cycle, timeout)?;
    limit_check()?;
    summary += &format!("## Players\n```json\n{}\n```\n\n", serde_json::to_string_pretty(&metrics["totals"]).unwrap_or_default());

    // 4. Logic lead
    eprintln!("logic lead: planning the next step");
    ledger::set_phase("RUNNING", "logic lead");
    let design = fs::read_to_string(root.join("docs/DESIGN.md")).unwrap_or_default();
    let prev_text = if previous.trim().is_empty() { "(none: this is the first cycle)".to_string() } else { previous };
    let lead = run_agent(&AgentRun {
        label: "logic-lead".into(),
        model: cfg.logic.lead_model.clone(),
        effort: cfg.logic.lead_effort.clone(),
        tools: "Read,Glob,Grep".into(),
        allowed: vec!["Read".into(), "Glob".into(), "Grep".into()],
        disallowed: vec![],
        mcp_config: None,
        permission_mode: None,
        prompt: prompts::logic_lead(
            &design,
            &serde_json::to_string_pretty(&metrics).unwrap_or_default(),
            &reports,
            &prev_text,
        ),
        cwd: root.to_path_buf(),
        timeout,
    });
    let _ = fs::write(dir.join("logic-lead.json"), &lead.raw);
    limit_check()?;
    let steps = extract_next_steps(&lead.text)
        .ok_or_else(|| format!("the logic lead gave no next steps:\n{}", lead.text))?;
    fs::write(root.join("next-steps.md"), &steps).map_err(|e| e.to_string())?;
    let title = steps.lines().next().unwrap_or("").trim_start_matches('#').trim().to_string();
    summary += &format!("## Next step\n{title}\n\nSee next-steps.md.\n");
    fs::write(dir.join("summary.md"), &summary).map_err(|e| e.to_string())?;

    // 5. Commit
    let short = title.trim_start_matches("Next step:").trim();
    ledger::cycle_done("ok", short);
    ledger::set_phase("RUNNING", "commit");
    commit(root, cfg, cycle, &format!("cycle {cycle:04}: {orchestra}: {short}"), true)?;
    Ok(CycleOutcome { game_changed })
}

fn build(root: &Path, cfg: &Config, dir: &Path, steps: &str, timeout: Duration) -> Result<String, String> {
    let mut errors: Option<String> = None;
    for attempt in 1..=cfg.builder.max_retries + 1 {
        eprintln!("build: attempt {attempt}");
        let r = run_agent(&AgentRun {
            label: format!("builder-{attempt}"),
            model: cfg.builder.model.clone(),
            effort: cfg.builder.effort.clone(),
            tools: "Read,Glob,Grep,Edit,Write,Bash".into(),
            allowed: [
                "Read", "Glob", "Grep", "Edit", "Write",
                "Bash(cargo build *)", "Bash(cargo test *)", "Bash(cargo check *)",
                "Bash(cargo fmt *)", "Bash(cargo clippy *)", "Bash(cargo run *)",
                "Bash(ls *)", "Bash(mkdir *)",
            ]
            .map(String::from)
            .to_vec(),
            disallowed: ["Edit(harness/**)", "Write(harness/**)", "Edit(docs/**)", "Write(docs/**)", "Edit(harness.toml)", "Write(harness.toml)", "Edit(next-steps.md)", "Write(next-steps.md)", "Edit(tools/**)", "Write(tools/**)"]
                .map(String::from)
                .to_vec(),
            mcp_config: None,
            permission_mode: Some("acceptEdits".into()),
            prompt: prompts::builder(steps, errors.as_deref()),
            cwd: root.to_path_buf(),
            timeout,
        });
        let _ = fs::write(dir.join(format!("build-attempt-{attempt}.md")), &r.text);
        let _ = fs::write(dir.join(format!("build-attempt-{attempt}.json")), &r.raw);
        if ledger::limit_hit() {
            return Err("usage limit reached".into());
        }
        let reverted = enforce_protected(root)?;
        if !reverted.is_empty() {
            eprintln!("build: reverted changes to protected paths: {reverted:?}");
        }
        match gate(root) {
            Ok(()) => {
                eprintln!("build: gate passed");
                return Ok(r.text);
            }
            Err(e) => {
                eprintln!("build: gate failed");
                let _ = fs::write(dir.join(format!("gate-attempt-{attempt}.log")), &e);
                errors = Some(e);
            }
        }
    }
    Err(errors.unwrap_or_default())
}

/// cargo build + cargo clippy (no warnings) + cargo test. Returns the end of the output on failure.
fn gate(root: &Path) -> Result<(), String> {
    for args in [
        &["build", "--workspace"][..],
        &["clippy", "--workspace", "--all-targets", "--", "-D", "warnings"][..],
        &["test", "--workspace"][..],
    ] {
        let out = Command::new("cargo").args(args).current_dir(root).output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            let tail: Vec<&str> = text.lines().rev().take(80).collect();
            return Err(format!("cargo {} failed:\n{}", args.join(" "), tail.into_iter().rev().collect::<Vec<_>>().join("\n")));
        }
    }
    Ok(())
}

fn enforce_protected(root: &Path) -> Result<Vec<String>, String> {
    let status = git(root, &[&["status", "--porcelain", "--"][..], &PROTECTED[..]].concat())?;
    let mut reverted = Vec::new();
    for line in status.lines() {
        let path = line.get(3..).unwrap_or("").trim().to_string();
        if line.starts_with("??") {
            git(root, &["clean", "-fd", "--", &path])?;
        } else {
            git(root, &["checkout", "HEAD", "--", &path])?;
        }
        reverted.push(path);
    }
    Ok(reverted)
}

fn director(root: &Path, cfg: &Config, summary: &str, timeout: Duration) -> (String, String) {
    let r = run_agent(&AgentRun {
        label: "director".into(),
        model: cfg.director.model.clone(),
        effort: cfg.director.effort.clone(),
        tools: "Read,Glob,Grep".into(),
        allowed: vec!["Read".into(), "Glob".into(), "Grep".into()],
        disallowed: vec![],
        mcp_config: None,
        permission_mode: None,
        prompt: format!(
            "You are the director of the BRASSBLIGHT harness. Choose the orchestra for this cycle: logic or assets.
Read next-steps.md, assets/manifest.toml and the latest runs/ folder. Prefer assets when many entities have
status needs-sprite; prefer logic when the gameplay has problems; else alternate.
Answer with ONLY one line: `logic: <reason>` or `assets: <reason>`.\n\nThis cycle so far:\n{summary}"
        ),
        cwd: root.to_path_buf(),
        timeout,
    });
    let line = r.text.trim().lines().last().unwrap_or("").trim().trim_matches('`').to_string();
    match line.split_once(':') {
        Some((o, why)) if o.trim() == "assets" || o.trim() == "logic" => (o.trim().to_string(), why.trim().to_string()),
        _ => ("logic".into(), format!("Director answer unclear, default logic: {line}")),
    }
}

fn logic_orchestra(root: &Path, cfg: &Config, dir: &Path, cycle: u32, timeout: Duration) -> Result<(Value, String), String> {
    eprintln!("logic: building the headless game");
    let out = Command::new("cargo")
        .args(["build", "--release", "-p", "brassblight-headless"])
        .current_dir(root)
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(format!("headless build failed:\n{}", String::from_utf8_lossy(&out.stderr)));
    }
    let bin = root.join("target/release/brassblight-headless");
    let seeds = cfg.seeds_for_cycle(cycle);
    let tools = ["observe", "actions", "act", "log"].map(|t| format!("mcp__brassblight__{t}")).to_vec();

    let results: Vec<(u32, u64, PathBuf, agent::AgentResult)> = std::thread::scope(|s| {
        let handles: Vec<_> = seeds
            .iter()
            .enumerate()
            .map(|(i, seed)| {
                let id = i as u32 + 1;
                let seed = *seed;
                let sess = dir.join(format!("sessions/p{id}"));
                let tools = tools.clone();
                let bin = bin.clone();
                s.spawn(move || {
                    fs::create_dir_all(&sess).expect("session dir");
                    let mcp = json!({ "mcpServers": { "brassblight": {
                        "command": bin,
                        "args": [
                            "--seed", seed.to_string(),
                            "--log", sess.join("log.jsonl"),
                            "--max-calls", cfg.limits.max_agent_turns.to_string(),
                            "--max-actions", cfg.logic.max_turns_per_session.to_string(),
                        ]
                    }}});
                    let mcp_path = sess.join("mcp.json");
                    fs::write(&mcp_path, serde_json::to_string_pretty(&mcp).expect("json")).expect("mcp.json");
                    let r = run_agent(&AgentRun {
                        label: format!("player-{id}"),
                        model: cfg.logic.player_model.clone(),
                        effort: cfg.logic.player_effort.clone(),
                        tools: String::new(),
                        allowed: tools,
                        disallowed: vec![],
                        mcp_config: Some(mcp_path),
                        permission_mode: None,
                        prompt: prompts::player(id, seed, cfg.limits.max_agent_turns),
                        cwd: sess.clone(),
                        timeout,
                    });
                    let _ = fs::write(sess.join("claude.json"), &r.raw);
                    (id, seed, sess, r)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("player thread")).collect()
    });

    let mut reports = String::new();
    let mut sessions = Vec::new();
    for (id, seed, sess, r) in &results {
        let m = session_metrics(&sess.join("log.jsonl"));
        let header = format!(
            "<!-- player {id} | seed {seed} | ok {} | agent turns {} | {} s -->\n",
            r.ok,
            r.num_turns,
            r.duration_ms / 1000
        );
        let _ = fs::write(dir.join(format!("reports/player-{id}.md")), format!("{header}{}", r.text));
        reports += &format!("\n--- player {id} (seed {seed}, log: runs/cycle-{cycle:04}/sessions/p{id}/log.jsonl) ---\n{}\n", r.text);
        let mut m = m;
        m["player"] = json!(id);
        m["seed"] = json!(seed);
        m["agent_ok"] = json!(r.ok);
        m["agent_turns"] = json!(r.num_turns);
        m["agent_seconds"] = json!(r.duration_ms / 1000);
        sessions.push(m);
    }
    let sum = |k: &str| sessions.iter().map(|m| m[k].as_u64().unwrap_or(0)).sum::<u64>();
    let metrics = json!({
        "cycle": cycle,
        "totals": {
            "sessions": sessions.len(),
            "agents_ok": sessions.iter().filter(|m| m["agent_ok"] == json!(true)).count(),
            "actions": sum("actions"),
            "rejected_actions": sum("rejected"),
            "limit_reached": sessions.iter().filter(|m| m["limit_reached"] == json!(true)).count(),
            "max_round": sessions.iter().map(|m| m["max_round"].as_u64().unwrap_or(0)).max().unwrap_or(0),
        },
        "sessions": sessions,
    });
    fs::write(dir.join("metrics.json"), serde_json::to_string_pretty(&metrics).unwrap_or_default()).map_err(|e| e.to_string())?;
    Ok((metrics, reports))
}

fn session_metrics(log: &Path) -> Value {
    let text = fs::read_to_string(log).unwrap_or_default();
    let (mut actions, mut rejected, mut max_round, mut limit) = (0u64, 0u64, 0u64, false);
    let mut kinds = serde_json::Map::new();
    for line in text.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        match v["type"].as_str() {
            Some("act") => {
                actions += 1;
                if v["ok"] != json!(true) {
                    rejected += 1;
                }
                max_round = max_round.max(v["round"].as_u64().unwrap_or(0));
                let kind = v["action"].as_str().unwrap_or("").split_whitespace().next().unwrap_or("").to_string();
                let n = kinds.get(&kind).and_then(Value::as_u64).unwrap_or(0);
                kinds.insert(kind, json!(n + 1));
            }
            Some("limit") => limit = true,
            _ => {}
        }
    }
    json!({ "actions": actions, "rejected": rejected, "max_round": max_round, "limit_reached": limit, "action_kinds": kinds })
}

fn extract_next_steps(text: &str) -> Option<String> {
    let start = text.find("# Next step")?;
    let body = text[start..].trim().trim_end_matches("```").trim();
    Some(format!("{body}\n"))
}

fn commit(root: &Path, cfg: &Config, cycle: u32, msg: &str, tag: bool) -> Result<(), String> {
    git(root, &["add", "-A"])?;
    git(root, &["commit", "-q", "-m", msg])?;
    let tag_name = format!("cycle-{cycle:04}");
    if tag {
        git(root, &["tag", "-f", &tag_name])?;
    }
    if cfg.run.push {
        git(root, &["push", "-q"])?;
        if tag {
            git(root, &["push", "-q", "-f", "origin", &tag_name])?;
        }
    }
    eprintln!("git: {msg}");
    Ok(())
}

/// Commits only STATUS.md and the ledger, and pushes all local commits. Other changed files stay as they are.
fn commit_status(root: &Path, push: bool, msg: &str) -> Result<(), String> {
    let files = ["STATUS.md", "runs/ledger.jsonl"];
    git(root, &[&["add", "--"][..], &files[..]].concat())?;
    if !git(root, &[&["status", "--porcelain", "--"][..], &files[..]].concat())?.trim().is_empty() {
        git(root, &[&["commit", "-q", "-m", msg, "--"][..], &files[..]].concat())?;
        eprintln!("git: {msg}");
    }
    if push {
        git(root, &["push", "-q"])?;
    }
    Ok(())
}

fn next_cycle_number(root: &Path) -> u32 {
    fs::read_dir(root.join("runs"))
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().to_str()?.strip_prefix("cycle-")?.parse::<u32>().ok())
                .max()
                .unwrap_or(0)
        })
        .unwrap_or(0)
        + 1
}

fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git").args(args).current_dir(root).output().map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(format!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()))
    }
}

#[cfg(test)]
mod tests {
    use super::{commit_status, git};
    use std::fs;

    #[test]
    fn status_commit_leaves_other_changes() {
        let root = std::env::temp_dir().join(format!("brassblight-harness-test-{}", std::process::id()));
        fs::create_dir_all(root.join("runs")).unwrap();
        git(&root, &["init", "-q"]).unwrap();
        for (k, v) in [("user.name", "test"), ("user.email", "test@example.invalid"), ("commit.gpgsign", "false")] {
            git(&root, &["config", k, v]).unwrap();
        }
        fs::write(root.join("game.txt"), "old").unwrap();
        git(&root, &["add", "-A"]).unwrap();
        git(&root, &["commit", "-q", "-m", "start"]).unwrap();

        fs::write(root.join("STATUS.md"), "waiting").unwrap();
        fs::write(root.join("runs/ledger.jsonl"), "{}\n").unwrap();
        fs::write(root.join("game.txt"), "new").unwrap();
        git(&root, &["add", "game.txt"]).unwrap();
        commit_status(&root, false, "status: test").unwrap();
        assert_eq!(git(&root, &["show", "--format=%s", "--name-only", "HEAD"]).unwrap(), "status: test\n\nSTATUS.md\nruns/ledger.jsonl\n");
        assert_eq!(git(&root, &["status", "--porcelain"]).unwrap(), "M  game.txt\n");

        // Without changes there is no new commit and no error.
        commit_status(&root, false, "status: again").unwrap();
        assert_eq!(git(&root, &["log", "--format=%s", "-1"]).unwrap(), "status: test\n");
        fs::remove_dir_all(&root).unwrap();
    }
}
