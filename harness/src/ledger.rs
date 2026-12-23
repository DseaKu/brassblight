//! Usage ledger (`runs/ledger.jsonl`) and the human status page (`STATUS.md`).
//!
//! Every agent call, every cycle, every wait for the usage limit and every run start/stop
//! becomes one JSON line in the ledger. STATUS.md is rendered from the ledger.
//! Costs are the API-equivalent value that Claude Code reports (`total_cost_usd`).

use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, Default)]
pub struct BudgetLimits {
    pub usd_per_run: Option<f64>,
    pub usd_per_day: Option<f64>,
    pub hours_per_run: Option<f64>,
    /// Percent of the 5-hour session limit (0-100).
    pub session_percent: Option<f64>,
    /// Percent of the 7-day limit (0-100).
    pub week_percent: Option<f64>,
}

/// Subscription usage as Claude Code reports it (rate_limit_event).
#[derive(Debug, Clone, Copy, Default)]
pub struct RateInfo {
    pub session_util: f64,
    pub session_reset: u64,
    pub week_util: f64,
    pub week_reset: u64,
    pub at: u64,
}

struct Live {
    state: String,
    phase: String,
    since: u64,
    run_start: u64,
    cycle_start: u64,
}

static ROOT: OnceLock<PathBuf> = OnceLock::new();
static UTC_OFFSET: OnceLock<i64> = OnceLock::new();
static BUDGET: OnceLock<BudgetLimits> = OnceLock::new();
static CYCLE: AtomicU32 = AtomicU32::new(0);
static STOP_ON_LIMIT: AtomicBool = AtomicBool::new(false);
static LIMIT_HIT: AtomicBool = AtomicBool::new(false);
static WRITE_LOCK: Mutex<()> = Mutex::new(());
static RATE: Mutex<Option<RateInfo>> = Mutex::new(None);
static LIVE: Mutex<Live> = Mutex::new(Live {
    state: String::new(),
    phase: String::new(),
    since: 0,
    run_start: 0,
    cycle_start: 0,
});

pub fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn root() -> &'static Path {
    ROOT.get().map(PathBuf::as_path).unwrap_or(Path::new("."))
}

fn ledger_path() -> PathBuf {
    root().join("runs/ledger.jsonl")
}

/// Sets the paths and limits only. Writes nothing to the ledger.
pub fn init_view(root: &Path, stop_on_limit: bool, budget: BudgetLimits) {
    let _ = ROOT.set(root.to_path_buf());
    let _ = UTC_OFFSET.set(local_utc_offset());
    let _ = BUDGET.set(budget);
    STOP_ON_LIMIT.store(stop_on_limit, Ordering::SeqCst);
}

pub fn init(root: &Path, stop_on_limit: bool, budget: BudgetLimits) {
    init_view(root, stop_on_limit, budget);
    let t = now();
    if let Ok(mut l) = LIVE.lock() {
        l.run_start = t;
    }
    record(json!({ "type": "run_start" }));
}

pub fn set_cycle(c: u32) {
    CYCLE.store(c, Ordering::SeqCst);
    if let Ok(mut l) = LIVE.lock() {
        l.cycle_start = now();
    }
    record(json!({ "type": "cycle_start" }));
}

/// Sets the cycle number for entries that belong to a cycle that has not started yet.
pub fn announce_cycle(c: u32) {
    CYCLE.store(c, Ordering::SeqCst);
}

pub fn stop_on_limit() -> bool {
    STOP_ON_LIMIT.load(Ordering::SeqCst)
}

pub fn mark_limit_hit() {
    LIMIT_HIT.store(true, Ordering::SeqCst);
}

pub fn limit_hit() -> bool {
    LIMIT_HIT.load(Ordering::SeqCst)
}

pub fn update_rate(info: RateInfo) {
    if let Ok(mut r) = RATE.lock() {
        *r = Some(info);
    }
}

pub fn rate() -> Option<RateInfo> {
    RATE.lock().ok().and_then(|r| *r)
}

/// Forget the last value (after a reset), so the next agent call measures again.
pub fn clear_rate() {
    if let Ok(mut r) = RATE.lock() {
        *r = None;
    }
}

