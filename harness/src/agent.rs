//! Runs one Claude Code session in headless mode (`claude -p`).

use crate::ledger;
use serde_json::Value;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub struct AgentRun {
    pub label: String,
    pub model: String,
    pub effort: String,
    /// Built-in tools to make available ("" for none).
    pub tools: String,
    pub allowed: Vec<String>,
    pub disallowed: Vec<String>,
    pub mcp_config: Option<PathBuf>,
    pub permission_mode: Option<String>,
    pub prompt: String,
    pub cwd: PathBuf,
    pub timeout: Duration,
}

#[derive(Debug, Default)]
pub struct AgentResult {
    pub ok: bool,
    pub text: String,
    pub raw: String,
    pub num_turns: u64,
    pub duration_ms: u64,
    pub cost_usd: f64,
    /// input, output, cache read, cache write
    pub tokens: [u64; 4],
}

/// Wait time and maximum total wait when the subscription usage limit is reached.
const LIMIT_WAIT: Duration = Duration::from_secs(10 * 60);
const LIMIT_MAX_WAIT: Duration = Duration::from_secs(8 * 60 * 60);

pub fn is_usage_limit(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("hit your") && t.contains("limit")
}

/// Waits until the usage reset. Checks the clock each minute, so a sleep of the computer does not extend the wait.
/// `before_sleep` runs one time, after STATUS.md shows the wait.
fn wait_for_reset(label: &str, why: &str, reset: u64, before_sleep: &dyn Fn()) {
    let start = ledger::now();
    // Without a reset time in the future, measure again after LIMIT_WAIT.
    let until = if reset > start { reset + 120 } else { start + LIMIT_WAIT.as_secs() };
    eprintln!("  [{label}] {why} - waiting until {}", ledger::fmt_time(until));
    ledger::limit_wait(label, until - start, why);
    ledger::set_phase("WAITING", &format!("{why}; waiting until {}", ledger::fmt_time(until)));
    before_sleep();
    while ledger::now() < until {
        std::thread::sleep(Duration::from_secs(60.min(until.saturating_sub(ledger::now()))));
    }
    ledger::clear_rate();
}

/// Before a cycle: measures the usage and waits when a full cycle does not fit below the threshold.
/// `before_sleep` runs at the start of each wait. Err(reason) when `on_usage_limit = "stop"`.
pub fn wait_for_cycle_room(cwd: &std::path::Path, before_sleep: &dyn Fn()) -> Result<(), String> {
    loop {
        if let Err(e) = probe_usage(cwd) {
            eprintln!("  usage check failed, the cycle starts without it: {e}");
            return Ok(());
        }
        let Some((why, reset)) = ledger::no_room_for_cycle() else { return Ok(()) };
        if ledger::stop_on_limit() {
            return Err(why);
        }
        wait_for_reset("cycle-start", &why, reset, before_sleep);
    }
}

/// Runs the agent and records it in the ledger.
/// At the usage limit: with `on_usage_limit = "stop"` it marks the limit and returns at once;
/// otherwise it waits and runs the agent again.
pub fn run(a: &AgentRun) -> AgentResult {
    // Usage threshold from harness.toml: wait for the reset (or stop) before the call.
    while let Some((why, reset)) = ledger::over_threshold() {
        if ledger::stop_on_limit() {
            ledger::mark_limit_hit();
            ledger::limit_wait(&a.label, 0, &why);
            return AgentResult { text: format!("STOPPED: {why}"), ..Default::default() };
        }
        // No commit here: the cycle is not complete, and the players run in parallel.
        wait_for_reset(&a.label, &why, reset, &|| {});
        ledger::set_phase("RUNNING", &a.label);
    }
    let start = ledger::now();
    let mut waited = Duration::ZERO;
    loop {
        let r = run_once(a);
        let limited = !r.ok && is_usage_limit(&r.text);
        if limited && ledger::stop_on_limit() {
            ledger::mark_limit_hit();
            ledger::limit_wait(&a.label, 0, &r.text);
        }
        if !limited || ledger::stop_on_limit() || waited >= LIMIT_MAX_WAIT {
            ledger::agent_call(
                &a.label, &a.model, &a.effort, start, r.ok, r.cost_usd, r.duration_ms, r.num_turns, r.tokens, waited.as_secs(),
            );
            return r;
        }
        eprintln!("  [{}] usage limit: {} - waiting {} min", a.label, r.text.trim(), LIMIT_WAIT.as_secs() / 60);
        ledger::limit_wait(&a.label, LIMIT_WAIT.as_secs(), &r.text);
        ledger::set_phase("WAITING", &format!("{} (usage limit: {})", a.label, r.text.trim()));
        std::thread::sleep(LIMIT_WAIT);
        waited += LIMIT_WAIT;
        ledger::set_phase("RUNNING", &a.label);
    }
}

