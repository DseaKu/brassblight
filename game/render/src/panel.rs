//! The side panel as lines of text with a style each. The renderer only picks colours.

use crate::input::input_hint;
use crate::session::Session;
use crate::view::{View, legal_actions};
use brassblight_core::Hex;

/// How many of the last events the panel shows.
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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub text: String,
    pub style: Style,
}

fn line(text: impl Into<String>, style: Style) -> Line {
    Line { text: text.into(), style }
}

/// All panel lines for the current state of `session`.
pub fn panel_lines(session: &Session) -> Vec<Line> {
    let game = &session.game;
    let view = View::from_game(game);
    let mut out = Vec::new();
    out.push(line(format!("BRASSBLIGHT   seed {}   round {}", view.seed, view.round), Style::Title));

    if let Some(outcome) = &view.outcome {
        let extracted = view.extracted.len();
        let (why, style) = match outcome.as_str() {
            "victory" => (format!("{} kills and {extracted} squad unit(s) extracted.", view.kills), Style::Good),
            "retreat" => (
                format!("{extracted} squad unit(s) extracted after only {}/{} kills. Not a win.", view.kills, view.kills_required),
                Style::Bad,
            ),
            _ => ("All squad units are destroyed.".to_string(), Style::Bad),
        };
        out.push(line(format!("GAME OVER: {} - {why} Press R to restart.", outcome.to_uppercase()), style));
    }

    let need = view.kills_required.saturating_sub(view.kills);
    let goal = if need > 0 { format!("{need} more kills needed") } else { "kills done: extract at L to win".to_string() };
    out.push(line(
        format!(
            "Enemies: {} remain ({goal}), {} out of sight   Extracted: {}",
            view.enemies_remaining,
            view.hidden_enemies,
            view.extracted.len()
        ),
        Style::Accent,
    ));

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
        out.push(line(format!("Active: {}   AP {}/{}   HP {}/{}{status}", a.label(), a.ap, a.max_ap, a.hp, a.max_hp), Style::Accent));
        let hand: Vec<String> = a.hand().iter().enumerate().map(|(i, c)| format!("[{}] {}", i + 1, c.key())).collect();
        let piles = a.cards.as_ref().map(|c| format!("   (draw {}, discard {})", c.draw_pile, c.discard_pile));
        let hand = if hand.is_empty() { "empty".to_string() } else { hand.join("  ") };
        out.push(line(format!("Hand: {hand}{}", piles.unwrap_or_default()), Style::Normal));
    }
    if let Some(card) = session.pending {
        out.push(line(format!("{}: click a highlighted enemy (Esc cancels).", card.name()), Style::Accent));
    }

    out.push(line("UNITS", Style::Heading));
    for u in &view.units {
        let status = if u.statuses.is_empty() { String::new() } else { format!("  {}", u.statuses.join(", ")) };
        let text = format!(
            "{} {:<13} HP {:>2}/{:<2} AP {}/{}  {} {}{status}",
            u.glyph(),
            u.label(),
            u.hp,
            u.max_hp,
            u.ap,
            u.max_ap,
            u.pos,
            u.terrain
        );
        out.push(line(text, if u.is_squad() { Style::Normal } else { Style::Bad }));
    }
    out.push(line(format!("Squad minerals: {}", view.minerals), Style::Dim));

    if view.outcome.is_none() {
        out.push(line("THREATS (enemies in sight, attacks on their next turn)", Style::Heading));
        if view.threats.is_empty() {
            out.push(line("No enemy in sight.", Style::Dim));
        }
        for t in &view.threats {
            let Some(enemy) = view.unit(t.enemy) else { continue };
            let text = match (t.target.and_then(|id| view.unit(id)), t.target_hit()) {
                _ if t.dormant => format!("{}: dormant, does nothing until the squad comes near", enemy.label()),
                (Some(target), Some(hit)) => {
                    let step = t.move_to.map(|h| format!(" after a move to {h}")).unwrap_or_default();
                    format!("{} -> {}{step}: {}", enemy.label(), target.label(), hit.describe())
                }
                _ => format!("{}: no squad unit in reach, it walks closer", enemy.label()),
            };
            out.push(line(text, if t.dormant { Style::Dim } else { Style::Bad }));
        }
        // Signs of hidden enemies: one short line, only when there are signs.
        let signs: Vec<String> = view
            .signs
            .iter()
            .map(|s| {
                let who = view.unit(s.unit).map(|u| u.name.clone()).unwrap_or_default();
                format!("{who} {} {}", s.direction, s.band)
            })
            .collect();
        if !signs.is_empty() {
            out.push(line(format!("Signs: {}", signs.join(", ")), Style::Accent));
        }
    }

    let legal = legal_actions(game);
    if !legal.is_empty() {
        let units: Vec<(u32, Hex)> = view.units.iter().map(|u| (u.id, u.pos)).collect();
        let hand = view.active().map(|u| u.hand().to_vec()).unwrap_or_default();
        let infos = game.legal_actions();
        out.push(line("LEGAL ACTIONS (click a hex or press a key)", Style::Heading));
        for (action, info) in legal.iter().zip(&infos) {
            let hint = input_hint(action, &legal, &units, &hand).unwrap_or_else(|| "no click".to_string());
            let chance = info.hit_chance.map(|c| format!("  {c}%")).unwrap_or_default();
            out.push(line(format!("{hint:<22} {} ({} AP){chance}", info.action, info.ap_cost), Style::Normal));
        }
    }

    out.push(line(format!("LAST {EVENTS_SHOWN} EVENTS"), Style::Heading));
    let events = game.events();
    for e in &events[events.len().saturating_sub(EVENTS_SHOWN)..] {
        out.push(line(format!("[{}] {}", e.round, e.text), Style::Dim));
    }
    out.push(line(format!("> {}", session.message), Style::Accent));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::input::Key;

    fn texts(lines: &[Line]) -> Vec<&str> {
        lines.iter().map(|l| l.text.as_str()).collect()
    }

    #[test]
    fn panel_shows_the_state() {
        let s = Session::new(4);
        let lines = panel_lines(&s);
        let t = texts(&lines);
        assert_eq!(t[0], "BRASSBLIGHT   seed 4   round 1");
        assert!(t.iter().any(|l| l.starts_with("Turn order: ") && l.contains(">Ada [1]<")), "{t:?}");
        assert!(t.iter().any(|l| l.starts_with("Active: Ada [1]   AP 3/3")), "{t:?}");
        assert!(t.iter().any(|l| l.starts_with("Hand: [1] ")), "{t:?}");
        assert!(t.contains(&"UNITS") && t.contains(&"LEGAL ACTIONS (click a hex or press a key)"));
        assert!(t.iter().any(|l| l.starts_with("THREATS")), "{t:?}");
        // Fog: no enemy in sight at the start; the count and the turn order still show all six.
        assert!(t.contains(&"No enemy in sight."), "{t:?}");
        assert!(t.contains(&"Enemies: 6 remain (3 more kills needed), 6 out of sight   Extracted: 0"), "{t:?}");
        let order = t.iter().find(|l| l.starts_with("Turn order: ")).unwrap();
        assert_eq!(order.matches('?').count(), 6, "{order}");
        // Every legal action is listed with its key or click; extract with key X, end_turn with key E.
        let n = s.game.legal_actions().len();
        let first = t.iter().position(|l| l.starts_with("LEGAL ACTIONS")).unwrap() + 1;
        assert!(t[first..first + n].iter().all(|l| l.starts_with("click ") || l.starts_with("key ")), "{t:?}");
        assert!(t[first + n - 2].starts_with("key X") && t[first + n - 2].contains("extract (0 AP)"), "{t:?}");
        assert!(t[first + n - 1].starts_with("key E") && t[first + n - 1].contains("end_turn (0 AP)"), "{t:?}");
        // At most 10 events, then the message.
        let events = t.iter().position(|l| *l == "LAST 10 EVENTS").unwrap();
        assert!(t.len() - events - 2 <= EVENTS_SHOWN);
        assert!(t.last().unwrap().starts_with("> "));
    }

    #[test]
    fn panel_shows_signs() {
        // The first seed with a sign at the start; a seed without signs has no Signs line.
        let with = (1..=40).map(Session::new).find(|s| !View::from_game(&s.game).signs.is_empty()).expect("a seed with signs");
        let lines = panel_lines(&with);
        let signs = texts(&lines).into_iter().find(|l| l.starts_with("Signs: ")).expect("a Signs line").to_string();
        let first = &View::from_game(&with.game).signs[0];
        assert!(signs.contains(&format!(" {} {}", first.direction, first.band)), "{signs}");
        assert!(!signs.contains('('), "no positions: {signs}");
        let without = (1..=40).map(Session::new).find(|s| View::from_game(&s.game).signs.is_empty()).expect("a seed without");
        assert!(!texts(&panel_lines(&without)).iter().any(|l| l.starts_with("Signs: ")));
    }

    #[test]
    fn panel_shows_the_outcome() {
        // All three extract at once, without kills: a retreat.
        let mut s = Session::new(1);
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        assert!(s.game.outcome().is_some());
        let lines = panel_lines(&s);
        let over = lines.iter().find(|l| l.text.starts_with("GAME OVER: ")).expect("a game over line");
        assert_eq!(
            over.text,
            "GAME OVER: RETREAT - 3 squad unit(s) extracted after only 0/3 kills. Not a win. Press R to restart."
        );
        assert_eq!(over.style, Style::Bad);
        assert!(texts(&lines).contains(&"Enemies: 6 remain (3 more kills needed), 6 out of sight   Extracted: 3"));
        // No legal actions and no threats when the game is over.
        assert!(!texts(&lines).iter().any(|l| l.starts_with("LEGAL ACTIONS") || l.starts_with("THREATS")));
    }
}
