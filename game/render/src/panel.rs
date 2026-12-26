//! The details panel of an expedition as lines of text with a style each. It has the full state. The
//! renderer only picks colours.

use crate::input::{input_hint, offers, target_prompt};
use crate::rows::{TextArea, wrap_lines};
use crate::session::Session;
use crate::view::{ThreatView, UnitView, View, actions_of};
use brassblight_core::apex::APEX_ID;
use brassblight_core::cards::{card_keys, item_text};
use brassblight_core::game::MUTATION_LIMIT;
use brassblight_core::track::age_text;
use brassblight_core::{Action, ActionInfo, ApexKind, Card, Game, Hex};

/// How many of the last events the panel shows at most. The log shows all events.
pub const EVENTS_SHOWN: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Title,
    Heading,
    Normal,
    Dim,
    Good,
    Bad,
    Accent,
    /// The log: an action of the squad, an action of an enemy, damage, and a warning.
    Squad,
    Enemy,
    Damage,
    Warning,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub style: Style,
    /// The action that a click on the line does.
    pub click: Option<Action>,
    /// An important line: a note or a warning.
    pub keep: bool,
}

impl Line {
    pub fn new(text: impl Into<String>, style: Style) -> Line {
        Line { text: text.into(), style, click: None, keep: false }
    }

    /// The line with the mark `keep`.
    pub(crate) fn kept(self) -> Line {
        Line { keep: true, ..self }
    }
}

fn line(text: impl Into<String>, style: Style) -> Line {
    Line::new(text, style)
}

/// The `Signs:` line of hidden enemies, for example `Signs: Ada W 4-6 x2, Brask E 1-3`. `x2` and
/// more only for merged signs; a missing `count` reads as 1. `None` when there are no signs.
pub fn signs_line(view: &View) -> Option<String> {
    let signs: Vec<String> = view
        .signs
        .iter()
        .map(|s| {
            let who = view.unit(s.unit).map(|u| u.name.clone()).unwrap_or_default();
            let count = if s.count >= 2 { format!(" x{}", s.count) } else { String::new() };
            format!("{who} {} {}{count}", s.direction, s.band)
        })
        .collect();
    (!signs.is_empty()).then(|| format!("Signs: {}", signs.join(", ")))
}

/// The `Wrecks:` line, for example `Wrecks (W): harpoon (5, -2), patch (-3, 7), salvaged (0, 6)`.
/// `None` without wrecks.
pub fn wrecks_line(view: &View) -> Option<String> {
    let wrecks: Vec<String> =
        view.wrecks.iter().map(|w| format!("{} {}", if w.salvaged { "salvaged" } else { w.content.key() }, w.pos)).collect();
    (!wrecks.is_empty()).then(|| format!("Wrecks (W): {}", wrecks.join(", ")))
}

/// The `Caches:` line, for example `Caches (C): surge (5, -2), boiler (-3, 7), searched (0, 6)`. `None`
/// without caches.
pub fn caches_line(view: &View) -> Option<String> {
    let caches: Vec<String> =
        view.caches.iter().map(|c| format!("{} {}", if c.searched { "searched" } else { &c.content }, c.pos)).collect();
    (!caches.is_empty()).then(|| format!("Caches (C): {}", caches.join(", ")))
}

/// The `Pods:` line of the blight pods, for example `Pods (*): full (5, -2), full (-3, 7), empty (0, 6)`. `None`
/// without pods.
pub fn pods_line(view: &View) -> Option<String> {
    let pods: Vec<String> =
        view.pods.iter().map(|p| format!("{} {}", if p.absorbed { "empty" } else { "full" }, p.pos)).collect();
    (!pods.is_empty()).then(|| format!("Pods (*): {}", pods.join(", ")))
}

/// The `Traps:` line with the hexes of the steam traps, for example `Traps (T): (2, -1), (3, 0)`. `None` without
/// traps.
pub fn traps_line(view: &View) -> Option<String> {
    let traps: Vec<String> = view.traps.iter().map(|t| t.pos.to_string()).collect();
    (!traps.is_empty()).then(|| format!("Traps (T): {}", traps.join(", ")))
}

/// How many tracks of the apex the panel shows.
const TRACKS_IN_PANEL: usize = 2;

/// The newest known tracks of the apex, for example `Tracks: the Brassback went NE at (2, -3), 1 round ago; E at
/// (1, -3), before the landing`. `None` without a known track.
pub fn tracks_line(view: &View) -> Option<String> {
    let newest = view.tracks.iter().take(TRACKS_IN_PANEL);
    let tracks: Vec<String> =
        newest.map(|t| format!("{} at {}, {}", t.direction, t.pos, age_text(t.round, view.round))).collect();
    (!tracks.is_empty()).then(|| format!("Tracks: the {} went {}", view.apex.name, tracks.join("; ")))
}

/// The goal, with the apex sign while the apex is alive and out of sight, for example `goal:
/// destroy the Brassback, NE of Cog 10-12`. An apex in the vision range that the terrain hides adds `, hidden by
/// rock or ridge`, and the seismograph adds `, seismograph: at (5, -4)`.
pub fn goal_text(view: &View) -> String {
    let apex = &view.apex.name;
    if view.apex.state == "dead" {
        return format!("the {apex} is dead: extract at L to win");
    }
    let sign = view.apex.sign.as_ref().map(|s| {
        let who = view.unit(s.unit).map(|u| u.name.clone()).unwrap_or_default();
        let exact = s.pos.map(|at| format!(", seismograph: at {at}")).unwrap_or_default();
        let hidden = if s.blocked { ", hidden by rock or ridge" } else { "" };
        format!(", {} of {who} {}{hidden}{exact}", s.direction, s.band)
    });
    format!("goal: destroy the {apex}{}", sign.unwrap_or_default())
}

/// The heading above the units. It explains the estimate of `mutation_text`, so that each row stays short.
const UNITS_HEADING: &str = "UNITS (turns in N = turns into an enemy in N rounds; kills and pods make it shorter)";

/// `  mut 5/15, turns in 10` for a squad unit, `  mut 13/15 unstable, turns in 2` from `MUTATION_LIMIT` on, and
/// `, turns this round` when its turn in this round is still to come. Empty for enemies.
fn mutation_text(unit: &UnitView, limit: u32) -> String {
    let Some(value) = unit.mutation else {
        return String::new();
    };
    let state = if value >= MUTATION_LIMIT { " unstable" } else { "" };
    let turns = match unit.turns_in {
        Some(0) => ", turns this round".to_string(),
        Some(n) => format!(", turns in {n}"),
        None => String::new(),
    };
    format!("  mut {value}/{limit}{state}{turns}")
}

/// The attack of an enemy on its next turn, without the name of the enemy, for example
/// `-> Ada [1] after a move to (2, 0): 75% to hit (base 75) (lethal)`.
pub fn threat_text(view: &View, t: &ThreatView) -> String {
    match (t.trap, t.target.and_then(|id| view.unit(id)), t.target_hit()) {
        _ if t.dormant => ": dormant, does nothing until the squad comes near".to_string(),
        _ if t.roaming => ": roaming, does not attack until the squad comes near".to_string(),
        (Some(trap), _, _) => format!(": no attack [trap at {trap} stops it]"),
        (None, Some(target), Some(hit)) => {
            let step = t.move_to.map(|h| format!(" after a move to {h}")).unwrap_or_default();
            let lethal = if t.lethal { " (lethal)" } else { "" };
            format!(" -> {}{step}: {}{lethal}", target.label(), hit.describe())
        }
        _ => ": no squad unit in reach, it walks closer".to_string(),
    }
}

