//! The render mode's session: one `Game`, the card that waits for a target, the hex under the
//! mouse and the last message. Input goes through `click` and `key`; every change of the game goes
//! through `Game::act`, exactly as in the text mode.

use crate::input::{Key, KeyCommand, click_action, key_command};
use crate::view::{View, legal_actions};
use brassblight_core::{Action, Card, Game, Hex};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Command-line options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub seed: u64,
    /// Render the state to this PNG file, then exit (no window).
    pub screenshot: Option<PathBuf>,
    /// Apply the actions in this file (one action text per line) first.
    pub actions: Option<PathBuf>,
}

pub const USAGE: &str = "Usage: brassblight-render [--seed N] [--actions FILE] [--screenshot PATH]";

impl Options {
    /// Parses the arguments after the program name. The default seed is 1, as in the headless mode.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
        let mut opts = Options { seed: 1, ..Options::default() };
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{a} needs a value. {USAGE}"));
            match a.as_str() {
                "--seed" => {
                    let v = value()?;
                    opts.seed = v.parse().map_err(|_| format!("--seed needs a number, not '{v}'. {USAGE}"))?;
                }
                "--screenshot" => opts.screenshot = Some(PathBuf::from(value()?)),
                "--actions" => opts.actions = Some(PathBuf::from(value()?)),
                "-h" | "--help" => return Err(USAGE.to_string()),
                other => return Err(format!("unknown argument: {other}. {USAGE}")),
            }
        }
        Ok(opts)
    }
}

/// Parses an actions file: one action text per line, as in the text mode (`move 1 0`,
/// `attack 4`, `end_turn`). Empty lines and lines starting with `#` are skipped. Errors name the
/// line number.
pub fn parse_actions(text: &str) -> Result<Vec<Action>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        out.push(Action::parse(line).map_err(|e| format!("line {}: {e}", i + 1))?);
    }
    Ok(out)
}

pub struct Session {
    pub game: Game,
    pub seed: u64,
    /// Every hex the squad has seen as rock, to draw a mined rock with its own sprite (the rules
    /// treat it as scrub). Rocks under the fog are added when they come into sight.
    pub known_rocks: BTreeSet<Hex>,
    /// A card that waits for a target click.
    pub pending: Option<Card>,
    /// The hex under the mouse, if it is on the map.
    pub hover: Option<Hex>,
    /// The result of the last input, shown in the panel.
    pub message: String,
    /// True when the scene must be drawn again.
    pub dirty: bool,
}

impl Session {
    pub fn new(seed: u64) -> Session {
        let game = Game::new(seed);
        let known_rocks = View::from_game(&game).rocks();
        Session {
            game,
            seed,
            known_rocks,
            pending: None,
            hover: None,
            message: "Click a hex or press a key. R restarts.".to_string(),
            dirty: true,
        }
    }

    /// Applies `actions` in order. Stops at the first action that fails, with its number (from 1).
    pub fn apply_all(&mut self, actions: &[Action]) -> Result<(), String> {
        for (i, a) in actions.iter().enumerate() {
            let msg = self.game.act(a).map_err(|e| format!("action {} '{a}': {e}", i + 1))?;
            self.message = msg;
            self.remember_rocks();
        }
        self.dirty = true;
        Ok(())
    }

    /// Adds the rocks in sight (or remembered) to `known_rocks`.
    fn remember_rocks(&mut self) {
        self.known_rocks.extend(View::from_game(&self.game).rocks());
    }

    fn act(&mut self, action: &Action) {
        self.pending = None;
        self.message = match self.game.act(action) {
            Ok(text) => text,
            Err(e) => e,
        };
        self.remember_rocks();
        self.dirty = true;
    }

    fn units(&self) -> Vec<(u32, Hex)> {
        View::from_game(&self.game).units.iter().map(|u| (u.id, u.pos)).collect()
    }

    /// A left click on `hex`.
    pub fn click(&mut self, hex: Hex) {
        if self.game.outcome().is_some() {
            self.message = "The game is over. Press R to restart.".to_string();
            self.dirty = true;
            return;
        }
        let legal = legal_actions(&self.game);
        match click_action(&legal, &self.units(), hex, self.pending) {
            Some(action) => self.act(&action),
            None => {
                self.message = match self.pending {
                    Some(card) => format!("{} cannot target {hex}. Click a highlighted unit, or Esc to cancel.", card.name()),
                    None => format!("Nothing to do at {hex}."),
                };
                self.dirty = true;
            }
        }
    }

