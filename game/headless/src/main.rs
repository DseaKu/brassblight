//! Brassblight headless game as an MCP server over stdio.
//! One process = one game instance. Player agents see only these tools:
//! observe, actions, act, log.
//!
//! Usage: brassblight-headless [--seed N] [--log PATH] [--max-calls N] [--max-actions N]
//! After a limit is reached, every tool answers with SESSION OVER.

use brassblight_core::{Action, Game};
use serde_json::{Value, json};
use std::fs::{File, OpenOptions};
use std::io::{self, BufRead, Write};
use std::path::Path;

const DEFAULT_PROTOCOL: &str = "2025-06-18";

struct Session {
    game: Game,
    log: Option<File>,
    calls: u64,
    actions: u64,
    max_calls: u64,
    max_actions: u64,
    game_over_logged: bool,
}

const SESSION_OVER: &str = "SESSION OVER: the limit for this session is reached. Stop playing and write your report now.";

impl Session {
    fn write_log(&mut self, entry: Value) {
        if let Some(f) = self.log.as_mut() {
            // A failed log write must not stop the game.
            let _ = writeln!(f, "{entry}");
        }
    }

    /// Texts of all game events from index `first` on.
    fn event_texts(&self, first: usize) -> Vec<String> {
        self.game.events()[first..].iter().map(|e| e.text.clone()).collect()
    }

    /// Writes one `game_over` entry when the game has ended.
    fn log_game_over(&mut self) {
        if self.game_over_logged {
            return;
        }
        if let Some(outcome) = self.game.outcome() {
            self.game_over_logged = true;
            let round = self.game.round();
            self.write_log(json!({ "type": "game_over", "outcome": outcome.to_string(), "round": round }));
        }
    }

    /// Returns a response, or None for a notification.
    fn handle(&mut self, msg: &Value) -> Option<Value> {
        let id = msg.get("id")?.clone();
        let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
        let params = msg.get("params").cloned().unwrap_or(Value::Null);
        let result = match method {
            "initialize" => json!({
                "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(DEFAULT_PROTOCOL),
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "brassblight", "version": env!("CARGO_PKG_VERSION") },
                "instructions": "You play Brassblight, a turn-based hex game: your squad of 3 units against 3 enemies. Destroy all enemies to win; you lose when all squad units are destroyed. Call observe to see the full state, actions to list legal actions, act to do one action (e.g. 'move 1 0', 'attack 4', 'end_turn'), log for recent events."
            }),
            "ping" => json!({}),
            "tools/list" => json!({ "tools": tools() }),
            "tools/call" => {
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(json!({}));
                let (text, is_error) = self.call(name, &args);
                json!({ "content": [{ "type": "text", "text": text }], "isError": is_error })
            }
            _ => {
                return Some(json!({
                    "jsonrpc": "2.0", "id": id,
                    "error": { "code": -32601, "message": format!("method not found: {method}") }
                }));
            }
        };
        Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn call(&mut self, name: &str, args: &Value) -> (String, bool) {
        self.calls += 1;
        if self.calls > self.max_calls || self.actions >= self.max_actions {
            self.write_log(json!({ "type": "limit", "calls": self.calls, "actions": self.actions }));
            return (SESSION_OVER.to_string(), false);
        }
        match name {
            "observe" => {
                let json = serde_json::to_string(&self.game.snapshot()).expect("json");
                (format!("{}\nJSON STATE\n{}", self.game.render_text(), json), false)
            }
            "actions" => {
                if let Some(outcome) = self.game.outcome() {
                    return (format!("No legal actions: the game is over ({outcome})."), false);
                }
                let list = self.game.legal_actions();
                let mut text = String::from("LEGAL ACTIONS for the active unit (pass the 'action' text to the act tool):\n");
                for a in &list {
                    text += &format!("  {:<14} AP {}  {}\n", a.action, a.ap_cost, a.description);
                }
                (text, false)
            }
            "act" => {
                let Some(raw) = args.get("action").and_then(Value::as_str) else {
                    return ("Missing argument 'action'.".to_string(), true);
                };
                let round = self.game.round();
                let first_event = self.game.events().len();
                self.actions += 1;
                let result = Action::parse(raw).and_then(|a| self.game.act(&a));
                let (text, ok) = match result {
                    Ok(t) => (t, true),
                    Err(e) => (e, false),
                };
                // Everything this action caused, including enemy turns that ran after it.
                let events = self.event_texts(first_event);
                self.write_log(json!({ "type": "act", "round": round, "action": raw, "ok": ok, "result": text, "events": events }));
                self.log_game_over();
                if ok {
                    let mut out = format!("RESULT: {text}\n\nEVENTS (everything that happened, including enemy turns):\n");
                    for e in &self.game.events()[first_event..] {
                        out += &format!("  [round {}] {}\n", e.round, e.text);
                    }
                    out += "\n";
                    out += &self.game.render_text();
                    (out, false)
                } else {
                    (format!("ERROR: {text}"), true)
                }
            }
            "log" => {
                let n = args.get("n").and_then(Value::as_u64).unwrap_or(20) as usize;
                let events = self.game.events();
                let start = events.len().saturating_sub(n);
                let text = events[start..]
                    .iter()
                    .map(|e| format!("[round {}] {}", e.round, e.text))
                    .collect::<Vec<_>>()
                    .join("\n");
                (text, false)
            }
            _ => (format!("Unknown tool: {name}"), true),
        }
    }
}