/// The apex of the planet with its values, for example `Apex Gearhorn: HP 34, damage 7, speed 5, range 1,
/// carapace 3`, and one line that explains the carapace if it has one.
fn apex_lines(kind: &ApexKind) -> Vec<Line> {
    let mut out = vec![line(format!("Apex {}: {}", kind.name, kind.describe()), Style::Accent)];
    if kind.carapace > 0 {
        out.push(line("  each mutation level ignores 1 carapace", Style::Dim));
    }
    out
}

/// True for an attack or a card with the apex as its target.
fn hits_apex(action: &Action) -> bool {
    matches!(action, Action::Attack { target: APEX_ID } | Action::Play { target: Some(APEX_ID), .. })
}

/// The notes of the text mode for the active unit, then the list of the legal actions with their warnings.
/// `legal` and `infos` are the same list.
fn action_lines(game: &Game, view: &View, legal: &[Action], infos: &[ActionInfo]) -> Vec<Line> {
    if legal.is_empty() {
        return Vec::new();
    }
    let notes = game.action_notes().into_iter().chain(game.open_turn_note()).chain(game.return_hint());
    let mut out: Vec<Line> = notes.map(|text| line(text, Style::Accent).kept()).collect();

    let units: Vec<(u32, Hex)> = view.units.iter().map(|u| (u.id, u.pos)).collect();
    let here = view.active().map_or(Hex::new(0, 0), |u| u.pos);
    out.push(line("LEGAL ACTIONS (click a hex to open its menu)", Style::Heading).kept());
    // The offer above has the mutate actions.
    for (action, info) in legal.iter().zip(infos).filter(|(a, _)| !matches!(a, Action::Mutate { .. })) {
        let hint = input_hint(action, &units, here);
        let chance = info.hit_chance.map(|c| format!("  {c}%")).unwrap_or_default();
        // On the apex: the damage with the carapace note, as in the text mode.
        let damage = info.damage.as_ref().filter(|_| hits_apex(action)).map(|d| format!("  {d}")).unwrap_or_default();
        let text = format!("{hint:<22} {} ({} AP){chance}{damage}", info.action, info.ap_cost);
        out.push(Line { keep: info.warning.is_some() || *action == Action::Absorb, ..line(text, Style::Normal) });
        if let Some(warning) = &info.warning {
            out.push(line(format!("    ! {warning}"), Style::Bad).kept());
        }
    }
    if view.active().is_some_and(|u| u.ap >= Action::MOVE_AP) {
        out.push(line(format!("{:<22} go q r ({} AP for each step)", "click a far hex", Action::MOVE_AP), Style::Dim));
    }
    out
}

/// The panel lines of the running expedition without the events and the message. Empty on the ship.
fn state_lines(session: &Session) -> Vec<Line> {
    let Some(game) = session.campaign.expedition() else {
        return Vec::new();
    };
    let head = format!("BRASSBLIGHT   seed {}   expedition {}", session.seed, session.campaign.reports().len() + 1);
    game_lines(game, &head, session.pending, session.offer_unit)
}

/// `state_lines` of this game. `head` is the start of the title, `pending` the card that waits for a
/// target, and `selected` the unit whose mutation offer comes first (`Session::offer_unit`).
fn game_lines(game: &Game, head: &str, pending: Option<Card>, selected: Option<u32>) -> Vec<Line> {
    let view = View::from_game(game);
    let mut out = Vec::new();
    out.push(line(format!("{head}   round {}", view.round), Style::Title));

    // Only after an escape.
    let escaped = if view.escaped.is_empty() { String::new() } else { format!("   Escaped: {}", view.escaped.len()) };
    out.push(line(
        format!(
            "Enemies: {} remain ({}), {} out of sight   Extracted: {}{escaped}",
            view.enemies_remaining,
            goal_text(&view),
            view.hidden_enemies,
            view.extracted.len()
        ),
        Style::Accent,
    ));
    // Directly below the goal with the apex sign.
    if let Some(text) = tracks_line(&view) {
        out.push(line(text, Style::Accent));
    }

    // Enemies out of sight are `?` (the order keeps its size).
    let order: Vec<String> = view
        .turn_order
        .iter()
        .map(|id| match id.and_then(|id| view.unit(id)) {
            Some(u) if u.active => format!(">{}<", u.label()),
            Some(u) => u.label(),
            None => "?".to_string(),
        })
        .collect();
    out.push(line(format!("Turn order: {}", order.join("  ")), Style::Normal));

    if let Some(a) = view.active() {
        let status = if a.statuses.is_empty() { String::new() } else { format!("   {}", a.statuses.join(", ")) };
        let text = format!(
            "Active: {}   AP {}   HP {}/{}   {}{status}",
            a.label(),
            a.ap_text(),
            a.hp,
            a.max_hp,
            a.mech_text()
        );
        out.push(line(text, Style::Accent));
        let piles = a.cards.as_ref().map(|c| format!("   (draw {}, discard {})", c.draw_pile, c.discard_pile));
        let items = if a.items.is_empty() { String::new() } else { format!("   Items: {}", item_text(&a.items)) };
        out.push(line(format!("Hand: {}{}{items}", card_keys(a.hand()), piles.unwrap_or_default()), Style::Normal));
    }
    // One time for all lines: the core needs much time for this list.
    let infos = game.legal_actions();
    let legal = actions_of(&infos);
    for (id, actions) in offers(&legal, view.active_unit.unwrap_or_default(), selected) {
        let name = view.unit(id).map(UnitView::label).unwrap_or_default();
        out.push(line(format!("MUTATION OFFER of {name} ({} AP: click the line)", Action::MUTATE_AP), Style::Heading));
        for action in actions {
            let text = action.to_string();
            let Some(info) = infos.iter().find(|i| i.action == text) else { continue };
            let text = format!("[click]  {text}: {}", info.description);
            out.push(Line { click: Some(action), ..line(text, Style::Good) });
        }
    }
    if let Some(card) = pending {
        out.push(line(target_prompt(card), Style::Accent));
    }

    out.push(line(UNITS_HEADING, Style::Heading));
    for u in &view.units {
        let status = if u.statuses.is_empty() { String::new() } else { format!("  {}", u.statuses.join(", ")) };
        let offer = if u.has_offer() { " + OFFER" } else { "" };
        let mutation = mutation_text(u, view.blight.limit) + offer;
        let perks = u.perks_text();
        let perks = if perks.is_empty() { perks } else { format!("  perks: {perks}") };
        let items = if u.items.is_empty() { String::new() } else { format!("  items: {}", item_text(&u.items)) };
        let text = format!(
            "{} {:<13} HP {:>2}/{:<2} AP {}  {} {}{mutation}{status}{perks}{items}",
            u.glyph(),
            u.label(),
            u.hp,
            u.max_hp,
            u.ap_text(),
            u.pos,
            u.terrain
        );
        out.push(line(text, if u.is_squad() { Style::Normal } else { Style::Bad }));
    }
    let carried = game.materials();
    out.push(line(
        format!("Squad minerals: {}   bio material: {}   apex parts: {}", carried.minerals, carried.bio, carried.apex_parts),
        Style::Dim,
    ));
    if view.blight.limit > 0 {
        out.push(line(format!("Blight {}/{}", view.blight.level, view.blight.limit), Style::Dim));
    }
    // The text of the text mode.
    out.extend(game.blight_warning_lines().into_iter().map(|text| line(text, Style::Bad).kept()));
    if view.apex.state != "dead" {
        out.extend(apex_lines(&game.planet().apex()));
    }

    if view.outcome.is_none() {
        out.push(line("THREATS (enemies in sight, attacks on their next turn)", Style::Heading));
        if view.threats.is_empty() {
            out.push(line("No enemy in sight.", Style::Dim));
        }
        for t in &view.threats {
            let Some(enemy) = view.unit(t.enemy) else { continue };
            let text = format!("{}{}", enemy.label(), threat_text(&view, t));
            out.push(line(text, if t.dormant || t.roaming { Style::Dim } else { Style::Bad }));
        }
        if let Some(text) = signs_line(&view) {
            out.push(line(text, Style::Accent));
        }
        // Only when there are no signs; the text of the text mode.
        if let Some(text) = game.far_sign_line() {
            out.push(line(text, Style::Accent));
        }
        if let Some(text) = wrecks_line(&view) {
            out.push(line(text, Style::Normal));
        }
        if let Some(text) = caches_line(&view) {
            out.push(line(text, Style::Normal));
        }
        if let Some(text) = pods_line(&view) {
            out.push(line(text, Style::Normal).kept());
        }
        if let Some(text) = traps_line(&view) {
            out.push(line(text, Style::Normal));
        }
    }
    out.extend(action_lines(game, &view, &legal, &infos));
    out
}