    /// A key press.
    pub fn key(&mut self, key: Key) {
        let view = View::from_game(&self.game);
        let hand = view.active().map(|u| u.hand().to_vec()).unwrap_or_default();
        let legal = legal_actions(&self.game);
        match key_command(key, &hand, &legal) {
            KeyCommand::Act(action) => self.act(&action),
            KeyCommand::AwaitTarget(card) => {
                self.pending = Some(card);
                self.message = format!("{}: click a highlighted unit (Esc cancels).", card.name());
            }
            KeyCommand::Restart => {
                *self = Session::new(self.seed);
                self.message = format!("Restarted with seed {}.", self.seed);
            }
            KeyCommand::Cancel => {
                self.pending = None;
                self.message = "Cancelled.".to_string();
            }
            KeyCommand::Nothing(reason) => self.message = reason,
        }
        self.dirty = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    #[test]
    fn options() {
        assert_eq!(Options::parse(args("")).unwrap(), Options { seed: 1, screenshot: None, actions: None });
        let o = Options::parse(args("--seed 4 --screenshot /tmp/bb.png --actions a.txt")).unwrap();
        assert_eq!(o.seed, 4);
        assert_eq!(o.screenshot, Some(PathBuf::from("/tmp/bb.png")));
        assert_eq!(o.actions, Some(PathBuf::from("a.txt")));
        assert!(Options::parse(args("--seed x")).unwrap_err().contains("--seed needs a number"));
        assert!(Options::parse(args("--seed")).unwrap_err().contains("--seed needs a value"));
        assert!(Options::parse(args("--fly")).unwrap_err().starts_with("unknown argument: --fly"));
    }

    #[test]
    fn actions_file() {
        let actions = parse_actions("# opening\nmove 1 -1\n\n  end_turn  \nattack 4\n").unwrap();
        assert_eq!(actions, [Action::Move { to: Hex::new(1, -1) }, Action::EndTurn, Action::Attack { target: 4 }]);
        let err = parse_actions("end_turn\nfly 1 2\n").unwrap_err();
        assert!(err.starts_with("line 2: unknown action 'fly 1 2'"), "{err}");
    }

    #[test]
    fn actions_file_accepts_mutate() {
        // Everybody waits until round 6: the blight gives each unit mutation 3 and an offer.
        let mut s = Session::new(1);
        while s.game.round() < 6 {
            s.key(Key::EndTurn);
        }
        let offer = s.game.legal_actions()[0].action.clone();
        assert!(offer.starts_with("mutate "), "{offer}");
        let actions = parse_actions(&format!("# take a bonus\n{offer}\nend_turn\n")).unwrap();
        assert!(matches!(actions[0], Action::Mutate { .. }));
        s.apply_all(&actions[..1]).unwrap();
        assert!(s.message.contains(" mutates: "), "{}", s.message);
        // The panel lists the action; it has no click or key.
        s.apply_all(&actions[1..]).unwrap();
        let lines = crate::panel::panel_lines(&s);
        assert!(lines.iter().any(|l| l.text.starts_with("no click") && l.text.contains("mutate ")), "{lines:?}");
    }

    #[test]
    fn click_moves_the_active_unit() {
        let mut s = Session::new(1);
        let to = legal_actions(&s.game)
            .into_iter()
            .find_map(|a| match a {
                Action::Move { to } => Some(to),
                _ => None,
            })
            .expect("a move");
        s.dirty = false;
        s.click(to);
        assert!(s.dirty);
        assert!(s.message.starts_with("Ada moves to "), "{}", s.message);
        assert_eq!(View::from_game(&s.game).unit(1).unwrap().pos, to);
        // A click on a hex with nothing to do changes nothing.
        let before = s.game.events().len();
        s.click(Hex::new(40, 40));
        assert_eq!(s.message, "Nothing to do at (40, 40).");
        assert_eq!(s.game.events().len(), before);
    }

    #[test]
    fn keys_end_turn_and_restart() {
        let mut s = Session::new(1);
        s.key(Key::EndTurn);
        assert!(s.message.starts_with("Ada ends the turn"), "{}", s.message);
        assert_ne!(s.game.active_label().as_deref(), Some("Ada [1]"));
        // Restart: the same start state as a new game with the same seed.
        s.key(Key::Restart);
        assert_eq!(s.game.snapshot(), Game::new(1).snapshot());
        assert_eq!(s.message, "Restarted with seed 1.");
    }

    #[test]
    fn card_keys() {
        let mut s = Session::new(1);
        let hand = View::from_game(&s.game).active().unwrap().hand().to_vec();
        // Press the key of the first card that needs no target, if any. Aim needs an enemy in sight:
        // the message gives the reason.
        if let Some(i) = hand.iter().position(|c| !c.needs_target()) {
            s.key(Key::Slot(i + 1));
            let expected = match hand[i] {
                Card::Aim => "aim needs an enemy in sight".to_string(),
                card => format!("Ada plays {}", card.name()),
            };
            assert!(s.message.contains(&expected), "{}", s.message);
        }
        s.key(Key::Slot(9));
        assert_eq!(s.message, "No card in hand slot 9.");
        s.key(Key::Cancel);
        assert_eq!((s.pending, s.message.as_str()), (None, "Cancelled."));
    }

    #[test]
    fn key_s_salvages_a_wreck() {
        let mut s = Session::new(1);
        s.key(Key::Salvage);
        assert!(s.message.starts_with("Salvage works only on a wreck (W)"), "{}", s.message);
        // Each squad unit walks to the first wreck; the first unit on it with AP left salvages.
        let at = s.game.wrecks()[0].pos;
        for _ in 0..40 {
            if legal_actions(&s.game).contains(&Action::Salvage) {
                break;
            }
            if s.game.act(&Action::Go { to: at }).is_err() {
                s.game.act(&Action::EndTurn).unwrap();
            }
        }
        let content = s.game.wrecks()[0].content;
        s.key(Key::Salvage);
        assert!(s.message.contains(&format!("salvages the wreck at {at}")), "{}", s.message);
        let view = View::from_game(&s.game);
        assert!(view.wrecks[0].salvaged && !view.wreck_marks().contains(&at));
        let cards = format!("new cards in hand: {0}, {0}", content.key());
        assert!(s.message.contains(&cards), "{}", s.message);
    }

    #[test]
    fn key_x_extracts_and_rocks_are_remembered() {
        let mut s = Session::new(1);
        let start = s.known_rocks.clone();
        // Ada starts on the landing zone: X extracts her, and Cog is next.
        s.key(Key::Extract);
        assert!(s.message.starts_with("Ada extracts at (0, 0)"), "{}", s.message);
        assert_eq!(View::from_game(&s.game).extracted, [1]);
        assert_eq!(s.game.active_label().as_deref(), Some("Cog [3]"));
        // Cog walks out two hexes (1 AP left): rocks that come into sight are added; none is
        // forgotten.
        for _ in 0..2 {
            let here = View::from_game(&s.game).active().unwrap().pos;
            let to = legal_actions(&s.game).into_iter().find_map(|a| match a {
                Action::Move { to } if to.distance(Hex::new(0, 0)) > here.distance(Hex::new(0, 0)) => Some(to),
                _ => None,
            });
            s.click(to.expect("a move away from (0, 0)"));
        }
        assert!(s.known_rocks.is_superset(&start));
        // Three hexes from (0, 0) is off the landing zone: X does nothing.
        let view = View::from_game(&s.game);
        let cog = view.active().unwrap();
        assert_eq!((cog.id, cog.pos.distance(Hex::new(0, 0))), (3, 3));
        assert!(!view.is_landing(cog.pos));
        let before = s.game.events().len();
        s.key(Key::Extract);
        assert!(s.message.starts_with("Extract works only on a landing-zone hex"), "{}", s.message);
        assert_eq!(s.game.events().len(), before);
    }

    #[test]
    fn apply_all_and_determinism() {
        let actions = parse_actions("end_turn\nend_turn\n").unwrap();
        let mut a = Session::new(7);
        a.apply_all(&actions).unwrap();
        let mut b = Session::new(7);
        b.apply_all(&actions).unwrap();
        assert_eq!(a.game.snapshot(), b.game.snapshot());
        assert_eq!(a.game.events(), b.game.events());
        let err = Session::new(7).apply_all(&[Action::Attack { target: 99 }]).unwrap_err();
        assert!(err.starts_with("action 1 'attack 99': "), "{err}");
    }
}
