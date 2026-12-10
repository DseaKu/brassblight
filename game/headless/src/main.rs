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

/// Number of events that `observe` shows before the state.
const RECENT_EVENTS: usize = 15;

/// The MCP `instructions` string for player agents.
const INSTRUCTIONS: &str = "You play Brassblight, a turn-based hex game: your squad of 3 units against 3 enemies. Destroy all enemies to win; you lose when all squad units are destroyed. Each squad unit has its own deck and draws up to 2 cards at the start of its turn; unplayed cards are discarded at the end of its turn, so play them or lose them; a card costs 1 AP (aim, brace, jab). Ridges (^) are high ground: 'climb <q> <r>' (2 AP) steps onto an adjacent free ridge, and height changes hit chances (see HIT CHANCE in observe). 'mine <q> <r>' (1 AP, squad only) breaks an adjacent rock (#) into scrub (\") and gives the squad +1 mineral; scrub is passable and gives cover. 'flank <q> <r>' (1 AP, squad only) dashes exactly 2 hexes, through a free hex, onto a free hex (no rock or ridge on the way or at the end) next to an enemy that another squad unit already stands next to, so squad attacks on that enemy get the flank bonus. An attack (2 AP) reaches enemies within the unit's range (Ada 4, others 1 = adjacent only); terrain and units do not block it, and each hex beyond the first costs hit chance. Jab is adjacent only. The state has a THREATS section that shows which squad unit each enemy will attack next, the 1-hex move it makes first (if any), and at what hit chance. Call observe to see the full state, actions to list legal actions, act to do one action (e.g. 'move 1 0', 'climb 1 -1', 'mine 1 -1', 'flank 2 -1', 'attack 4', 'play aim', 'play brace', 'play jab 4', 'end_turn'), log for recent events. When a squad unit has 0 AP left after an action, its turn ends automatically (unplayed cards are discarded) and enemy turns run; end_turn is only needed to end a turn with AP left. The act result already ends with the legal actions for the next step, also after a rejected action.";

