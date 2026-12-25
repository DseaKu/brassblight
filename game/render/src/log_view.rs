//! The log of an expedition: all events in their order, with a heading for each round and a colour for each kind of
//! event. The events of the enemy turns are in the event list of the core already.

use crate::panel::{Line, Style};
use crate::rows::{TextArea, wrap_lines};
use crate::session::Session;
use brassblight_core::Event;

/// The kind of an event as a style: a warning, damage, an action of the squad or an action of an enemy.
/// `squad` has the names of the squad units, also of the units that left the map.
pub fn event_style(text: &str, squad: &[String]) -> Style {
    let warns = [
        "The blight grows",
        " starts hunting",
        " mutates completely",
        " mutation for the kill",
        " unstable",
        "VICTORY",
        "DEFEAT",
        "RETREAT",
    ];
    if warns.iter().any(|w| text.contains(w)) {
        return Style::Warning;
    }
    if text.contains(", HIT for ") || text.contains(" is destroyed") || text.contains(" snaps: ") {
        return Style::Damage;
    }
    // `Round 3: Ada's turn (3 AP).` starts with the round.
    let text = text.split_once(": ").filter(|(head, _)| head.starts_with("Round ")).map_or(text, |(_, rest)| rest);
    let starts = |name: &str| text.strip_prefix(name).is_some_and(|rest| rest.starts_with([' ', '\'']));
    if squad.iter().any(|name| starts(name)) {
        Style::Squad
    } else if ["Blightling", "Turned"].iter().any(|name| starts(name))
        || brassblight_core::Planet::ALL.iter().any(|p| starts(p.apex().name) || starts(&format!("The {}", p.apex().name)))
    {
        Style::Enemy
    } else {
        Style::Normal
    }
}

/// All events as lines, the newest one last. Each round has a heading.
pub fn log_lines(events: &[Event], squad: &[String]) -> Vec<Line> {
    let mut out = Vec::new();
    let mut round = None;
    for e in events {
        if round != Some(e.round) {
            round = Some(e.round);
            let heading = if e.round == 0 { "--- LANDING ---".to_string() } else { format!("--- ROUND {} ---", e.round) };
            out.push(Line::new(heading, Style::Heading));
        }
        out.push(Line::new(e.text.clone(), event_style(&e.text, squad)));
    }
    out
}

/// The names of the squad of this expedition.
pub fn squad_names(session: &Session) -> Vec<String> {
    session.campaign.roster().iter().map(|m| m.name.clone()).collect()
}

/// The rows of the log of the running expedition with the width of `area`.
pub fn log_rows(session: &Session, area: &TextArea) -> Vec<Line> {
    let events = session.campaign.expedition().map(|g| g.events()).unwrap_or_default();
    wrap_lines(&log_lines(events, &squad_names(session)), area.cols())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::legal_actions;
    use brassblight_core::Action;

    #[test]
    fn the_log_has_all_events_in_their_order_with_the_rounds() {
        let mut enemy_rows = 0;
        for seed in 1..=4 {
            let mut s = Session::flying(seed);
            let mut rng = brassblight_core::Rng::new(seed);
            for _ in 0..80 {
                let Some(game) = s.campaign.expedition() else { break };
                let events = game.events().to_vec();
                let lines = log_lines(&events, &squad_names(&s));
                let texts: Vec<&str> = lines.iter().filter(|l| l.style != Style::Heading).map(|l| l.text.as_str()).collect();
                assert_eq!(texts, events.iter().map(|e| e.text.as_str()).collect::<Vec<_>>());
                // Each event is below the heading of its round.
                let mut event = events.iter();
                let mut heading = String::new();
                for l in &lines {
                    if l.style == Style::Heading {
                        assert_ne!(l.text, heading);
                        heading = l.text.clone();
                    } else {
                        let round = event.next().unwrap().round;
                        let expected = if round == 0 { "LANDING".to_string() } else { format!("ROUND {round} ") };
                        assert!(heading.contains(&expected), "{heading}: {}", l.text);
                        enemy_rows += usize::from(l.style == Style::Enemy);
                    }
                }
                let legal: Vec<Action> = legal_actions(game).into_iter().filter(|a| *a != Action::Extract).collect();
                let pick = legal[(rng.next_u64() % legal.len() as u64) as usize].to_string();
                s.apply_all(&[pick]).unwrap();
            }
        }
        assert!(enemy_rows > 0, "the log has the events of the enemy turns");
    }

    #[test]
    fn each_kind_of_event_has_its_style() {
        let squad = ["Ada".to_string(), "Cog".to_string()];
        for (text, style) in [
            ("Ada moves to (1, 0). AP left: 2.", Style::Squad),
            ("Round 2: Cog's turn (3 AP).", Style::Squad),
            ("Round 2: Blightling a's turn (3 AP).", Style::Enemy),
            ("Blightling a moves to (4, 0). AP left: 2.", Style::Enemy),
            ("The Brassback roams to (5, -4).", Style::Enemy),
            ("Turned Ada attacks Cog [3]: 75% to hit (base 75), roll 90, MISS. AP left: 0.", Style::Enemy),
            ("Ada attacks Blightling a [4]: 75% to hit (base 75), roll 42, HIT for 3 damage. ...", Style::Damage),
            ("Blightling a is destroyed.", Style::Damage),
            ("The trap at (1, 0) snaps: Blightling a [4] takes 6 damage. HP 2/12.", Style::Damage),
            ("The blight grows: 1/15.", Style::Warning),
            ("Ada mutates completely at (1, 0) and turns into an enemy: Turned Ada [1].", Style::Warning),
            ("Adam waves.", Style::Normal),
        ] {
            assert_eq!(event_style(text, &squad), style, "{text}");
        }
    }
}