/// The last `count` events with a heading. Nothing for 0 events.
fn event_lines(session: &Session, count: usize) -> Vec<Line> {
    let events = session.campaign.expedition().map(|g| g.events()).unwrap_or_default();
    if count == 0 {
        return Vec::new();
    }
    let mut out = vec![line(format!("LAST {count} EVENTS"), Style::Heading)];
    for e in &events[events.len().saturating_sub(count)..] {
        out.push(line(format!("[{}] {}", e.round, e.text), Style::Dim));
    }
    out
}

fn message_line(session: &Session) -> Line {
    line(format!("> {}", session.message), Style::Accent)
}

/// All panel lines for the running expedition.
pub fn panel_lines(session: &Session) -> Vec<Line> {
    let mut out = state_lines(session);
    out.extend(event_lines(session, EVENTS_SHOWN));
    out.push(message_line(session));
    out
}

/// The panel lines as rows with the width of `area`. No row is cut: when there are more rows than the area can
/// show, the player scrolls.
pub fn panel_rows(session: &Session, area: &TextArea) -> Vec<Line> {
    wrap_lines(&panel_lines(session), area.cols())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Key;
    use crate::view::legal_actions;
    use brassblight_core::cache::ITEM_USES;
    use brassblight_core::{Planet, Upgrade};

    fn texts(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|l| l.text.as_str()).collect()
    }

    /// The text area of the open panel in the smallest window.
    fn details_area() -> TextArea {
        let frame = crate::frame::Frame::new(1280, 720, 1.0);
        TextArea::panel(&frame, frame.right_column(true))
    }

    #[test]
    fn panel_shows_the_state() {
        let s = Session::flying(4);
        let lines = panel_lines(&s);
        let t = texts(&lines);
        assert_eq!(t[0], "BRASSBLIGHT   seed 4   expedition 1   round 1");
        assert!(t.iter().any(|l| l.starts_with("Turn order: ") && l.contains(">Ada [1]<")), "{t:?}");
        assert!(t.contains(&"Active: Ada [1]   AP 3/3   HP 10/10   strider"), "{t:?}");
        assert!(t.iter().any(|l| l.starts_with("Hand: aim, jab")), "{t:?}");
        assert!(t.contains(&UNITS_HEADING) && t.contains(&"LEGAL ACTIONS (click a hex to open its menu)"));
        assert!(t.iter().any(|l| l.starts_with("THREATS")), "{t:?}");
        // Fog: no enemy in sight at the start; the count and the turn order still show all nine.
        assert!(t.contains(&"No enemy in sight."), "{t:?}");
        let view = View::from_game(s.game());
        let sign = view.apex.sign.as_ref().expect("a sign of the Brassback");
        let who = &view.unit(sign.unit).unwrap().name;
        let line = format!(
            "Enemies: 9 remain (goal: destroy the Brassback, {} of {who} {}), 9 out of sight   Extracted: 0",
            sign.direction, sign.band
        );
        assert!(t.contains(&line.as_str()), "{line}: {t:?}");
        let order = t.iter().find(|l| l.starts_with("Turn order: ")).unwrap();
        assert_eq!(order.matches('?').count(), 9, "{order}");
        // After the death of the Brassback the line says what to do.
        let mut dead = view.clone();
        (dead.apex.state, dead.apex.sign) = ("dead".to_string(), None);
        assert_eq!(goal_text(&dead), "the Brassback is dead: extract at L to win");
        // Every legal action is listed with its click or its button.
        let n = s.game().legal_actions().len();
        let first = t.iter().position(|l| l.starts_with("LEGAL ACTIONS")).unwrap() + 1;
        assert!(t[first..first + n].iter().all(|l| l.starts_with("click ") || l.starts_with("button ")), "{t:?}");
        assert!(t[first + n - 2].starts_with("click ") && t[first + n - 2].contains("extract (0 AP)"), "{t:?}");
        assert!(t[first + n - 1].starts_with("button End turn") && t[first + n - 1].contains("end_turn (0 AP)"), "{t:?}");
        // At most 10 events, then the message.
        let events = t.iter().position(|l| *l == "LAST 10 EVENTS").unwrap();
        assert!(t.len() - events - 2 <= EVENTS_SHOWN);
        assert!(t.last().unwrap().starts_with("> "));
    }

    #[test]
    fn the_panel_names_the_apex_of_the_planet() {
        let mut s = Session::new(1);
        s.apply_all(&["select fumefen".to_string(), "launch".to_string()]).unwrap();
        let lines = panel_lines(&s);
        let t = texts(&lines);
        assert!(t.iter().any(|l| l.starts_with("Enemies: 9 remain (goal: destroy the Sporemaw, ")), "{t:?}");
        assert!(!t.iter().any(|l| l.contains("Brassback")), "{t:?}");
        // The state above the units has the same number of rows as on Rustmoor.
        let units = |lines: &[Line]| texts(lines).iter().position(|l| *l == UNITS_HEADING);
        assert_eq!(units(&lines), units(&panel_lines(&Session::flying(1))));
        let mut dead = View::from_game(s.game());
        dead.apex.state = "dead".to_string();
        assert_eq!(goal_text(&dead), "the Sporemaw is dead: extract at L to win");
    }

    #[test]
    fn the_active_line_shows_the_mech_and_the_trait_in_one_row() {
        let mut s = Session::new(1);
        s.apply_all(&["hire sabeth 1".to_string(), "launch".to_string()]).unwrap();
        let mut view = View::from_game(s.game());
        let rows = panel_rows(&s, &details_area());
        assert!(rows.iter().any(|r| r.text == "Active: Sabeth [1]   AP 3/3   HP 10/10   strider, mechanic"), "{rows:#?}");
        // An enemy that was never a squad unit has no mech.
        (view.units[0].mech, view.units[0].skill) = (None, None);
        assert_eq!(view.units[0].mech_text(), "");
    }

    #[test]
    fn panel_shows_signs() {
        // A seed without a sign at the start (no Spitter 6 hexes from a squad unit): no Signs line.
        let quiet = |s: &Session| View::from_game(s.game()).signs.is_empty();
        let (seed, start) = (1..=20).map(|seed| (seed, Session::flying(seed))).find(|(_, s)| quiet(s)).unwrap();
        assert!(!texts(&panel_lines(&start)).iter().any(|l| l.starts_with("Signs: ")));
        // Ada scouts 3 hexes in one of the six directions until a sign appears.
        let with = brassblight_core::hex::DIRECTIONS
            .iter()
            .find_map(|d| {
                let mut s = Session::flying(seed);
                let go = Action::Go { to: Hex::new(3 * d.q, 3 * d.r) };
                (s.campaign.expedition_act(&go).is_ok() && !View::from_game(s.game()).signs.is_empty()).then_some(s)
            })
            .expect("a sign after Ada scouts 3 hexes");
        let lines = panel_lines(&with);
        let signs = texts(&lines).into_iter().find(|l| l.starts_with("Signs: ")).expect("a Signs line").to_string();
        let first = &View::from_game(with.game()).signs[0];
        assert!(first.count >= 1);
        assert!(signs.contains(&format!(" {} {}", first.direction, first.band)), "{signs}");
        assert!(!signs.contains('('), "no positions: {signs}");

        // A merged sign shows its count as x2; a sign without `count` (older JSON) reads as 1.
        let mut json = with.game().snapshot();
        json["signs"] = serde_json::json!([
            { "unit": 1, "direction": "W", "band": "4-6", "count": 2 },
            { "unit": 1, "direction": "E", "band": "1-3" }
        ]);
        let view: View = serde_json::from_value(json).unwrap();
        assert_eq!(signs_line(&view).unwrap(), "Signs: Ada W 4-6 x2, Ada E 1-3");
    }

    #[test]
    fn panel_shows_the_wrecks() {
        let s = Session::flying(1);
        let lines = panel_lines(&s);
        let text = texts(&lines).into_iter().find(|l| l.starts_with("Wrecks (W): ")).expect("a Wrecks line").to_string();
        for w in s.game().wrecks() {
            assert!(text.contains(&format!("{} {}", w.content.key(), w.pos)), "{text}");
        }
        let mut view = View::from_game(s.game());
        view.wrecks.truncate(1);
        view.wrecks[0].salvaged = true;
        assert_eq!(wrecks_line(&view).unwrap(), format!("Wrecks (W): salvaged {}", view.wrecks[0].pos));
    }

    #[test]
    fn panel_shows_the_caches_and_the_perks() {
        let s = Session::flying(1);
        let lines = panel_lines(&s);
        let text = texts(&lines).into_iter().find(|l| l.starts_with("Caches (C): ")).expect("a Caches line").to_string();
        for c in s.game().caches() {
            assert!(text.contains(&format!("{} {}", c.content.key(), c.pos)), "{text}");
        }
        assert!(!texts(&lines).iter().any(|l| l.contains("perks: ")), "{lines:?}");
        let mut view = View::from_game(s.game());
        view.caches.truncate(1);
        view.caches[0].searched = true;
        assert_eq!(caches_line(&view).unwrap(), format!("Caches (C): searched {}", view.caches[0].pos));
        // A unit that searches a perk cache has the perk in its line.
        let game = with_perk();
        let perk = View::from_game(&game).units.iter().map(UnitView::perks_text).find(|p| !p.is_empty()).unwrap();
        let lines = game_lines(&game, "", None, None);
        assert!(texts(&lines).iter().any(|l| l.ends_with(&format!("  perks: {perk}"))), "{lines:?}");
    }

    #[test]
    fn panel_shows_the_pods() {
        let s = Session::flying(1);
        let pods = s.game().pods().to_vec();
        let expected = format!("Pods (*): {}", pods.iter().map(|p| format!("full {}", p.pos)).collect::<Vec<_>>().join(", "));
        assert!(texts(&panel_lines(&s)).contains(&expected.as_str()), "{expected}");
        let mut view = View::from_game(s.game());
        view.pods.truncate(1);
        view.pods[0].absorbed = true;
        assert_eq!(pods_line(&view).unwrap(), format!("Pods (*): empty {}", pods[0].pos));
        view.pods.clear();
        assert_eq!(pods_line(&view), None);
    }

    /// The absorb action is in the panel, and its warning is below it. The unit waits on the pod until the blight makes
    /// the new mutation 12 or more.
    #[test]
    fn panel_shows_absorb_and_its_warning() {
        let area = details_area();
        let (mut plain, mut warned) = (0, 0);
        // At least 8 seeds, and more until one unit lives long enough on its pod for the warning.
        for seed in 1..=60 {
            if seed > 8 && warned > 0 {
                break;
            }
            let mut game = Game::new(seed);
            let at = game.pods()[0].pos;
            while game.outcome().is_none() {
                if let Some(info) = game.legal_actions().into_iter().find(|i| i.action == "absorb") {
                    let rows = wrap_lines(&game_lines(&game, "", None, None), area.cols());
                    let row = rows.iter().find(|r| r.text.contains(" absorb (1 AP)")).expect("the absorb row");
                    assert!(row.text.starts_with(&format!("click {at}")), "{row:?}");
                    assert!(rows.iter().any(|r| r.text.starts_with("Pods (*): ")), "{rows:#?}");
                    let text = rows.iter().map(|r| r.text.trim()).collect::<Vec<_>>().join(" ");
                    match &info.warning {
                        Some(warning) => {
                            assert!(warning.starts_with("[this pod gives "), "{warning}");
                            assert!(text.contains(&format!("! {warning}")), "{warning}: {rows:#?}");
                            warned += 1;
                        }
                        None => plain += 1,
                    }
                    game.act(&Action::EndTurn).unwrap();
                } else if game.act(&Action::Go { to: at }).is_err() {
                    game.act(&Action::EndTurn).unwrap();
                }
            }
        }
        assert!(plain > 0 && warned > 0, "{plain} {warned}");
    }

    #[test]
    fn the_goal_says_that_the_terrain_hides_the_apex() {
        let mut view = View::from_game(&Game::new(1));
        assert!(!goal_text(&view).contains("hidden by"), "the apex starts far away");
        let sign = view.apex.sign.as_mut().unwrap();
        (sign.blocked, sign.pos) = (true, Some(Hex::new(5, -4)));
        let text = goal_text(&view);
        assert!(text.ends_with(", hidden by rock or ridge, seismograph: at (5, -4)"), "{text}");
    }

    /// The first game (from seed 1 on) in which a unit searches a perk cache. The squad walks with `go`.
    fn with_perk() -> Game {
        with_cache(&["boiler", "barrel"])
    }

    /// The first game (from seed 1 on) in which a unit searches a cache with one of these contents and has AP
    /// left.
    fn with_cache(contents: &[&str]) -> Game {
        for seed in 1..=40 {
            let mut game = Game::new(seed);
            let caches = View::from_game(&game).caches;
            let Some(target) = caches.iter().find(|c| contents.contains(&c.content.as_str())).map(|c| c.pos) else {
                continue;
            };
            for _ in 0..40 {
                let unit = game.active_label();
                if game.act(&Action::Search).is_ok() {
                    if game.active_label() == unit {
                        return game;
                    }
                    break;
                }
                if game.outcome().is_some() {
                    break;
                }
                if game.act(&Action::Go { to: target }).is_err() {
                    game.act(&Action::EndTurn).unwrap();
                }
            }
        }
        panic!("no game with a perk");
    }

    /// The action of a squad that wants traps: it searches caches, places a trap when it can and walks to the
    /// trap cache. `None` when it has nothing of this to do.
    fn trapper(game: &Game) -> Option<Action> {
        let legal = legal_actions(game);
        if let Some(a) = legal.iter().find(|a| matches!(a, Action::Search | Action::PlaceTrap { .. })) {
            return Some(a.clone());
        }
        let view = View::from_game(game);
        let at = view.caches.iter().find(|c| c.content == "trap" && !c.searched)?.pos;
        let step = legal.iter().filter_map(|a| match a {
            Action::Move { to } => Some((to.distance(at), a)),
            _ => None,
        });
        let nearest = step.min_by_key(|(d, _)| *d).filter(|(d, _)| *d < view.active().unwrap().pos.distance(at));
        nearest.map(|(_, a)| a.clone())
    }

    /// The items, the trap line and the target lines of a trap.
    #[test]
    fn panel_shows_the_traps() {
        let mut game = with_cache(&["trap"]);
        let row = |game: &Game, start: &str| {
            let lines = game_lines(game, "", None, None);
            texts(&lines).into_iter().find(|l| l.starts_with(start)).map(str::to_string)
        };
        assert!(row(&game, "Hand: ").unwrap().ends_with(&format!("trap x{ITEM_USES}")));
        assert_eq!(row(&game, "Traps (T): "), None);
        let place: Vec<Action> = legal_actions(&game).into_iter().filter(|a| matches!(a, Action::PlaceTrap { .. })).collect();
        let lines = game_lines(&game, "", None, None);
        for action in &place {
            let Action::PlaceTrap { at } = action else { unreachable!() };
            let shown = |l: &&str| l.starts_with(&format!("click {at}")) && l.contains(&format!(" {action} (1 AP)"));
            assert!(texts(&lines).iter().any(shown), "{action}: {lines:#?}");
        }
        let Action::PlaceTrap { at } = place[0] else { unreachable!() };
        game.act(&place[0]).unwrap();
        assert_eq!(row(&game, "Traps (T): ").unwrap(), format!("Traps (T): {at}"));
        let prompt = game_lines(&game, "", Some(Card::Trap), None);
        assert!(texts(&prompt).contains(&"Trap: click a highlighted hex (Esc cancels)."));
    }

    /// The panel names the trap that stops an enemy, and no attack of this enemy.
    #[test]
    fn panel_shows_the_threat_that_a_trap_stops() {
        let found = (1..=40).any(|seed| {
            let mut game = Game::on_planet(seed, Planet::Rustmoor, &Game::basic_squad());
            for _ in 0..200 {
                if game.outcome().is_some() {
                    return false;
                }
                let view = View::from_game(&game);
                if let Some((t, trap)) = view.threats.iter().find_map(|t| Some((t, t.trap?))) {
                    let label = view.unit(t.enemy).unwrap().label();
                    let lines = game_lines(&game, "", None, None);
                    let t = texts(&lines);
                    assert!(t.contains(&format!("{label}: no attack [trap at {trap} stops it]").as_str()), "{t:?}");
                    assert!(!t.iter().any(|l| l.starts_with(&format!("{label} -> "))), "{t:?}");
                    return true;
                }
                game.act(&trapper(&game).unwrap_or_else(|| hunter(&game, 1))).unwrap();
            }
            false
        });
        assert!(found, "a trap that stops an enemy in sight");
    }

    #[test]
    fn only_the_active_unit_has_an_ap_number() {
        let s = Session::flying(1);
        let lines = panel_lines(&s);
        let row = |start: &str| texts(&lines).into_iter().find(|l| l.starts_with(start)).unwrap().to_string();
        assert!(row("1 Ada [1]").contains(" AP 3/3 "), "{lines:?}");
        assert!(row("2 Brask [2]").contains(" AP -/3 ") && row("3 Cog [3]").contains(" AP -/3 "), "{lines:?}");
    }

    /// The action of a squad that hunts from round `start` on: it takes bonuses, salvages, hits an enemy when
    /// it can, and walks to the nearest enemy in sight, else to the apex. Before `start` it ends its turns.
    fn hunter(game: &Game, start: u32) -> Action {
        let legal = legal_actions(game);
        if let Some(a) = legal.iter().find(|a| matches!(a, Action::Mutate { .. })) {
            return a.clone();
        }
        if game.round() < start {
            return Action::EndTurn;
        }
        let strike = |a: &&Action| match a {
            Action::Attack { .. } | Action::Salvage => true,
            Action::Play { card, .. } => matches!(card, Card::Harpoon | Card::Jab),
            _ => false,
        };
        if let Some(a) = legal.iter().find(|a| hits_apex(a)).or_else(|| legal.iter().find(strike)) {
            return a.clone();
        }
        let view = View::from_game(game);
        let Some(active) = view.active() else { return Action::EndTurn };
        let foe = view.units.iter().filter(|u| !u.is_squad()).map(|u| u.pos).min_by_key(|h| h.distance(active.pos));
        let far = |h: Hex| foe.map_or_else(|| apex_distance(&view, h), |f| f.distance(h));
        let step = legal.iter().filter_map(|a| match a {
            Action::Move { to } | Action::Climb { to } => Some((far(*to), a)),
            _ => None,
        });
        let nearest = step.min_by_key(|(d, _)| *d).filter(|(d, _)| *d < far(active.pos));
        nearest.map_or(Action::EndTurn, |(_, a)| a.clone())
    }

    /// The panel shows the warnings and the notes of the text mode with the same words: a kill warning,
    /// `[wakes ...]`, a HAND NOTE and the RETURN line, each in a real game.
    #[test]
    fn the_panel_shows_the_warnings_and_the_notes_of_the_text_mode() {
        let mut found = [false; 4];
        'search: for seed in 1..=60 {
            for (planet, start) in [(Planet::Fumefen, 1), (Planet::Rustmoor, 11)] {
                let mut game = Game::on_planet(seed, planet, &Game::basic_squad());
                for _ in 0..200 {
                    if game.outcome().is_some() {
                        break;
                    }
                    let lines = game_lines(&game, "", None, None);
                    let list = lines.iter().position(|l| l.text.starts_with("LEGAL ACTIONS")).unwrap();
                    // The notes are above the list.
                    let (notes, hint) = (game.action_notes(), game.return_hint());
                    for note in notes.iter().chain(&hint) {
                        assert!(lines[..list].iter().any(|l| l.keep && l.text == *note), "{note}: {lines:#?}");
                    }
                    // Each warning is on the line below its action.
                    for info in game.legal_actions() {
                        let Some(warning) = info.warning else { continue };
                        let at = lines.iter().position(|l| l.text.contains(&format!(" {} (", info.action))).unwrap();
                        assert_eq!(lines[at + 1].text, format!("    ! {warning}"), "{lines:#?}");
                        assert!(lines[at].keep && lines[at + 1].keep && lines[at + 1].style == Style::Bad);
                        found[0] |= warning.starts_with("[a kill gives ");
                        found[1] |= warning.starts_with("[wakes ");
                    }
                    found[2] |= notes.iter().any(|n| n.starts_with("HAND NOTE: "));
                    found[3] |= hint.is_some_and(|h| h.starts_with("RETURN: "));
                    if found == [true; 4] {
                        break 'search;
                    }
                    game.act(&hunter(&game, start)).unwrap();
                }
            }
        }
        assert_eq!(found, [true; 4], "kill, wakes, HAND NOTE, RETURN");
    }

    /// Random games, hunts and games with traps (seeds 9-12): all rows of the notes and of the actions with a
    /// warning are in the panel. Each part has its own seeds, so that the parts run at the same time.
    #[test]
    fn the_panel_never_cuts_a_warning_or_a_note_part_1() {
        check_that_nothing_is_cut(1..=2, 0);
    }

    #[test]
    fn the_panel_never_cuts_a_warning_or_a_note_part_2() {
        check_that_nothing_is_cut(3..=4, 0);
    }

    #[test]
    fn the_panel_never_cuts_a_warning_or_a_note_part_3() {
        check_that_nothing_is_cut(5..=6, 0);
    }

    #[test]
    fn the_panel_never_cuts_a_warning_or_a_note_part_4() {
        check_that_nothing_is_cut(7..=8, 0);
    }

    #[test]
    fn the_panel_never_cuts_a_warning_or_a_note_with_traps_part_1() {
        check_that_nothing_is_cut(9..=10, 25);
    }

    #[test]
    fn the_panel_never_cuts_a_warning_or_a_note_with_traps_part_2() {
        check_that_nothing_is_cut(11..=12, 25);
    }

    /// `traps` is the number of states with a trap at least.
    fn check_that_nothing_is_cut(seeds: std::ops::RangeInclusive<u64>, traps: usize) {
        let area = details_area();
        let (mut kept, mut with_traps) = (0, 0);
        for seed in seeds {
            for planet in [Planet::Rustmoor, Planet::Fumefen] {
                let mut s = Session::new(seed);
                if planet == Planet::Fumefen {
                    s.apply_all(&["select fumefen".to_string()]).unwrap();
                }
                s.key(Key::Launch);
                let mut rng = brassblight_core::Rng::new(seed);
                for _ in 0..150 {
                    let Some(game) = s.campaign.expedition() else { break };
                    let rows = panel_rows(&s, &area);
                    let lines: Vec<Line> = state_lines(&s).into_iter().filter(|l| l.keep).collect();
                    for row in wrap_lines(&lines, area.cols()) {
                        assert!(rows.contains(&row), "{planet} {seed}: {}: {rows:#?}", row.text);
                        kept += 1;
                    }
                    let legal: Vec<Action> = legal_actions(game).into_iter().filter(|a| *a != Action::Extract).collect();
                    let random = legal[(rng.next_u64() % legal.len() as u64) as usize].clone();
                    let trap = matches!(random, Action::PlaceTrap { .. }) || !game.traps().is_empty();
                    with_traps += usize::from(trap);
                    let action = if seed > 8 {
                        // Half of the steps are random, so that the trap actions stay in the list for some time.
                        trapper(game).filter(|_| rng.below(2) == 0).unwrap_or(random)
                    } else if seed % 2 == 0 {
                        hunter(game, 1)
                    } else {
                        random
                    };
                    s.apply_all(&[action.to_string()]).unwrap();
                }
            }
        }
        assert!(kept > 150 && with_traps >= traps, "{kept} {with_traps}");
    }

    #[test]
    fn panel_shows_blight() {
        let s = Session::flying(4);
        let t = panel_lines(&s);
        let t = texts(&t);
        let minerals = t.iter().position(|l| l.starts_with("Squad minerals: ")).unwrap();
        assert_eq!(t[minerals + 1], "Blight 0/15");
        assert_eq!(View::from_game(s.game()).blight.limit, 15);
        assert_eq!(View::from_game(s.game()).blight.rounds_left, 19);
        // An older JSON state without `rounds_left` still reads.
        let mut json = s.game().snapshot();
        json["blight"].as_object_mut().unwrap().remove("rounds_left");
        let view: View = serde_json::from_value(json).unwrap();
        assert_eq!((view.blight.level, view.blight.limit, view.blight.rounds_left), (0, 15, 0));
        // An older JSON state without `blight` still reads (no Blight line then).
        let mut json = s.game().snapshot();
        json.as_object_mut().unwrap().remove("blight");
        let view: View = serde_json::from_value(json).unwrap();
        assert_eq!((view.blight.level, view.blight.limit), (0, 0));
    }

    #[test]
    fn panel_shows_the_mutation_of_squad_units() {
        let s = Session::flying(4);
        let lines = panel_lines(&s);
        let ada = texts(&lines).into_iter().find(|l| l.starts_with("1 Ada [1]")).expect("the line of Ada").to_string();
        assert!(ada.ends_with("  mut 0/15, turns in 19"), "{ada}");
        let mut unit = View::from_game(s.game()).units[0].clone();
        let mut text = |mutation: Option<u32>, turns_in: Option<u32>| {
            (unit.mutation, unit.turns_in) = (mutation, turns_in);
            mutation_text(&unit, 15)
        };
        assert_eq!(text(Some(11), Some(4)), "  mut 11/15, turns in 4");
        assert_eq!(text(Some(12), Some(3)), "  mut 12/15 unstable, turns in 3");
        assert_eq!(text(Some(16), Some(1)), "  mut 16/15 unstable, turns in 1");
        assert_eq!(text(Some(15), Some(0)), "  mut 15/15 unstable, turns this round");
        assert_eq!(text(None, None), "");
        // An older JSON state without the estimate still reads.
        assert_eq!(text(Some(5), None), "  mut 5/15");
    }

    /// The panel has the estimate of the rules for each squad unit, up to the round in which the units turn.
    #[test]
    fn panel_shows_the_turn_estimate_of_the_rules() {
        let mut game = Game::new(1);
        let mut rounds = 0;
        while game.outcome().is_none() {
            let lines = game_lines(&game, "", None, None);
            for u in game.snapshot()["units"].as_array().unwrap().iter().filter(|u| u["faction"] == "squad") {
                let (id, n) = (u["id"].as_u64().unwrap(), u["turns_in"].as_u64().unwrap());
                let row = lines.iter().find(|l| l.text.starts_with(&format!("{id} "))).unwrap();
                let part = if n == 0 { ", turns this round".to_string() } else { format!(", turns in {n}") };
                assert!(row.text.contains(&part), "{part}: {}", row.text);
            }
            rounds = game.round();
            game.act(&Action::EndTurn).unwrap();
        }
        assert!(rounds > 5, "the blight starts: round {rounds}");
    }

    #[test]
    fn panel_shows_the_items() {
        let game = with_item();
        let view = View::from_game(&game);
        let unit = view.active().unwrap();
        let item = &unit.items[0];
        let name = item.item.key();
        let lines = game_lines(&game, "", None, None);
        let t = texts(&lines);
        let hand = t.iter().find(|l| l.starts_with("Hand: ")).unwrap();
        assert!(hand.ends_with(&format!("   Items: {name} x{ITEM_USES}")), "{hand}");
        assert!(t.iter().any(|l| l.starts_with(&unit.glyph()) && l.ends_with(&format!("  items: {name} x{ITEM_USES}"))), "{t:?}");
        // Only the unit that searched has items.
        assert_eq!(t.iter().filter(|l| l.contains("  items: ")).count(), 1, "{t:?}");
    }

    /// The first game (from seed 1 on) in which the active unit has a surge and AP left.
    fn with_item() -> Game {
        with_cache(&["surge"])
    }

    /// The panel never has longer rows than the area, and it has all lines of the state (the player scrolls).
    #[test]
    fn the_panel_has_all_lines_and_no_long_row() {
        let area = details_area();
        for seed in 1..=4 {
            let mut s = Session::flying(seed);
            let mut rng = brassblight_core::Rng::new(seed + 100);
            for _ in 0..100 {
                let Some(game) = s.campaign.expedition() else { break };
                let rows = panel_rows(&s, &area);
                assert!(rows.iter().all(|r| r.text.chars().count() <= area.cols()), "{rows:?}");
                assert!(rows.len() >= panel_lines(&s).len());
                assert!(!rows.iter().any(|r| r.text.contains("more rows do not fit")), "{rows:#?}");
                let legal: Vec<Action> = legal_actions(game).into_iter().filter(|a| *a != Action::Extract).collect();
                let pick = &legal[(rng.next_u64() % legal.len() as u64) as usize];
                s.apply_all(&[pick.to_string()]).unwrap();
            }
        }
    }

    /// Random walks and hunts of a squad with springs and the seismograph: the panel cuts nothing, it shows each
    /// target hex and each warning of a leap, and only a unit with a leap in its hand has these lines.
    #[test]
    fn the_panel_shows_all_leaps() {
        let area = details_area();
        let (mut leaps, mut wakes) = (0, 0);
        for seed in 1..=8 {
            let mut s = Session::new(seed);
            let script = "analyse bio; research springs; fit springs 1; fit springs 2; fit springs 3; launch";
            s.apply_all(&script.split("; ").map(str::to_string).collect::<Vec<_>>()).unwrap();
            let mut rng = brassblight_core::Rng::new(seed);
            for _ in 0..120 {
                let Some(game) = s.campaign.expedition() else { break };
                let rows = panel_rows(&s, &area);
                assert!(!rows.iter().any(|r| r.text.contains("more rows do not fit")), "{rows:#?}");
                let text = rows.iter().map(|r| r.text.trim()).collect::<Vec<_>>().join(" ");
                let infos = game.legal_actions();
                let mut targets = 0;
                for info in infos.iter().filter(|i| i.action.starts_with("play leap ")) {
                    assert!(text.contains(&format!("{} (1 AP)", info.action)), "{}: {rows:#?}", info.action);
                    if let Some(warning) = &info.warning {
                        assert!(text.contains(&format!("! {warning}")), "{warning}: {rows:#?}");
                        wakes += 1;
                    }
                    targets += 1;
                }
                let in_hand = View::from_game(game).active().unwrap().hand().contains(&Card::Leap);
                assert!(targets == 0 || in_hand);
                assert_eq!(text.contains("play leap "), targets > 0, "{rows:#?}");
                leaps += targets;
                let legal: Vec<Action> = legal_actions(game).into_iter().filter(|a| *a != Action::Extract).collect();
                let random = legal[(rng.next_u64() % legal.len() as u64) as usize].clone();
                let action = if seed % 2 == 0 { hunter(game, 1) } else { random };
                s.apply_all(&[action.to_string()]).unwrap();
            }
        }
        assert!(leaps > 100 && wakes > 5, "{leaps} {wakes}");
    }

    /// The hexes from `at` to the apex: the distance when it is in sight, else a step in the direction of
    /// its sign counts as nearer.
    fn apex_distance(view: &View, at: Hex) -> i32 {
        if let Some(apex) = view.unit(APEX_ID) {
            return at.distance(apex.pos);
        }
        let Some(sign) = &view.apex.sign else { return 0 };
        let d = match sign.direction.as_str() {
            "E" => Hex::new(20, 0),
            "NE" => Hex::new(20, -20),
            "NW" => Hex::new(0, -20),
            "W" => Hex::new(-20, 0),
            "SW" => Hex::new(-20, 20),
            _ => Hex::new(0, 20),
        };
        at.distance(d)
    }

    /// The first game (from seed 1 on) in which the active unit can do an action on the apex that starts
    /// with `wanted`. The squad salvages wrecks on its way and walks to the apex.
    fn with_apex_target(planet: Planet, wanted: &str) -> Game {
        for seed in 1..=60 {
            let mut game = Game::on_planet(seed, planet, &Game::basic_squad());
            for _ in 0..200 {
                let legal = legal_actions(&game);
                if legal.iter().any(|a| hits_apex(a) && a.to_string().starts_with(wanted)) {
                    return game;
                }
                let view = View::from_game(&game);
                let Some(active) = view.active() else { break };
                // For the harpoon the squad first goes to the wrecks with it.
                let wreck = view.wrecks.iter().find(|w| wanted.contains("harpoon") && !w.salvaged && w.content == Card::Harpoon);
                let far = |h: Hex| wreck.map_or_else(|| apex_distance(&view, h), |w| w.pos.distance(h));
                let step = legal.iter().filter_map(|a| match a {
                    Action::Move { to } | Action::Climb { to } => Some((far(*to), a)),
                    _ => None,
                });
                let nearest = step.min_by_key(|(d, _)| *d).filter(|(d, _)| *d < far(active.pos)).map(|(_, a)| a);
                let action = legal.iter().find(|a| **a == Action::Salvage).or(nearest).unwrap_or(&Action::EndTurn);
                game.act(action).unwrap();
            }
        }
        panic!("{planet}: no game with '{wanted}' on the apex");
    }

    #[test]
    fn the_panel_shows_the_values_of_each_apex() {
        for planet in Planet::ALL {
            let kind = planet.apex();
            let lines = game_lines(&Game::on_planet(1, planet, &Game::basic_squad()), "", None, None);
            let t = texts(&lines);
            let expected = format!(
                "Apex {}: HP {}, damage {}, speed {}, range {}, carapace {}",
                kind.name, kind.hp, kind.damage, kind.speed, kind.range, kind.carapace
            );
            let at = t.iter().position(|l| *l == expected).unwrap_or_else(|| panic!("{expected}: {t:?}"));
            assert_eq!(t[at + 1].trim() == "each mutation level ignores 1 carapace", kind.carapace > 0, "{t:?}");
        }
        assert_eq!(Planet::ALL.map(|p| p.apex().carapace > 0), [true, false, true]);
    }

    #[test]
    fn an_attack_on_the_apex_shows_the_damage_and_the_carapace_note() {
        for (planet, wanted, part) in [
            (Planet::Rustmoor, "attack 10", " damage (carapace 1"),
            (Planet::Ironreach, "attack 10", " damage (carapace 3"),
            (Planet::Fumefen, "attack 10", "  3 damage"),
            (Planet::Rustmoor, "play jab 10", "  1 damage, carapace 1 does not reduce this hit (minimum 1 damage)"),
            (Planet::Rustmoor, "play harpoon 10", "  4 damage (ignores the carapace)"),
        ] {
            let game = with_apex_target(planet, wanted);
            let lines = game_lines(&game, "", None, None);
            let row = texts(&lines).into_iter().find(|l| l.contains(&format!(" {wanted} ("))).unwrap().to_string();
            assert!(row.contains(part), "{planet}: {row}");
            // The same text as in the text mode.
            let info = game.legal_actions().into_iter().find(|a| a.action == wanted).unwrap();
            let damage = info.damage.unwrap();
            assert!(row.ends_with(&format!("%  {damage}")) && info.description.contains(&format!(", {damage}, ")), "{row}");
        }
    }

    #[test]
    fn the_panel_shows_the_blight_warnings() {
        // The squad waits on the landing zone until its mutation is near the limit.
        let mut s = Session::flying(1);
        assert!(!texts(&panel_lines(&s)).iter().any(|l| l.starts_with("BLIGHT WARNING")));
        while s.game().blight_warnings().is_empty() {
            s.key(Key::EndTurn);
        }
        let expected = s.game().blight_warning_lines();
        assert!(expected[0].starts_with("BLIGHT WARNING: ") && expected[0].contains("turns into an enemy in round"));
        let lines = panel_lines(&s);
        let shown: Vec<&Line> = lines.iter().filter(|l| l.text.starts_with("BLIGHT WARNING")).collect();
        assert_eq!(shown.iter().map(|l| l.text.clone()).collect::<Vec<_>>(), expected);
        assert!(shown.iter().all(|l| l.style == Style::Bad));
        let text = s.game().render_text();
        assert!(expected.iter().all(|l| text.contains(&format!("\n{l}\n"))), "{text}");
    }

    /// The action, the loss and the BLIGHT WARNING with `escape` show only with the device.
    #[test]
    fn the_panel_shows_the_escape_only_with_the_device() {
        for device in [false, true] {
            let mut squad = Game::basic_squad();
            if device {
                squad[0].upgrades = vec![Upgrade::Escape];
            }
            let mut game = Game::with_squad(1, &squad);
            let area = details_area();
            let mut named = false;
            // The squad waits on the landing zone until Ada turns into an enemy.
            while game.outcome().is_none() && View::from_game(&game).unit(1).is_some_and(UnitView::is_squad) {
                let ada = View::from_game(&game).active().is_some_and(|u| u.id == 1);
                let rows = wrap_lines(&game_lines(&game, "", None, None), area.cols());
                // The rows of a wrapped line start with two spaces.
                let text = rows.iter().map(|r| r.text.trim_start()).collect::<Vec<_>>().join(" ");
                assert_eq!(text.contains(" escape (1 AP)"), device && ada, "{text}");
                assert_eq!(text.contains("! the device is used; an escape carries no materials"), device && ada, "{text}");
                for warning in game.blight_warning_lines() {
                    assert!(text.contains(&warning), "{warning}: {text}");
                    named |= warning.contains("use 'escape' (1 AP)");
                }
                game.act(&Action::EndTurn).unwrap();
            }
            assert_eq!(named, device);
        }
    }

    #[test]
    fn the_panel_shows_the_far_sign() {
        // A far sign shows only without a sign: a seed where both Spitters start more than 6 hexes away.
        let s = (1..=20).map(Session::flying).find(|s| s.game().far_sign_line().is_some()).unwrap();
        let expected = s.game().far_sign_line().expect("a far sign at the start");
        assert!(expected.starts_with("FAR SIGN: "));
        assert!(texts(&panel_lines(&s)).contains(&expected.as_str()));
        assert!(s.game().render_text().contains(&format!("\n{expected}\n")));
    }

    /// The apex line, the blight warnings and the far sign are always above the legal actions: random walks on each
    /// planet, up to the end.
    #[test]
    fn the_important_lines_are_above_the_actions() {
        let area = details_area();
        let (mut warnings, mut far_signs) = (0, 0);
        for planet in Planet::ALL {
            for seed in 1..=4 {
                let mut game = Game::on_planet(seed, planet, &Game::basic_squad());
                let mut rng = brassblight_core::Rng::new(seed);
                for _ in 0..250 {
                    if game.outcome().is_some() {
                        break;
                    }
                    let head = "BRASSBLIGHT   seed 1   expedition 1";
                    let rows = wrap_lines(&game_lines(&game, head, None, None), area.cols());
                    let legal_at = rows.iter().position(|r| r.text.starts_with("LEGAL ACTIONS")).unwrap();
                    let above = |start: &str| rows[..legal_at].iter().filter(|r| r.text.starts_with(start)).count();
                    assert_eq!(above("Apex "), usize::from(View::from_game(&game).apex.state != "dead"));
                    assert_eq!(above("BLIGHT WARNING"), game.blight_warnings().len());
                    assert_eq!(above("FAR SIGN"), usize::from(game.far_sign_line().is_some()));
                    warnings += above("BLIGHT WARNING");
                    far_signs += above("FAR SIGN");
                    let mut legal: Vec<Action> = legal_actions(&game).into_iter().filter(|a| *a != Action::Extract).collect();
                    // Half of the seeds end turns more often, so that they reach the last rounds.
                    if seed % 2 == 0 {
                        legal.extend(vec![Action::EndTurn; legal.len()]);
                    }
                    let pick = (rng.next_u64() % legal.len() as u64) as usize;
                    game.act(&legal[pick]).unwrap();
                }
            }
        }
        assert!(warnings > 0 && far_signs > 0, "{warnings} {far_signs}");
    }

    #[test]
    fn panel_marks_each_unit_with_an_offer() {
        let mut s = Session::flying(1);
        while s.game().round() < 8 {
            s.key(Key::EndTurn);
        }
        let marks = |lines: &[Line]| texts(lines).iter().filter(|l| l.contains(" + OFFER")).count();
        let lines = panel_lines(&s);
        // Also the two units that are not active.
        assert_eq!(marks(&lines), 3, "{lines:?}");
        // One heading for each unit, the active unit first, with 3 lines below each one.
        let headings = |lines: &[Line]| -> Vec<String> {
            let texts = texts(lines);
            let at: Vec<usize> = (0..texts.len()).filter(|i| texts[*i].starts_with("MUTATION OFFER")).collect();
            for i in &at {
                assert!(texts[i + 1..i + 4].iter().all(|l| l.starts_with("[click]  mutate ")), "{texts:?}");
                assert!(!texts[i + 4].starts_with("[click]"), "{texts:?}");
            }
            at.iter().map(|i| texts[*i].to_string()).collect()
        };
        let heading = |unit: &str| format!("MUTATION OFFER of {unit} (0 AP: click the line)");
        assert_eq!(headings(&lines), ["Ada [1]", "Brask [2]", "Cog [3]"].map(heading));
        // The keys take a bonus of the first offer.
        s.key(Key::Mutate(1));
        let lines = panel_lines(&s);
        assert_eq!(marks(&lines), 2, "{lines:?}");
        assert_eq!(headings(&lines), ["Brask [2]", "Cog [3]"].map(heading));
        s.key(Key::Mutate(1));
        let lines = panel_lines(&s);
        assert_eq!(headings(&lines), ["Cog [3]"].map(heading));
        s.key(Key::Mutate(3));
        assert_eq!((marks(&panel_lines(&s)), headings(&panel_lines(&s)).len()), (0, 0));
        assert_eq!(View::from_game(s.game()).active_unit, Some(1), "it is still the turn of Ada");
    }
}