/// The legal actions of the active unit as text, for the `actions` tool and after `act`.
/// `None` when the game is over.
fn legal_actions_text(game: &Game) -> Option<String> {
    let label = game.active_label()?;
    let (ap, max_ap) = game.active_ap()?;
    let mut text =
        format!("LEGAL ACTIONS for {label}, AP {ap}/{max_ap} (pass the 'action' text to the act tool):\n");
    for a in &game.legal_actions() {
        text += &format!("  {:<14} AP {}  {}\n", a.action, a.ap_cost, a.description);
    }
    Some(text)
}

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
                "instructions": INSTRUCTIONS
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
                // The opening events (enemy turns inside Game::new) are visible here from the first call.
                let events = self.game.events();
                let start = events.len().saturating_sub(RECENT_EVENTS);
                let mut out = format!("RECENT EVENTS (last {RECENT_EVENTS}; use the log tool for more)\n");
                for e in &events[start..] {
                    out += &format!("  [round {}] {}\n", e.round, e.text);
                }
                let json = serde_json::to_string(&self.game.snapshot()).expect("json");
                out += &format!("\n{}\nJSON STATE\n{}", self.game.render_text(), json);
                (out, false)
            }
            "actions" => match legal_actions_text(&self.game) {
                Some(text) => (text, false),
                None => {
                    let outcome = self.game.outcome().map(|o| o.to_string()).unwrap_or_default();
                    (format!("No legal actions: the game is over ({outcome})."), false)
                }
            },
            "act" => {
                let Some(raw) = args.get("action").and_then(Value::as_str) else {
                    let mut out = "Missing argument 'action'.".to_string();
                    if let Some(list) = legal_actions_text(&self.game) {
                        out += &format!("\n\n{list}");
                    }
                    return (out, true);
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
                // The next legal actions follow the result, so no extra `actions` call is needed.
                // Nothing is appended when the game is over.
                let next = legal_actions_text(&self.game);
                if ok {
                    let mut out = format!("RESULT: {text}\n\nEVENTS (everything that happened, including enemy turns):\n");
                    for e in &self.game.events()[first_event..] {
                        out += &format!("  [round {}] {}\n", e.round, e.text);
                    }
                    out += "\n";
                    out += &self.game.render_text();
                    if let Some(list) = next {
                        out += &format!("\n{list}");
                    }
                    (out, false)
                } else {
                    let mut out = format!("ERROR: {text}");
                    if let Some(list) = next {
                        out += &format!("\n\n{list}");
                    }
                    (out, true)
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
            "description": "Show the last 15 game events (including enemy turns before your first action), then the full visible game state: round, outcome, rules, hit chance rules, card rules, turn order, all squad units and enemies (HP, AP, the terrain each one stands on), each squad unit's hand, draw and discard pile sizes and statuses (aimed, braced), the squad's minerals, and the hex map as text, plus the same state as JSON. The state has a THREATS section that shows which squad unit each enemy will attack next, the 1-hex move it makes first (if any), and at what hit chance.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "actions",
            "description": "List all legal actions for the active unit, with AP cost: moves, climbs onto adjacent ridges (e.g. 'climb 1 -1', 2 AP), mines of adjacent rocks ('mine <q> <r>', 1 AP: the rock becomes scrub, +1 squad mineral), flanks ('flank <q> <r>', 1 AP, squad only: dash exactly 2 hexes through a free hex onto a free hex next to an enemy that another squad unit already stands next to; no rock or ridge on the way or at the end),attacks on enemies within the unit's range (Ada 4, others 1 = adjacent only; with distance, hit chance and its modifiers), cards in hand ('play aim', 'play brace', 'play jab <unit id>' on an adjacent enemy only, with hit chance), end_turn.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "act",
            "description": "Do one action for the active unit. Use the exact action text from the actions tool, e.g. 'move 1 0', 'climb 1 -1', 'mine 1 -1', 'attack 4', 'play aim', 'play brace', 'play jab 4' or 'end_turn'. 'mine <q> <r>' costs 1 AP and breaks an adjacent rock into scrub (passable, cover) for +1 squad mineral. An attack reaches enemies within the unit's range (Ada 4, others 1 = adjacent only); jab is adjacent only. An action that uses the unit's last AP ends its turn automatically (unplayed cards are discarded), so end_turn is only needed with AP left. Enemy turns run automatically after end_turn or after such an automatic end; the result lists every event, then the new state, then the legal actions for the next step (LEGAL ACTIONS for <name> [id] ...). A rejected action returns the reason and the same list. No list is added when the game is over.",
            "inputSchema": {
                "type": "object",
                "properties": { "action": { "type": "string", "description": "Action text: 'move <q> <r>' (absolute target hex), 'climb <q> <r>' (absolute hex of an adjacent ridge, e.g. 'climb 1 -1'), 'mine <q> <r>' (absolute hex of an adjacent rock; 1 AP, it becomes scrub, +1 mineral), 'flank <q> <r>' (absolute hex exactly 2 steps away, free, no rock or ridge, next to an enemy that another squad unit stands next to; 1 AP, squad only, dashes through a free hex),'attack <unit id>' (an enemy within the unit's range), 'play aim', 'play brace', 'play jab <unit id>' (an adjacent enemy) or 'end_turn'." } },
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

#[cfg(test)]
mod tests {
    use super::*;

    fn session(seed: u64) -> Session {
        Session {
            game: Game::new(seed),
            log: None,
            calls: 0,
            actions: 0,
            max_calls: u64::MAX,
            max_actions: u64::MAX,
            game_over_logged: false,
        }
    }

    fn act(s: &mut Session, action: &str) -> (String, bool) {
        s.call("act", &json!({ "action": action }))
    }

    #[test]
    fn first_observe_shows_opening_events() {
        let mut s = session(1);
        let (text, is_error) = s.call("observe", &json!({}));
        assert!(!is_error);
        assert!(text.starts_with("RECENT EVENTS (last 15; use the log tool for more)\n"), "{text}");
        assert!(text.contains("[round 0] The squad lands on the planet."), "{text}");
        assert!(text.contains("[round 1] Round 1: Blightling a's turn (3 AP)."), "{text}");
        // The events come before the state, and the state is still complete.
        let events_at = text.find("Blightling a's turn").unwrap();
        assert!(events_at < text.find("ROUND 1 | active unit: Ada").unwrap());
        assert!(text.contains("RULES: "));
        assert!(text.contains("\nJSON STATE\n"));
    }

    #[test]
    fn observe_shows_at_most_15_events() {
        let mut s = session(1);
        for _ in 0..6 {
            act(&mut s, "end_turn");
        }
        assert!(s.game.events().len() > RECENT_EVENTS);
        let (text, _) = s.call("observe", &json!({}));
        let section = text.split("\n\n").next().unwrap();
        assert_eq!(section.lines().count(), 1 + RECENT_EVENTS, "{section}");
        let last = s.game.events().last().unwrap();
        assert!(section.ends_with(&format!("  [round {}] {}", last.round, last.text)), "{section}");
    }

    #[test]
    fn rejected_attack_gives_reason() {
        let mut s = session(1);
        // Two moves leave Ada with 1 AP.
        for _ in 0..2 {
            let mv = s.game.legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move");
            let (_, is_error) = act(&mut s, &mv.action);
            assert!(!is_error);
        }
        let (text, is_error) = act(&mut s, "attack 6");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'attack 6' is not a legal action now: "), "{text}");
        assert!(text.contains("Ada has 1 AP, an attack needs 2"), "{text}");
        // Every failed check is listed: Blightling c is out of Ada's range (4) too.
        assert!(text.contains("an attack needs 2; Blightling c [6] is out of range (distance "), "{text}");
        assert!(text.contains(", Ada's range 4)"), "{text}");
        let first_line = text.lines().next().unwrap();
        assert!(first_line.ends_with("Call the actions tool for the list."), "{text}");
    }

    /// The `LEGAL ACTIONS` part of a tool output, from its header to the end.
    fn legal_list(text: &str) -> &str {
        let at = text.find("LEGAL ACTIONS for ").unwrap_or_else(|| panic!("no legal actions list: {text}"));
        &text[at..]
    }

    #[test]
    fn act_output_lists_next_legal_actions() {
        let mut s = session(1);
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(!is_error);
        assert!(text.contains("LEGAL ACTIONS for"), "{text}");
        // The list comes after the result and the state, and is for the next active unit, Cog.
        assert!(text.find("RESULT: ").unwrap() < text.find("LEGAL ACTIONS for").unwrap());
        assert!(text.find("UNITS\n").unwrap() < text.find("LEGAL ACTIONS for").unwrap());
        let list = legal_list(&text);
        assert!(list.starts_with("LEGAL ACTIONS for Cog [3], AP 3/3 "), "{list}");
        assert!(list.contains("\n  end_turn "), "{list}");
        // The same list as the actions tool gives.
        let (actions, _) = s.call("actions", &json!({}));
        assert_eq!(list, actions);
        assert!(actions.starts_with("LEGAL ACTIONS for Cog [3]"), "{actions}");

        // Card plays are listed and can be done.
        let play = s
            .game
            .legal_actions()
            .into_iter()
            .find(|a| a.action == "play aim" || a.action == "play brace")
            .expect("Cog holds aim or brace");
        let (text, is_error) = act(&mut s, &play.action);
        assert!(!is_error, "{text}");
        assert!(text.contains("Cog plays "), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Cog [3], AP 2/3 "), "{text}");
    }

    #[test]
    fn act_error_lists_legal_actions() {
        let mut s = session(1);
        for bad in ["attack 99", "fly 1 2", "play fly", "play jab"] {
            let (text, is_error) = act(&mut s, bad);
            assert!(is_error, "{bad}");
            assert!(text.starts_with("ERROR: "), "{text}");
            let list = legal_list(&text);
            assert!(list.starts_with("LEGAL ACTIONS for Ada [1], AP 3/3 "), "{list}");
            assert!(list.contains("\n  end_turn "), "{list}");
        }
        let (text, is_error) = s.call("act", &json!({}));
        assert!(is_error);
        assert!(text.starts_with("Missing argument 'action'."));
        assert!(text.contains("LEGAL ACTIONS for Ada [1]"), "{text}");
    }

    /// The description of the MCP tool `name`.
    fn tool_description(name: &str) -> String {
        let tools = tools();
        let tool = tools.as_array().unwrap().iter().find(|t| t["name"] == name).expect("tool");
        tool["description"].as_str().unwrap().to_string()
    }

    #[test]
    fn tools_mention_climb() {
        // The four tool names stay as they are.
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["observe", "actions", "act", "log"]);

        let act_desc = tool_description("act");
        assert!(act_desc.contains("climb"), "{act_desc}");
        assert!(act_desc.contains("'climb 1 -1'"), "{act_desc}");
        assert!(tool_description("actions").contains("'climb 1 -1'"));
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("'climb <q> <r>'"), "{arg}");

        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("'climb 1 -1'"), "{instructions}");
    }

    #[test]
    fn tools_mention_range() {
        let ada = format!("Ada {}", Game::ADA_RANGE);
        let act_desc = tool_description("act");
        assert!(act_desc.contains("range"), "{act_desc}");
        assert!(act_desc.contains(&ada), "{act_desc}");
        assert!(act_desc.contains("jab is adjacent only"), "{act_desc}");
        let actions_desc = tool_description("actions");
        assert!(actions_desc.contains("within the unit's range"), "{actions_desc}");
        assert!(actions_desc.contains(&ada), "{actions_desc}");
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("'attack <unit id>' (an enemy within the unit's range)"), "{arg}");

        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("within the unit's range"), "{instructions}");
        assert!(instructions.contains(&ada), "{instructions}");
        assert!(instructions.contains("Jab is adjacent only"), "{instructions}");

        // observe shows the range of each unit and the distance rule.
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("  range 4"), "{text}");
        assert!(text.contains("distance -10 per hex beyond the first"), "{text}");
        assert!(text.contains("\"range\":4"), "{text}");
    }

    #[test]
    fn tools_mention_mine() {
        let act_desc = tool_description("act");
        assert!(act_desc.contains("mine"), "{act_desc}");
        assert!(act_desc.contains("'mine <q> <r>' costs 1 AP"), "{act_desc}");
        assert!(act_desc.contains("'mine 1 -1'"), "{act_desc}");
        let actions_desc = tool_description("actions");
        assert!(actions_desc.contains("'mine <q> <r>', 1 AP"), "{actions_desc}");
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("'mine <q> <r>' (absolute hex of an adjacent rock"), "{arg}");

        let mut s = session(8);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("'mine <q> <r>' (1 AP"), "{instructions}");
        assert!(instructions.contains("+1 mineral"), "{instructions}");

        // observe shows the minerals as text and JSON.
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("SQUAD MINERALS: 0 ("), "{text}");
        assert!(text.contains("\"minerals\":0"), "{text}");
        assert!(text.contains("mine = 1 AP"), "{text}");

        // Seed 8: Ada starts next to rock at (1, -1). The mine is listed and can be done.
        let (list, _) = s.call("actions", &json!({}));
        assert!(list.contains("\n  mine 1 -1 "), "{list}");
        let (text, is_error) = act(&mut s, "mine 1 -1");
        assert!(!is_error, "{text}");
        assert!(
            text.starts_with(
                "RESULT: Ada mines the rock at (1, -1): it breaks into rubble (scrub: passable, cover -25). \
                 Squad minerals: 1. AP left: 2."
            ),
            "{text}"
        );
        assert!(text.contains("SQUAD MINERALS: 1 ("), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 2/3 "), "{text}");

        // A mine without coordinates gives an example and the legal actions.
        let (text, is_error) = act(&mut s, "mine");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'mine' needs two coordinates. Use 'mine <q> <r>'"), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 2/3 "), "{text}");
    }

    #[test]
    fn tools_mention_flank() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("flank <q> <r>"), "{instructions}");
        assert!(instructions.contains("'flank <q> <r>' (1 AP, squad only) dashes exactly 2 hexes"), "{instructions}");
        let actions_desc = tool_description("actions");
        assert!(actions_desc.contains("flank <q> <r>"), "{actions_desc}");
        assert!(actions_desc.contains("('flank <q> <r>', 1 AP, squad only: dash exactly 2 hexes"), "{actions_desc}");
        let arg = tools()[2]["inputSchema"]["properties"]["action"]["description"].as_str().unwrap().to_string();
        assert!(arg.contains("flank <q> <r>"), "{arg}");
        assert!(arg.contains("'flank <q> <r>' (absolute hex exactly 2 steps away"), "{arg}");

        // A flank without coordinates gives an example and the legal actions.
        let (text, is_error) = act(&mut s, "flank");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'flank' needs two coordinates"), "{text}");
        assert!(text.starts_with("ERROR: 'flank' needs two coordinates. Use 'flank <q> <r>'"), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 3/3 "), "{text}");
    }

    #[test]
    fn instructions_mention_discard() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("discard"), "{instructions}");
        assert!(instructions.contains("unplayed cards are discarded at the end of its turn"), "{instructions}");

        // The end_turn event list shows the discard; the result line stays the same.
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(!is_error);
        assert!(text.starts_with("RESULT: Ada ends the turn (3 AP unused, lost).\n"), "{text}");
        assert!(text.contains("] Ada discards the unplayed hand: "), "{text}");
    }

    #[test]
    fn observe_shows_height_rules() {
        let mut s = session(1);
        let (text, _) = s.call("observe", &json!({}));
        assert!(text.contains("\nHIT CHANCE: base 75; "), "{text}");
        assert!(text.contains("^ ridge (high ground, enter with climb)"), "{text}");
        assert!(text.contains("at (0, 0)   on plain  HP"), "{text}");
        assert!(text.contains("\"terrain\":\"plain\""), "{text}");

        // A climb without both coordinates gives an example and the legal actions.
        let (text, is_error) = act(&mut s, "climb 1");
        assert!(is_error);
        assert!(text.starts_with("ERROR: 'climb 1' needs two coordinates. Use 'climb <q> <r>'"), "{text}");
        assert!(legal_list(&text).starts_with("LEGAL ACTIONS for Ada [1], AP 3/3 "), "{text}");
    }

    #[test]
    fn tools_mention_threats() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("THREATS"), "{instructions}");
        let observe_desc = tool_description("observe");
        assert!(observe_desc.contains("THREATS"), "{observe_desc}");

        // observe on a new session shows the THREATS section as text and the threats as JSON.
        let (text, is_error) = s.call("observe", &json!({}));
        assert!(!is_error);
        assert!(text.contains("THREATS ("), "{text}");
        assert!(text.contains("\"threats\":["), "{text}");
        // The section comes after the minerals and before the map.
        let threats = text.find("\nTHREATS (").unwrap();
        assert!(text.find("SQUAD MINERALS: ").unwrap() < threats);
        assert!(threats < text.find("\nMAP (").unwrap());
    }

    #[test]
    fn no_legal_actions_after_game_over() {
        let mut s = session(1);
        let mut last = String::new();
        for _ in 0..1000 {
            if s.game.outcome().is_some() {
                break;
            }
            last = act(&mut s, "end_turn").0;
        }
        assert!(s.game.outcome().is_some(), "the game must end");
        assert!(last.contains("DEFEAT"), "{last}");
        assert!(!last.contains("LEGAL ACTIONS"), "{last}");
        let (text, is_error) = act(&mut s, "end_turn");
        assert!(is_error);
        assert_eq!(text, "ERROR: The game is over: defeat.");
        let (text, _) = s.call("actions", &json!({}));
        assert_eq!(text, "No legal actions: the game is over (defeat).");
    }

    #[test]
    fn act_auto_ends_turn_at_zero_ap() {
        let mut s = session(1);
        // Three moves use Ada's 3 AP; the first two keep the turn with Ada.
        let mut text = String::new();
        for ap_left in [2, 1, 0] {
            let mv = s.game.legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move");
            let is_error;
            (text, is_error) = act(&mut s, &mv.action);
            assert!(!is_error, "{text}");
            let first_line = text.lines().next().unwrap();
            assert!(first_line.starts_with("RESULT: Ada moves to "), "{text}");
            assert!(first_line.ends_with(&format!("AP left: {ap_left}.")), "{text}");
            if ap_left > 0 {
                assert!(!text.contains("ends the turn (all AP used)."), "{text}");
                assert!(legal_list(&text).starts_with(&format!("LEGAL ACTIONS for Ada [1], AP {ap_left}/3 ")), "{text}");
            }
        }
        // The last move ended Ada's turn: the EVENTS section shows it, and the list is for Cog.
        let events = text.split("\n\n").nth(1).expect("an EVENTS section");
        assert!(events.starts_with("EVENTS "), "{events}");
        assert!(events.contains("] Ada ends the turn (all AP used)."), "{events}");
        assert!(events.contains("] Ada discards the unplayed hand: "), "{events}");
        let list = legal_list(&text);
        assert!(list.starts_with("LEGAL ACTIONS for "), "{list}");
        assert!(!list.starts_with("LEGAL ACTIONS for Ada [1]"), "{list}");
        assert!(list.starts_with("LEGAL ACTIONS for Cog [3], AP 3/3 "), "{list}");
    }

    #[test]
    fn instructions_mention_auto_end() {
        let mut s = session(1);
        let init = s.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} })).unwrap();
        let instructions = init["result"]["instructions"].as_str().unwrap();
        assert!(instructions.contains("ends automatically"), "{instructions}");
        assert!(instructions.contains("When a squad unit has 0 AP left after an action, its turn ends automatically"));
        let act_desc = tool_description("act");
        assert!(act_desc.contains("last AP"), "{act_desc}");
        assert!(act_desc.contains("An action that uses the unit's last AP ends its turn automatically"), "{act_desc}");
        // The tool names stay as they are.
        let names: Vec<String> = tools().as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect();
        assert_eq!(names, ["observe", "actions", "act", "log"]);
    }
}