fn tools() -> Value {
    json!([
        {
            "name": "observe",
            "description": "Show the full visible game state: round, outcome, turn order, all squad units and enemies (HP, AP), and the hex map as text, plus the same state as JSON.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "actions",
            "description": "List all legal actions for the active unit, with AP cost: moves, attacks on adjacent enemies, end_turn.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "act",
            "description": "Do one action for the active unit. Use the exact action text from the actions tool, e.g. 'move 1 0', 'attack 4' or 'end_turn'. Enemy turns run automatically after end_turn; the result lists every event, then the new state.",
            "inputSchema": {
                "type": "object",
                "properties": { "action": { "type": "string", "description": "Action text: 'move <q> <r>' (absolute target hex), 'attack <unit id>' or 'end_turn'." } },
                "required": ["action"]
            }
        },
        {
            "name": "log",
            "description": "Show the last game events.",
            "inputSchema": {
                "type": "object",
                "properties": { "n": { "type": "integer", "description": "Number of events (default 20)." } }
            }
        }
    ])
}

fn main() {
    let mut seed: u64 = 1;
    let mut log_path: Option<String> = None;
    let mut max_calls: u64 = u64::MAX;
    let mut max_actions: u64 = u64::MAX;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--seed" => seed = args.next().and_then(|v| v.parse().ok()).expect("--seed needs a number"),
            "--log" => log_path = Some(args.next().expect("--log needs a path")),
            "--max-calls" => max_calls = args.next().and_then(|v| v.parse().ok()).expect("--max-calls needs a number"),
            "--max-actions" => max_actions = args.next().and_then(|v| v.parse().ok()).expect("--max-actions needs a number"),
            other => {
                eprintln!("unknown argument: {other}");
                std::process::exit(2);
            }
        }
    }

    let log = log_path.map(|p| {
        if let Some(dir) = Path::new(&p).parent() {
            std::fs::create_dir_all(dir).expect("create log folder");
        }
        OpenOptions::new().create(true).append(true).open(&p).expect("open log file")
    });

    let mut session = Session {
        game: Game::new(seed),
        log,
        calls: 0,
        actions: 0,
        max_calls,
        max_actions,
        game_over_logged: false,
    };
    // Enemies faster than the first squad unit already acted inside Game::new.
    let events = session.event_texts(0);
    session.write_log(json!({ "type": "start", "seed": seed, "events": events }));
    session.log_game_over();

    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => session.handle(&msg),
            Err(e) => Some(json!({
                "jsonrpc": "2.0", "id": null,
                "error": { "code": -32700, "message": format!("parse error: {e}") }
            })),
        };
        if let Some(r) = response
            && writeln!(out, "{r}").and_then(|_| out.flush()).is_err()
        {
            break;
        }
    }
}
