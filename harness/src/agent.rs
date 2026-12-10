//! Runs one Claude Code session in headless mode (`claude -p`).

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
}

/// Wait time and maximum total wait when the subscription usage limit is reached.
const LIMIT_WAIT: Duration = Duration::from_secs(10 * 60);
const LIMIT_MAX_WAIT: Duration = Duration::from_secs(8 * 60 * 60);

pub fn is_usage_limit(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains("hit your") && t.contains("limit")
}

/// Runs the agent. If the usage limit is reached, waits and runs it again.
pub fn run(a: &AgentRun) -> AgentResult {
    let mut waited = Duration::ZERO;
    loop {
        let r = run_once(a);
        if r.ok || !is_usage_limit(&r.text) || waited >= LIMIT_MAX_WAIT {
            return r;
        }
        eprintln!("  [{}] usage limit: {} - waiting {} min", a.label, r.text.trim(), LIMIT_WAIT.as_secs() / 60);
        std::thread::sleep(LIMIT_WAIT);
        waited += LIMIT_WAIT;
    }
}

fn run_once(a: &AgentRun) -> AgentResult {
    let mut cmd = Command::new("claude");
    cmd.arg("-p")
        .args(["--model", &a.model])
        .args(["--effort", &a.effort])
        .args(["--output-format", "json"])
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
    } else if let Ok(v) = serde_json::from_str::<Value>(raw.trim()) {
        res.text = v.get("result").and_then(Value::as_str).unwrap_or("").to_string();
        res.ok = !v.get("is_error").and_then(Value::as_bool).unwrap_or(true);
        res.num_turns = v.get("num_turns").and_then(Value::as_u64).unwrap_or(0);
        res.cost_usd = v.get("total_cost_usd").and_then(Value::as_f64).unwrap_or(0.0);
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

#[cfg(test)]
mod tests {
    use super::is_usage_limit;

    #[test]
    fn detects_usage_limit() {
        assert!(is_usage_limit("You've hit your 5-hour limit · resets 12:40pm (Europe/Berlin)"));
        assert!(!is_usage_limit("## Result\nAll fine."));
    }
}