/// Some((reason, reset time)) when the session or week threshold is reached.
pub fn over_threshold() -> Option<(String, u64)> {
    let b = BUDGET.get().copied().unwrap_or_default();
    let r = rate()?;
    if let Some(max) = b.week_percent.filter(|m| r.week_util * 100.0 >= *m) {
        return Some((format!("weekly usage {:.0}% >= threshold {max:.0}%", r.week_util * 100.0), r.week_reset));
    }
    if let Some(max) = b.session_percent.filter(|m| r.session_util * 100.0 >= *m) {
        return Some((format!("session usage {:.0}% >= threshold {max:.0}%", r.session_util * 100.0), r.session_reset));
    }
    None
}

/// Session percent to reserve for a cycle when the ledger has no measured cycle.
const DEFAULT_CYCLE_PERCENT: f64 = 50.0;
/// A session below this percent counts as fresh: a cycle always starts.
const FRESH_SESSION_PERCENT: f64 = 5.0;

/// The largest session usage (percent) of the last 3 measured cycles.
fn expected_cycle_percent(entries: &[Value]) -> f64 {
    let mut growth: Vec<f64> = Vec::new();
    for done in entries.iter().rev().filter(|e| s(e, "type") == "cycle" && s(e, "result") == "ok") {
        let (start, end) = (u(done, "start"), u(done, "end"));
        let last = entries
            .iter()
            .rev()
            .find(|e| s(e, "type") == "agent" && u(e, "cycle") == u(done, "cycle") && e.get("session_pct").is_some_and(Value::is_number));
        let Some(last) = last.map(|e| f(e, "session_pct")) else { continue };
        // The usage before the cycle counts only when it is from the same 5-hour window.
        let before = entries
            .iter()
            .rev()
            .find(|e| s(e, "type") == "usage" && u(e, "ts") <= start)
            .filter(|e| u(e, "session_reset") >= end)
            .map_or(0.0, |e| f(e, "session_util") * 100.0);
        growth.push(if before <= last { last - before } else { last });
        if growth.len() == 3 {
            break;
        }
    }
    growth.into_iter().reduce(f64::max).unwrap_or(DEFAULT_CYCLE_PERCENT)
}

/// Some(reason) when a full cycle does not fit below the session threshold.
fn cycle_does_not_fit(session: f64, expected: f64, max: f64) -> Option<String> {
    (session >= FRESH_SESSION_PERCENT && session + expected > max).then(|| {
        format!("session usage {session:.0}% + about {expected:.0}% for a cycle > threshold {max:.0}%")
    })
}

/// Some((reason, reset time)) when the next cycle must wait for the usage reset.
pub fn no_room_for_cycle() -> Option<(String, u64)> {
    if let Some(over) = over_threshold() {
        return Some(over);
    }
    let max = BUDGET.get().copied().unwrap_or_default().session_percent?;
    let r = rate()?;
    cycle_does_not_fit(r.session_util * 100.0, expected_cycle_percent(&read_entries()), max).map(|why| (why, r.session_reset))
}

/// Appends one entry. Adds `ts` and `cycle` when missing.
pub fn record(mut entry: Value) {
    if let Some(o) = entry.as_object_mut() {
        o.entry("ts").or_insert(json!(now()));
        o.entry("cycle").or_insert(json!(CYCLE.load(Ordering::SeqCst)));
    }
    let _guard = WRITE_LOCK.lock();
    let path = ledger_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
        let _ = writeln!(f, "{entry}");
    }
}

pub fn role_of(label: &str) -> String {
    let base = label.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('-');
    base.to_string()
}

/// One agent call.
#[allow(clippy::too_many_arguments)]
pub fn agent_call(
    label: &str,
    model: &str,
    effort: &str,
    start: u64,
    ok: bool,
    cost_usd: f64,
    duration_ms: u64,
    turns: u64,
    tokens: [u64; 4],
    waited_s: u64,
) {
    record(json!({
        "type": "agent",
        "role": role_of(label),
        "label": label,
        "model": model,
        "effort": effort,
        "start": start,
        "end": now(),
        "ok": ok,
        "cost_usd": cost_usd,
        "seconds": duration_ms / 1000,
        "turns": turns,
        "input_tokens": tokens[0],
        "output_tokens": tokens[1],
        "cache_read_tokens": tokens[2],
        "cache_write_tokens": tokens[3],
        "limit_wait_s": waited_s,
        "session_pct": rate().map(|r| (r.session_util * 100.0).round()),
        "week_pct": rate().map(|r| (r.week_util * 100.0).round()),
    }));
}