fn run_once(a: &AgentRun) -> AgentResult {
    let mut cmd = Command::new("claude");
    cmd.arg("-p")
        .args(["--model", &a.model])
        .args(["--effort", &a.effort])
        .args(["--output-format", "stream-json"])
        .arg("--verbose")
        .arg("--no-session-persistence")
        .args(["--tools", &a.tools]);
    if !a.allowed.is_empty() {
        cmd.arg("--allowedTools").arg(a.allowed.join(","));
    }
    if !a.disallowed.is_empty() {
        cmd.arg("--disallowedTools").arg(a.disallowed.join(","));
    }
    if let Some(m) = &a.mcp_config {
        cmd.arg("--mcp-config").arg(m).arg("--strict-mcp-config");
    }
    if let Some(p) = &a.permission_mode {
        cmd.args(["--permission-mode", p]);
    }
    cmd.current_dir(&a.cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());

    eprintln!("  [{}] start ({} / {})", a.label, a.model, a.effort);
    let start = Instant::now();
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => return AgentResult { text: format!("cannot start claude: {e}"), ..Default::default() },
    };
    // The prompt goes in on stdin, so no tool list can swallow it.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(a.prompt.as_bytes());
    }
    let mut out = child.stdout.take().expect("stdout");
    let mut err = child.stderr.take().expect("stderr");
    let out_t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = out.read_to_string(&mut s);
        s
    });
    let err_t = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = err.read_to_string(&mut s);
        s
    });

    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() > a.timeout => {
                let _ = child.kill();
                let _ = child.wait();
                timed_out = true;
                break;
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(500)),
            Err(_) => break,
        }
    }
    let raw = out_t.join().unwrap_or_default();
    let stderr = err_t.join().unwrap_or_default();

    let mut res = AgentResult { raw: raw.clone(), duration_ms: start.elapsed().as_millis() as u64, ..Default::default() };
    if timed_out {
        res.text = format!("TIMEOUT after {} s", a.timeout.as_secs());
    } else if let Some(v) = parse_stream(&raw) {
        res.text = v.get("result").and_then(Value::as_str).unwrap_or("").to_string();
        res.ok = !v.get("is_error").and_then(Value::as_bool).unwrap_or(true);
        res.num_turns = v.get("num_turns").and_then(Value::as_u64).unwrap_or(0);
        res.cost_usd = v.get("total_cost_usd").and_then(Value::as_f64).unwrap_or(0.0);
        let usage = v.get("usage").cloned().unwrap_or(Value::Null);
        let tok = |k: &str| usage.get(k).and_then(Value::as_u64).unwrap_or(0);
        res.tokens = [
            tok("input_tokens"),
            tok("output_tokens"),
            tok("cache_read_input_tokens"),
            tok("cache_creation_input_tokens"),
        ];
    } else {
        res.text = format!("no JSON from claude.\nstdout: {}\nstderr: {}", raw.trim(), stderr.trim());
    }
    eprintln!(
        "  [{}] done: ok={} turns={} time={}s",
        a.label,
        res.ok,
        res.num_turns,
        res.duration_ms / 1000
    );
    res
}

/// One very small Haiku call that only measures the subscription usage. Writes one "usage" line.
pub fn probe_usage(cwd: &std::path::Path) -> Result<ledger::RateInfo, String> {
    let r = run_once(&AgentRun {
        label: "usage-probe".into(),
        model: "haiku".into(),
        effort: "low".into(),
        tools: String::new(),
        allowed: vec![],
        disallowed: vec![],
        mcp_config: None,
        permission_mode: None,
        prompt: "Reply with the single word ok.".into(),
        cwd: cwd.to_path_buf(),
        timeout: Duration::from_secs(120),
    });
    let rate = ledger::rate().ok_or_else(|| format!("no rate_limit_event in the output: {}", r.text))?;
    ledger::record_usage(&rate);
    Ok(rate)
}

/// Reads a stream-json transcript: stores the newest rate-limit values and returns the final result line.
fn parse_stream(raw: &str) -> Option<Value> {
    let mut result = None;
    for line in raw.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else { continue };
        match v.get("type").and_then(Value::as_str) {
            Some("result") => result = Some(v),
            Some("rate_limit_event") => {
                if let Some(info) = rate_info(&v) {
                    ledger::update_rate(info);
                }
            }
            _ => {}
        }
    }
    result
}

fn rate_info(v: &Value) -> Option<ledger::RateInfo> {
    let w = v.get("rate_limit_info")?.get("unifiedWindows")?;
    let num = |k: &str, f: &str| w.get(k).and_then(|x| x.get(f)).and_then(Value::as_f64);
    Some(ledger::RateInfo {
        session_util: num("five_hour", "utilization")?,
        session_reset: num("five_hour", "resetsAt").unwrap_or(0.0) as u64,
        week_util: num("seven_day", "utilization").unwrap_or(0.0),
        week_reset: num("seven_day", "resetsAt").unwrap_or(0.0) as u64,
        at: ledger::now(),
    })
}

#[cfg(test)]
mod tests {
    use super::{is_usage_limit, rate_info};
    use serde_json::json;

    #[test]
    fn reads_rate_limit_event() {
        let v = json!({"type":"rate_limit_event","rate_limit_info":{"status":"allowed","unifiedWindows":{
            "five_hour":{"utilization":0.17,"resetsAt":1797171000,"status":"allowed"},
            "seven_day":{"utilization":0.62,"resetsAt":1797303600,"status":"allowed"}}}});
        let r = rate_info(&v).expect("rate info");
        assert!((r.session_util - 0.17).abs() < 1e-9);
        assert_eq!(r.session_reset, 1_797_171_000);
        assert!((r.week_util - 0.62).abs() < 1e-9);
    }

    #[test]
    fn detects_usage_limit() {
        assert!(is_usage_limit("You've hit your 5-hour limit · resets 12:40pm (Europe/Berlin)"));
        assert!(!is_usage_limit("## Result\nAll fine."));
    }
}