pub fn limit_wait(label: &str, seconds: u64, message: &str) {
    record(json!({ "type": "limit_wait", "label": label, "seconds": seconds, "message": message.trim() }));
}

/// The end of a cycle: result is ok, build_failed, usage_limit or error.
pub fn cycle_done(result: &str, title: &str) {
    let start = LIVE.lock().map(|l| l.cycle_start).unwrap_or(0);
    record(json!({ "type": "cycle", "start": start, "end": now(), "result": result, "title": title }));
}

pub fn run_stop(reason: &str) {
    record(json!({ "type": "run_stop", "reason": reason }));
    set_phase("STOPPED", reason);
}

/// Updates the live state and rewrites STATUS.md.
pub fn set_phase(state: &str, phase: &str) {
    if let Ok(mut l) = LIVE.lock() {
        l.state = state.to_string();
        l.phase = phase.to_string();
        l.since = now();
    }
    write_status();
}

fn read_entries() -> Vec<Value> {
    fs::read_to_string(ledger_path())
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn f(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn u(v: &Value, k: &str) -> u64 {
    v.get(k).and_then(Value::as_u64).unwrap_or(0)
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}

fn cost_since(entries: &[Value], since: u64) -> f64 {
    let sum: f64 = entries.iter().filter(|e| s(e, "type") == "agent" && u(e, "ts") >= since).map(|e| f(e, "cost_usd")).sum();
    sum.max(0.0)
}

/// Records a full usage measurement, so `status` can show it later.
pub fn record_usage(r: &RateInfo) {
    record(json!({
        "type": "usage",
        "session_util": r.session_util,
        "session_reset": r.session_reset,
        "week_util": r.week_util,
        "week_reset": r.week_reset,
    }));
}

fn last_usage(entries: &[Value]) -> Option<RateInfo> {
    entries.iter().rev().find(|e| s(e, "type") == "usage").map(|e| RateInfo {
        session_util: f(e, "session_util"),
        session_reset: u(e, "session_reset"),
        week_util: f(e, "week_util"),
        week_reset: u(e, "week_reset"),
        at: u(e, "ts"),
    })
}

fn today_start() -> u64 {
    let off = *UTC_OFFSET.get().unwrap_or(&0);
    let local = now() as i64 + off;
    (local - local.rem_euclid(86_400) - off).max(0) as u64
}

/// Some(reason) when a budget limit is reached. Checked before each cycle.
pub fn budget_exceeded() -> Option<String> {
    let b = *BUDGET.get()?;
    let entries = read_entries();
    let run_start = LIVE.lock().map(|l| l.run_start).unwrap_or(0);
    let run_cost = cost_since(&entries, run_start);
    let day_cost = cost_since(&entries, today_start());
    let hours = (now().saturating_sub(run_start)) as f64 / 3600.0;
    if let Some(max) = b.usd_per_run.filter(|m| run_cost >= *m) {
        return Some(format!("run budget reached: ${run_cost:.2} of ${max:.2}"));
    }
    if let Some(max) = b.usd_per_day.filter(|m| day_cost >= *m) {
        return Some(format!("daily budget reached: ${day_cost:.2} of ${max:.2}"));
    }
    if let Some(max) = b.hours_per_run.filter(|m| hours >= *m) {
        return Some(format!("time budget reached: {hours:.1} h of {max:.1} h"));
    }
    None
}

// ---------- time formatting (local time, no extra crates) ----------

fn local_utc_offset() -> i64 {
    let out = Command::new("date").arg("+%z").output().ok();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    parse_offset(&text)
}

fn parse_offset(text: &str) -> i64 {
    // "+0100" or "-0530"
    if text.len() != 5 {
        return 0;
    }
    let sign = if text.starts_with('-') { -1 } else { 1 };
    let h: i64 = text[1..3].parse().unwrap_or(0);
    let m: i64 = text[3..5].parse().unwrap_or(0);
    sign * (h * 3600 + m * 60)
}

fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

fn split_local(ts: u64) -> ((i64, u32, u32), i64) {
    let t = ts as i64 + *UTC_OFFSET.get().unwrap_or(&0);
    (civil_from_days(t.div_euclid(86_400)), t.rem_euclid(86_400))
}

pub fn fmt_day(ts: u64) -> String {
    let ((y, m, d), _) = split_local(ts);
    format!("{y:04}-{m:02}-{d:02}")
}

pub fn fmt_time(ts: u64) -> String {
    let ((y, m, d), sec) = split_local(ts);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", sec / 3600, (sec % 3600) / 60)
}

fn fmt_clock(ts: u64) -> String {
    let (_, sec) = split_local(ts);
    format!("{:02}:{:02}", sec / 3600, (sec % 3600) / 60)
}

fn fmt_dur(secs: u64) -> String {
    if secs >= 3600 {
        format!("{} h {:02} min", secs / 3600, (secs % 3600) / 60)
    } else {
        format!("{} min", secs.div_ceil(60))
    }
}

// ---------- STATUS.md ----------

#[derive(Default)]
struct CycleRow {
    start: u64,
    end: u64,
    result: String,
    title: String,
    cost: BTreeMap<String, f64>,
    builder_ok_first: Option<bool>,
    builder_attempts: u32,
    limit_wait_s: u64,
}

pub fn write_status() {
    let text = render_status(&read_entries());
    let _ = fs::write(root().join("STATUS.md"), text);
}

fn render_status(entries: &[Value]) -> String {
    let (state, phase, since, run_start) = LIVE
        .lock()
        .map(|l| (l.state.clone(), l.phase.clone(), l.since, l.run_start))
        .unwrap_or_default();
    let cycle_now = CYCLE.load(Ordering::SeqCst);
    let t = now();

    // Collect cycles.
    let mut cycles: BTreeMap<u64, CycleRow> = BTreeMap::new();
    for e in entries {
        let c = u(e, "cycle");
        if c == 0 {
            continue;
        }
        let row = cycles.entry(c).or_default();
        match s(e, "type") {
            "cycle_start" => row.start = u(e, "ts"),
            "cycle" => {
                row.start = if u(e, "start") > 0 { u(e, "start") } else { row.start };
                row.end = u(e, "end");
                row.result = s(e, "result").to_string();
                row.title = s(e, "title").to_string();
            }
            "agent" => {
                let role = s(e, "role").to_string();
                *row.cost.entry(role.clone()).or_default() += f(e, "cost_usd");
                if role == "builder" {
                    row.builder_attempts += 1;
                    if s(e, "label") == "builder-1" {
                        row.builder_ok_first = Some(e.get("ok").and_then(Value::as_bool).unwrap_or(false));
                    }
                }
                row.limit_wait_s += u(e, "limit_wait_s");
            }
            "limit_wait" => {}
            _ => {}
        }
    }

    let run_cost = cost_since(entries, run_start);
    let day_cost = cost_since(entries, today_start());
    let run_cycles = cycles.values().filter(|r| r.end >= run_start && r.end > 0).count();
    let b = BUDGET.get().copied().unwrap_or_default();
    let lim = |v: Option<f64>, unit: &str| v.map(|m| format!(" of {unit}{m:.0}")).unwrap_or_default();

    let mut out = String::new();
    out += "# Brassblight harness status\n\n";
    out += &format!("_Updated {} (local time on the dev PC). Written by the harness; do not edit._\n\n", fmt_time(t));
    let state_line = match state.as_str() {
        "RUNNING" => format!("🟢 **RUNNING**: cycle {cycle_now:04}, {phase} (since {}, {})", fmt_clock(since), fmt_dur(t.saturating_sub(since))),
        "WAITING" => format!("🟡 **WAITING** for the usage limit: cycle {cycle_now:04}, {phase} (since {})", fmt_clock(since)),
        "STOPPED" => format!("🔴 **STOPPED** at {}: {phase}", fmt_time(since)),
        _ => format!("**{state}** {phase}"),
    };
    out += &format!("{state_line}\n\n");
    let step = fs::read_to_string(root().join("next-steps.md")).unwrap_or_default();
    let step_title = step.lines().next().unwrap_or("").trim_start_matches('#').trim().trim_start_matches("Next step:").trim();
    out += &format!("**Next step:** {step_title}\n\n");
    if run_start > 0 {
        out += &format!(
            "**This run:** started {}, {} cycles finished, usage ${run_cost:.2}{}, time {}{}.  \n",
            fmt_time(run_start),
            run_cycles,
            lim(b.usd_per_run, "$"),
            fmt_dur(t.saturating_sub(run_start)),
            b.hours_per_run.map(|h| format!(" of {h:.0} h")).unwrap_or_default(),
        );
    }
    out += &format!("**Today:** usage ${day_cost:.2}{}.  \n", lim(b.usd_per_day, "$"));
    match rate().or_else(|| last_usage(entries)) {
        Some(r) => {
            let th = |v: Option<f64>| v.map(|m| format!(", threshold {m:.0}%")).unwrap_or_default();
            out += &format!(
                "**Subscription:** session {:.0}% (resets {}{}), week {:.0}% (resets {}{}). Measured {}.\n\n",
                r.session_util * 100.0,
                fmt_time(r.session_reset),
                th(b.session_percent),
                r.week_util * 100.0,
                fmt_time(r.week_reset),
                th(b.week_percent),
                fmt_clock(r.at),
            );
        }
        None => out += "**Subscription:** not measured yet.\n\n",
    }

    out += "## Last cycles\n\n";
    out += "| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |\n";
    out += "|---|---|---|---|---|---|---|---|---|\n";
    for (c, r) in cycles.iter().rev().take(12) {
        let cost = |k: &str| r.cost.get(k).copied().unwrap_or(0.0);
        let total: f64 = r.cost.values().sum();
        let dur = if r.end > r.start && r.start > 0 { fmt_dur(r.end - r.start) } else if *c == cycle_now as u64 { "running".into() } else { "-".into() };
        let builder = if r.builder_attempts == 0 {
            "-".to_string()
        } else {
            let first = match r.builder_ok_first {
                Some(true) => "",
                _ => " ⚠",
            };
            format!("${:.2} ({}x){first}", cost("builder"), r.builder_attempts)
        };
        let result = if r.result.is_empty() { "…".to_string() } else { r.result.clone() };
        let wait = if r.limit_wait_s > 0 { format!(" +{} wait", fmt_dur(r.limit_wait_s)) } else { String::new() };
        out += &format!(
            "| {c:04} | {} | {dur}{wait} | {result} | {builder} | ${:.2} | ${:.2} | **${total:.2}** | {} |\n",
            if r.start > 0 { fmt_time(r.start) } else { "-".into() },
            cost("player"),
            cost("logic-lead"),
            r.title.replace('|', "/"),
        );
    }

    // By day.
    let mut days: BTreeMap<String, (f64, u64, u64, usize)> = BTreeMap::new();
    for e in entries {
        let ts = u(e, "ts");
        match s(e, "type") {
            "agent" => {
                let d = days.entry(fmt_day(ts)).or_default();
                d.0 += f(e, "cost_usd");
                d.1 += u(e, "seconds");
            }
            "limit_wait" => days.entry(fmt_day(ts)).or_default().2 += u(e, "seconds"),
            "cycle" => days.entry(fmt_day(ts)).or_default().3 += 1,
            _ => {}
        }
    }
    out += "\n## Usage by day\n\n| Day | Cycles | Usage | Agent time | Waiting for the limit |\n|---|---|---|---|---|\n";
    for (d, (cost, secs, wait, n)) in days.iter().rev().take(10) {
        out += &format!("| {d} | {n} | ${cost:.2} | {} | {} |\n", fmt_dur(*secs), if *wait > 0 { fmt_dur(*wait) } else { "-".into() });
    }

    // By role and model.
    let mut roles: BTreeMap<(String, String), (u64, f64, u64)> = BTreeMap::new();
    let mut all = 0.0;
    for e in entries.iter().filter(|e| s(e, "type") == "agent") {
        let model = if s(e, "model").is_empty() { "not recorded (before the ledger)".to_string() } else { format!("{} / {}", s(e, "model"), s(e, "effort")) };
        let k = (s(e, "role").to_string(), model);
        let r = roles.entry(k).or_default();
        r.0 += 1;
        r.1 += f(e, "cost_usd");
        r.2 += u(e, "seconds");
        all += f(e, "cost_usd");
    }
    out += "\n## Usage by role (all time)\n\n| Role | Model / effort | Calls | Usage | Share | Average time |\n|---|---|---|---|---|---|\n";
    for ((role, model), (n, cost, secs)) in &roles {
        let share = if all > 0.0 { cost / all * 100.0 } else { 0.0 };
        out += &format!("| {role} | {model} | {n} | ${cost:.2} | {share:.0}% | {} |\n", fmt_dur(secs / (*n).max(1)));
    }

    out += "\n---\nUsage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, \
but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. \
Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.\n";
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn civil_dates() {
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(20_800), (2026, 12, 13));
    }

    #[test]
    fn offsets() {
        assert_eq!(parse_offset("+0100"), 3600);
        assert_eq!(parse_offset("-0530"), -(5 * 3600 + 30 * 60));
        assert_eq!(parse_offset("bad"), 0);
    }

    #[test]
    fn roles() {
        assert_eq!(role_of("builder-3"), "builder");
        assert_eq!(role_of("player-12"), "player");
        assert_eq!(role_of("logic-lead"), "logic-lead");
    }

    #[test]
    fn expects_the_largest_recent_cycle() {
        assert_eq!(expected_cycle_percent(&[]), DEFAULT_CYCLE_PERCENT);
        let entries = vec![
            json!({"type":"usage","ts":900,"cycle":1,"session_util":0.10,"session_reset":9000}),
            json!({"type":"agent","ts":1100,"cycle":1,"session_pct":42.0}),
            json!({"type":"cycle","ts":1200,"cycle":1,"start":1000,"end":1200,"result":"ok"}),
            // The last measurement is from an old window, so the cycle started at 0%.
            json!({"type":"usage","ts":8000,"cycle":2,"session_util":0.20,"session_reset":9000}),
            json!({"type":"agent","ts":9200,"cycle":2,"session_pct":45.0}),
            json!({"type":"cycle","ts":9300,"cycle":2,"start":9100,"end":9300,"result":"ok"}),
        ];
        assert_eq!(expected_cycle_percent(&entries[..3]), 32.0);
        assert_eq!(expected_cycle_percent(&entries), 45.0);
    }

    #[test]
    fn cycle_starts_only_with_room() {
        assert!(cycle_does_not_fit(20.0, 45.0, 70.0).is_none());
        assert!(cycle_does_not_fit(30.0, 45.0, 70.0).is_some());
        // A fresh session always starts, or a large cycle would wait forever.
        assert!(cycle_does_not_fit(2.0, 90.0, 70.0).is_none());
    }

    #[test]
    fn status_renders_cycles() {
        let entries = vec![
            json!({"type":"cycle_start","ts":1000,"cycle":7}),
            json!({"type":"agent","ts":1100,"cycle":7,"role":"builder","label":"builder-1","ok":true,"cost_usd":2.5,"seconds":300,"model":"sonnet","effort":"high"}),
            json!({"type":"agent","ts":1200,"cycle":7,"role":"player","label":"player-1","ok":true,"cost_usd":0.1,"seconds":50,"model":"haiku","effort":"low"}),
            json!({"type":"cycle","ts":1300,"cycle":7,"start":1000,"end":1300,"result":"ok","title":"Mine action"}),
        ];
        let text = render_status(&entries);
        assert!(text.contains("| 0007 |"));
        assert!(text.contains("$2.50 (1x)"));
        assert!(text.contains("Mine action"));
        assert!(text.contains("| builder | sonnet / high | 1 | $2.50 |"));
    }
}
