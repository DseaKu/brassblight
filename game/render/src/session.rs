//! The render mode's session: one `Campaign`, the card or choice that waits for a target, the open
//! view, the hex under the mouse and the last message. Input goes through `click_at` and `key`; every
//! change of the state goes through `Campaign::ship_act` and `Campaign::expedition_act`, exactly as in the
//! text mode.

use crate::input::{Key, KeyCommand, click_action, far_move, key_command, slot_of, target_prompt, wrong_target};
use crate::map_layout;
use crate::panel::Click;
use crate::rows::screen_rows;
use crate::view::{View, legal_actions};
use brassblight_core::{Action, Campaign, Card, Game, Hex, Model, Pilot, ShipAction, Upgrade};
use std::collections::BTreeSet;
use std::fmt;
use std::path::PathBuf;

/// Command-line options.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    pub seed: u64,
    /// Render the state to this PNG file, then exit (no window).
    pub screenshot: Option<PathBuf>,
    /// Apply the actions in this file (one action text per line) first.
    pub actions: Option<PathBuf>,
    /// Open the market view (after the actions).
    pub market: bool,
    /// Select this card of the active unit (after the actions), so that the map marks its targets.
    pub card: Option<Card>,
    /// Render the sprite sheet and not the state. Only with `screenshot`.
    pub sprites: bool,
}

pub const USAGE: &str =
    "Usage: brassblight-render [--seed N] [--actions FILE] [--market] [--card KEY] [--screenshot PATH [--sprites]]";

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
                "--market" => opts.market = true,
                "--card" => {
                    let v = value()?;
                    let card = Card::from_key(&v);
                    opts.card = Some(card.ok_or_else(|| format!("--card needs a card key, not '{v}'. {USAGE}"))?);
                }
                "--sprites" => opts.sprites = true,
                "-h" | "--help" => return Err(USAGE.to_string()),
                other => return Err(format!("unknown argument: {other}. {USAGE}")),
            }
        }
        if opts.sprites && opts.screenshot.is_none() {
            return Err(format!("--sprites works only with --screenshot PATH. {USAGE}"));
        }
        Ok(opts)
    }
}

/// Parses an actions file: one action text per line, as in the text mode (`analyse minerals`,
/// `launch`, `move 1 0`, `end_turn`). Empty lines and lines starting with `#` are skipped. Errors name
/// the line number.
pub fn parse_actions(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let checked =
            if ShipAction::is_ship_verb(line) { ShipAction::parse(line).map(|_| ()) } else { Action::parse(line).map(|_| ()) };
        checked.map_err(|e| format!("line {}: {e}", i + 1))?;
        out.push(line.to_string());
    }
    Ok(out)
}

/// What the window shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Ship,
    /// The market view on the ship.
    Market,
    Expedition,
    /// The result of the expedition that ended just now. The next input opens the ship.
    Result,
}

/// A ship action that waits for a click on a mech.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Fit(Upgrade),
    Buy(Model),
    Hire(Pilot),
}

impl Choice {
    /// The ship action for the mech with this unit id.
    pub fn action(self, id: u32) -> ShipAction {
        match self {
            Choice::Fit(u) => ShipAction::Fit(u, id),
            Choice::Buy(m) => ShipAction::Buy(m, id),
            Choice::Hire(p) => ShipAction::Hire(p, id),
        }
    }
}

/// `fit plating`, `buy rampart` or `hire agna`: the action text without the unit id.
impl fmt::Display for Choice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Choice::Fit(u) => write!(f, "fit {u}"),
            Choice::Buy(m) => write!(f, "buy {m}"),
            Choice::Hire(p) => write!(f, "hire {p}"),
        }
    }
}

pub struct Session {
    pub campaign: Campaign,
    pub seed: u64,
    /// Every hex the squad has seen as rock in this expedition, to draw a mined rock with its own
    /// sprite (the rules treat it as scrub). Rocks under the fog are added when they come into sight.
    pub known_rocks: BTreeSet<Hex>,
    /// A card that waits for a target click.
    pub pending: Option<Card>,
    /// An upgrade, a mech model or a pilot that waits for a click on a mech.
    pub selected: Option<Choice>,
    /// The hex under the mouse, if it is on the map.
    pub hover: Option<Hex>,
    /// The result of the last input, shown on every screen.
    pub message: String,
    /// True when the scene must be drawn again.
    pub dirty: bool,
    /// The last expedition is over, and the player has not left its result screen.
    show_result: bool,
    /// The market view is open (on the ship). A launch closes it.
    market_open: bool,
    /// The player pressed `R` once. A second `R` restarts the campaign.
    confirm_restart: bool,
}

impl Session {
    /// A new campaign on the ship.
    pub fn new(seed: u64) -> Session {
        Session {
            campaign: Campaign::new(seed),
            seed,
            known_rocks: BTreeSet::new(),
            pending: None,
            selected: None,
            hover: None,
            message: "Click a line with [click]. P selects the next planet, M opens the market, L launches, R restarts the \
                      campaign."
                .to_string(),
            dirty: true,
            show_result: false,
            market_open: false,
            confirm_restart: false,
        }
    }

    pub fn screen(&self) -> Screen {
        match self.campaign.expedition() {
            Some(_) => Screen::Expedition,
            None if self.show_result => Screen::Result,
            None if self.market_open => Screen::Market,
            None => Screen::Ship,
        }
    }

    /// Opens the market view, also from the result screen. An error in an expedition.
    pub fn open_market(&mut self) -> Result<(), String> {
        if self.campaign.expedition().is_some() {
            return Err("the market view needs the ship, and the squad is on an expedition".to_string());
        }
        (self.show_result, self.market_open) = (false, false);
        self.toggle_market();
        Ok(())
    }

    /// Selects a card of the active unit that needs a target, as its number key does. An error when the unit does
    /// not have the card, or when the card has no target now or needs none.
    pub fn select_card(&mut self, card: Card) -> Result<(), String> {
        let game = self.campaign.expedition().ok_or("a card needs an expedition, and the squad is on the ship")?;
        let hand = View::from_game(game).active().map(|u| u.playable()).unwrap_or_default();
        let slot = slot_of(&hand, card).ok_or_else(|| format!("the active unit does not have the card {card}"))?;
        if !card.needs_hex() && !card.needs_target() {
            return Err(format!("the card {card} needs no target"));
        }
        self.key(Key::Slot(slot));
        if self.pending == Some(card) { Ok(()) } else { Err(self.message.clone()) }
    }

    /// Opens or closes the market view. A selection does not go to the other view.
    fn toggle_market(&mut self) {
        self.market_open = !self.market_open;
        self.selected = None;
        self.say(if self.market_open {
            "The market is open. Click a mech model or a pilot, then the mech. M or Esc closes the market."
        } else {
            "The market is closed."
        });
    }

    /// True for a hex of the map of an expedition.
    pub fn on_map(hex: Hex) -> bool {
        hex.distance(Hex::new(0, 0)) <= Game::MAP_RADIUS
    }

    /// Does the action texts in order, on the ship and in one or more expeditions. When the squad is on
    /// the ship and the first action is an expedition action, `launch` comes first. Stops at the first
    /// action that fails, with its number (from 1).
    pub fn apply_all(&mut self, actions: &[String]) -> Result<(), String> {
        let first_is_ship = actions.first().is_none_or(|a| ShipAction::is_ship_verb(a));
        if !first_is_ship && self.campaign.expedition().is_none() {
            self.run(|c| c.ship_act(ShipAction::Launch))?;
        }
        for (i, a) in actions.iter().enumerate() {
            self.run(|c| c.act_text(a)).map_err(|e| format!("action {} '{a}': {e}", i + 1))?;
        }
        Ok(())
    }

    /// Changes the campaign with `act`. Shows the result as the message and selects the screen.
    fn run(&mut self, act: impl FnOnce(&mut Campaign) -> Result<String, String>) -> Result<(), String> {
        let was_out = self.campaign.expedition().is_some();
        let result = act(&mut self.campaign);
        self.pending = None;
        self.selected = None;
        self.dirty = true;
        match self.campaign.expedition() {
            Some(game) => {
                self.market_open = false;
                if !was_out {
                    self.known_rocks.clear();
                }
                self.known_rocks.extend(View::from_game(game).rocks());
            }
            None => self.show_result = was_out,
        }
        match result {
            Ok(text) => {
                self.message = text;
                Ok(())
            }
            Err(e) => {
                // The last sentence of a rejection is for the text mode.
                self.message = e.replace(" Call the actions tool for the list.", "");
                Err(e)
            }
        }
    }

    /// Does an action from a click or a key. The message shows a rejection.
    fn act(&mut self, action: &Action) {
        let _ = self.run(|c| c.expedition_act(action));
    }

    fn ship_act(&mut self, action: ShipAction) {
        let _ = self.run(|c| c.ship_act(action));
    }

    fn say(&mut self, message: impl Into<String>) {
        self.message = message.into();
        self.dirty = true;
    }

    /// The part of each input that comes first: any input cancels a restart that waits for the second
    /// `R`, and any input closes the result screen. True when the input is used up.
    fn intercept(&mut self) -> bool {
        if self.confirm_restart {
            self.confirm_restart = false;
            self.say("The restart is cancelled. The campaign goes on.");
            return true;
        }
        if self.show_result {
            self.show_result = false;
            self.say("The squad is on the ship. Press L to launch the next expedition.");
            return true;
        }
        false
    }

    /// A left click on the screen point `(x, y)`: a line of text, else a hex of the map.
    pub fn click_at(&mut self, x: f32, y: f32) {
        if self.intercept() {
            return;
        }
        let (area, rows) = screen_rows(self);
        if let Some(row) = area.row_at(x, y) {
            match rows.into_iter().nth(row).and_then(|r| r.click) {
                Some(Click::Act(action)) => self.act(&action),
                Some(Click::Ship(action)) => self.ship_act(action),
                Some(Click::Select(choice)) => {
                    self.selected = Some(choice);
                    self.say(format!("{choice}: click the mech (Esc cancels)."));
                }
                Some(Click::Market) => self.toggle_market(),
                // The selection stays, so the player can click another mech.
                Some(Click::Locked { action, why }) => self.say(format!("'{action}' is not legal now: {why}.")),
                None => {}
            }
            return;
        }
        let hex = map_layout(Game::MAP_RADIUS).pixel_to_hex(x, y);
        if Self::on_map(hex) {
            self.click(hex);
        }
    }

    /// A left click on `hex` in an expedition.
    pub fn click(&mut self, hex: Hex) {
        let Some(game) = self.campaign.expedition() else {
            return;
        };
        let view = View::from_game(game);
        let units: Vec<(u32, Hex)> = view.units.iter().map(|u| (u.id, u.pos)).collect();
        // A far hex is the last choice: `go` toward it. The message then has the result or the reason.
        let far = || far_move(view.active().map(|u| u.pos), hex).filter(|_| self.pending.is_none() && Self::on_map(hex));
        match click_action(&legal_actions(game), &units, hex, self.pending).or_else(far) {
            Some(action) => self.act(&action),
            None => self.say(match self.pending {
                Some(card) => wrong_target(card, hex),
                None => format!("Nothing to do at {hex}."),
            }),
        }
    }

    /// A key press.
    pub fn key(&mut self, key: Key) {
        if self.confirm_restart && key == Key::Restart {
            *self = Session::new(self.seed);
            self.say(format!("The campaign starts again with seed {}.", self.seed));
            return;
        }
        if self.intercept() || key == Key::Other {
            return;
        }
        let command = match self.campaign.expedition() {
            Some(game) => {
                let view = View::from_game(game);
                key_command(key, &view.active().map(|u| u.playable()).unwrap_or_default(), &legal_actions(game))
            }
            None => match key {
                Key::Launch => return self.ship_act(ShipAction::Launch),
                Key::Market => return self.toggle_market(),
                Key::Planet => return self.ship_act(ShipAction::Select(self.campaign.next_open_planet())),
                Key::Cancel if self.market_open && self.selected.is_none() => return self.toggle_market(),
                Key::Restart => KeyCommand::Restart,
                Key::Cancel => KeyCommand::Cancel,
                _ => KeyCommand::Nothing(
                    "This key works only in an expedition. Click a line with [click], or press P (planet), M (market) or L \
                     (launch)."
                        .to_string(),
                ),
            },
        };
        match command {
            KeyCommand::Act(action) => self.act(&action),
            KeyCommand::AwaitTarget(card) => {
                self.pending = Some(card);
                self.say(target_prompt(card));
            }
            KeyCommand::Restart => {
                self.confirm_restart = true;
                self.say(format!(
                    "Restart the campaign with seed {}? All progress is lost. Press R again to restart. Any other input cancels.",
                    self.seed
                ));
            }
            KeyCommand::Cancel => {
                let waits = self.pending.is_some() || self.selected.is_some();
                (self.pending, self.selected) = (None, None);
                self.say(if waits { "Cancelled." } else { "Nothing to cancel." });
            }
            KeyCommand::Nothing(reason) => self.say(reason),
        }
    }
}

#[cfg(test)]
impl Session {
    /// A session in expedition 1, without upgrades.
    pub(crate) fn flying(seed: u64) -> Session {
        let mut s = Session::new(seed);
        s.key(Key::Launch);
        s
    }

    pub(crate) fn game(&self) -> &Game {
        self.campaign.expedition().expect("an expedition")
    }

    /// Clicks the first row with this text on its screen position.
    fn click_row(&mut self, text: &str) {
        let (area, rows) = screen_rows(self);
        let row = rows.iter().position(|r| r.text.contains(text)).unwrap_or_else(|| panic!("no row '{text}' in {rows:#?}"));
        let (x, y) = area.row_pos(row);
        self.click_at(x as f32 + 20.0, (y + area.row_h / 2) as f32);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::{Planet, ShipUpgrade};

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    fn lines(text: &str) -> Vec<String> {
        parse_actions(text).unwrap()
    }

    #[test]
    fn options() {
        let default = Options { seed: 1, screenshot: None, actions: None, market: false, card: None, sprites: false };
        assert_eq!(Options::parse(args("")).unwrap(), default);
        assert!(Options::parse(args("--sprites --screenshot /tmp/bb.png")).unwrap().sprites);
        assert!(Options::parse(args("--sprites")).unwrap_err().starts_with("--sprites works only with --screenshot PATH"));
        let o = Options::parse(args("--seed 4 --market --screenshot /tmp/bb.png --actions a.txt")).unwrap();
        assert_eq!((o.seed, o.market), (4, true));
        assert_eq!(o.screenshot, Some(PathBuf::from("/tmp/bb.png")));
        assert_eq!(o.actions, Some(PathBuf::from("a.txt")));
        assert_eq!(Options::parse(args("--card leap")).unwrap().card, Some(Card::Leap));
        assert!(Options::parse(args("--card fly")).unwrap_err().contains("--card needs a card key, not 'fly'"));
        assert!(Options::parse(args("--seed x")).unwrap_err().contains("--seed needs a number"));
        assert!(Options::parse(args("--seed")).unwrap_err().contains("--seed needs a value"));
        assert!(Options::parse(args("--fly")).unwrap_err().starts_with("unknown argument: --fly"));
    }

    #[test]
    fn actions_file() {
        let actions = lines("# opening\nanalyse minerals\nlaunch\nmove 1 -1\n\n  end_turn  \nattack 4\n");
        assert_eq!(actions, ["analyse minerals", "launch", "move 1 -1", "end_turn", "attack 4"]);
        let err = parse_actions("end_turn\nfly 1 2\n").unwrap_err();
        assert!(err.starts_with("line 2: unknown action 'fly 1 2'"), "{err}");
        let err = parse_actions("research wings\n").unwrap_err();
        assert!(err.starts_with("line 1: unknown upgrade 'wings'"), "{err}");
    }

    #[test]
    fn apply_all_and_determinism() {
        let actions = lines("analyse minerals\nresearch plating\nfit plating 1\nlaunch\nend_turn\nend_turn\n");
        let run = || {
            let mut s = Session::new(7);
            s.apply_all(&actions).unwrap();
            s
        };
        let (a, b) = (run(), run());
        assert_eq!(a.campaign.snapshot(), b.campaign.snapshot());
        assert_eq!(a.campaign.events(), b.campaign.events());
        let err = Session::new(7).apply_all(&lines("launch\nattack 99")).unwrap_err();
        assert!(err.starts_with("action 2 'attack 99': "), "{err}");
    }

    #[test]
    fn an_actions_file_that_starts_with_an_expedition_action_launches_first() {
        let mut short = Session::new(1);
        short.apply_all(&lines("extract\nextract\nextract\n")).unwrap();
        assert_eq!(short.screen(), Screen::Result);
        let mut full = Session::new(1);
        full.apply_all(&lines("launch\nextract\nextract\nextract\n")).unwrap();
        assert_eq!(short.campaign.snapshot(), full.campaign.snapshot());
        // Only at the start: later the file needs its own launch.
        let err = Session::new(1).apply_all(&lines("extract\nextract\nextract\nend_turn")).unwrap_err();
        assert!(err.starts_with("action 4 'end_turn': ") && err.contains("'launch'"), "{err}");
        // More than one expedition, with ship actions between.
        full.apply_all(&lines("analyse minerals\nlaunch\nend_turn")).unwrap();
        assert_eq!((full.screen(), full.campaign.reports().len()), (Screen::Expedition, 1));
        // An empty file stays on the ship.
        let mut empty = Session::new(1);
        empty.apply_all(&[]).unwrap();
        assert_eq!(empty.screen(), Screen::Ship);
    }

    #[test]
    fn a_session_starts_on_the_ship_and_launch_starts_expedition_1() {
        let mut s = Session::new(4);
        assert_eq!(s.screen(), Screen::Ship);
        // Keys of the expedition do nothing on the ship.
        let before = s.campaign.snapshot();
        for key in [Key::EndTurn, Key::Extract, Key::Slot(1), Key::Mutate(1), Key::Other] {
            s.key(key);
        }
        assert_eq!(s.campaign.snapshot(), before);
        s.key(Key::Launch);
        assert_eq!(s.screen(), Screen::Expedition);
        assert_eq!(s.game().snapshot(), Game::new(4).snapshot());
        assert_eq!(s.known_rocks, View::from_game(s.game()).rocks());
        // L does nothing in an expedition. A click on the line launches too.
        s.key(Key::Launch);
        assert!(s.message.starts_with("L (launch) works only on the ship"), "{}", s.message);
        let mut s = Session::new(4);
        s.click_row("[key L] launch");
        assert_eq!(s.screen(), Screen::Expedition);
    }

    #[test]
    fn keys_and_clicks_fit_plating_on_ada() {
        let mut s = Session::new(1);
        s.click_row("[click] analyse minerals");
        assert!(s.message.starts_with("The ship analyses minerals."), "{}", s.message);
        s.click_row("[click] research plating");
        s.click_row("[click] fit plating");
        assert_eq!(s.selected, Some(Choice::Fit(Upgrade::Plating)));
        // Esc cancels the selection and pays nothing.
        s.key(Key::Cancel);
        assert_eq!((s.selected, s.message.as_str()), (None, "Cancelled."));
        s.click_row("[click] fit plating");
        s.click_row("fit plating 1");
        assert!(s.message.starts_with("The mech of Ada [1] gets plating"), "{}", s.message);
        assert_eq!((s.selected, s.campaign.stock().minerals), (None, 0));
        s.key(Key::Launch);
        let hp = |g: &Game| View::from_game(g).unit(1).unwrap().max_hp;
        assert_eq!(hp(s.game()), hp(&Game::new(1)) + 3);
    }

    #[test]
    fn a_click_on_the_roster_fits_the_selected_upgrade() {
        let mut s = Session::new(1);
        s.apply_all(&lines("analyse minerals\nresearch plating")).unwrap();
        s.click_row("[2] Brask");
        assert!(s.campaign.roster()[1].upgrades.is_empty(), "nothing is selected");
        s.click_row("[click] fit plating");
        s.click_row("[2] Brask");
        assert_eq!(s.campaign.roster()[1].upgrades, [Upgrade::Plating]);
    }

    #[test]
    fn a_ship_action_that_is_not_legal_shows_the_reason() {
        let mut s = Session::new(1);
        let before = s.campaign.snapshot();
        s.click_row("research lens");
        assert_eq!(s.message, "'research lens' is not legal now: it needs 'analyse bio' first.");
        s.click_row("analyse apex");
        assert!(s.message.contains("it costs 1 apex part, and the stock is"), "{}", s.message);
        s.click_row("  -     fit plating");
        assert!(s.message.contains("it needs 'research plating' first"), "{}", s.message);
        assert_eq!((s.campaign.snapshot(), s.selected), (before, None));
        // An illegal action of an expedition.
        let mut s = Session::flying(1);
        let before = s.campaign.snapshot();
        s.key(Key::Salvage);
        assert!(s.message.starts_with("Salvage works only on a wreck"), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
    }

    /// All rows of the current screen fit, and no row is cut.
    fn assert_fits(s: &Session) {
        let (area, rows) = screen_rows(s);
        assert!(rows.len() <= area.max_rows() && rows.iter().all(|r| r.text.chars().count() <= area.cols()));
        assert!(!rows.iter().any(|r| r.text.contains("more rows do not fit")), "{rows:#?}");
    }

    /// Every legal ship action, with each unit id, has a click on the ship screen or in the market view, and
    /// the click does exactly this action. The states are the start, each step of a script, and the
    /// return from an expedition. In each state, both views fit, also with each possible selection.
    fn assert_every_ship_action_has_a_click(script: &str) -> BTreeSet<String> {
        let script = lines(script);
        // The ship after `n` actions of the script.
        let ship = |n: usize| {
            let mut s = Session::new(1);
            s.apply_all(&script[..n]).unwrap();
            if s.screen() == Screen::Result {
                s.key(Key::Other);
            }
            s
        };
        let mut clicked = BTreeSet::new();
        for n in 0..=script.len() {
            let mut s = ship(n);
            if s.screen() == Screen::Expedition {
                continue;
            }
            assert_fits(&s);
            s.key(Key::Market);
            assert_fits(&s);
            // A market line stands for one action for each unit.
            let actions = s.campaign.ship_actions().into_iter().filter(|i| i.locked.is_none()).flat_map(|i| {
                match i.action.strip_suffix("<unit id>") {
                    Some(start) => (1..=3).map(|id| format!("{start}{id}")).collect(),
                    None => vec![i.action],
                }
            });
            let legal = |a: &String| s.campaign.ship_action_problem(ShipAction::parse(a).unwrap()).is_none();
            for action in actions.filter(legal) {
                let mut by_click = ship(n);
                if action.starts_with("buy ") || action.starts_with("hire ") {
                    by_click.key(Key::Market);
                }
                if let Some((choice, _)) = action.rsplit_once(' ').filter(|(c, _)| c.contains(' ')) {
                    by_click.click_row(&format!("[click] {choice} "));
                    assert_fits(&by_click);
                    by_click.click_row(&format!("  {action} "));
                } else {
                    by_click.click_row(&format!("] {action} "));
                }
                let mut by_text = ship(n);
                by_text.campaign.act_text(&action).unwrap();
                assert_eq!(by_click.campaign.snapshot(), by_text.campaign.snapshot(), "{action}");
                clicked.insert(action);
            }
        }
        clicked
    }

    #[test]
    fn every_legal_ship_action_has_a_click() {
        let clicked = assert_every_ship_action_has_a_click(
            "analyse minerals\nanalyse bio\nresearch plating\nresearch lens\nfit plating 1\nlaunch\nextract\nextract\nextract",
        );
        for action in ["analyse bio", "research lens", "fit plating 3", "select fumefen", "launch"] {
            assert!(clicked.contains(action), "{action}: {clicked:?}");
        }
    }

    #[test]
    fn the_ship_screen_researches_and_fits_the_escape_device_and_v_uses_it() {
        let mut s = Session::new(1);
        let row = |s: &Session, part: &str| screen_rows(s).1.into_iter().find(|r| r.text.contains(part)).map(|r| r.text);
        // Before the analysis the research shows with its reason.
        assert!(row(&s, "  -     research escape ").is_some_and(|r| r.contains("1 mineral")));
        assert!(row(&s, "Not legal: it needs 'analyse minerals' first").is_some());
        s.click_row("[click] analyse minerals");
        s.click_row("[click] research escape");
        assert_fits(&s);
        for id in [1, 3] {
            s.click_row("[click] fit escape");
            assert_fits(&s);
            s.click_row(&format!("  fit escape {id} "));
        }
        assert_eq!([0, 1, 2].map(|i| s.campaign.roster()[i].upgrades.len()), [1, 0, 1]);
        s.key(Key::Launch);
        for name in ["Ada", "Cog"] {
            assert_fits(&s);
            assert!(row(&s, "key V ").is_some_and(|r| r.contains("escape (1 AP)")), "{name}");
            s.key(Key::Escape);
            assert!(s.message.starts_with(&format!("{name} escapes from ")), "{}", s.message);
        }
        // Brask has no device: no key in the panel, and the key gives the reason.
        assert!(row(&s, "key V ").is_none() && row(&s, "Escaped: 2").is_some());
        s.key(Key::Escape);
        assert!(s.message.starts_with("Escape works only when the mech has the escape device"), "{}", s.message);
        while s.screen() == Screen::Expedition {
            s.key(Key::Extract);
        }
        // The result screen and the ship screen show the end text and one line for each unit.
        for screen in [Screen::Result, Screen::Ship] {
            assert_eq!(s.screen(), screen);
            assert_fits(&s);
            assert!(row(&s, "an escape does not count for VICTORY").is_some());
            for part in ["  Ada [1]: escaped in round 1 | damage taken 0 | ", "  Brask [2]: extracted in round ", "  Cog [3]: escaped in round 1 | "] {
                assert!(row(&s, part).is_some(), "{part}");
            }
            s.key(Key::Other);
        }
        // Then all ship actions still fit and have a click.
        let clicked = assert_every_ship_action_has_a_click(
            "analyse minerals\nresearch escape\nfit escape 1\nlaunch\nescape\nextract\nextract",
        );
        for action in ["research escape", "fit escape 1", "fit escape 3"] {
            assert!(clicked.contains(action), "{action}: {clicked:?}");
        }
    }

    #[test]
    fn the_ship_screen_researches_springs_and_the_seismograph() {
        let mut s = Session::new(1);
        let row = |s: &Session, part: &str| screen_rows(s).1.into_iter().find(|r| r.text.contains(part)).map(|r| r.text);
        assert_fits(&s);
        assert!(row(&s, "  -     research springs ").is_some_and(|r| r.contains("1 bio material")));
        assert!(row(&s, "  -     research seismograph ").is_some_and(|r| r.contains("2 minerals")));
        assert!(row(&s, "SHIP UPGRADES: none").is_some());
        s.click_row("[click] analyse minerals");
        s.click_row("[click] research seismograph");
        assert_eq!(s.campaign.ship_upgrades(), [ShipUpgrade::Seismograph]);
        assert!(row(&s, "SHIP UPGRADES: seismograph").is_some());
        // A ship upgrade has no line in the FIT list.
        assert!(row(&s, "fit seismograph").is_none());
        s.click_row("[click] analyse bio");
        s.click_row("[click] research springs");
        assert_fits(&s);
        s.click_row("[click] fit springs");
        assert_fits(&s);
        s.click_row("  fit springs 2 ");
        assert_eq!(s.campaign.roster()[1].upgrades, [Upgrade::Springs]);
        assert_fits(&s);
        // The panel has the hex of the apex in the line with the goal.
        s.key(Key::Launch);
        assert_fits(&s);
        let pos = s.game().apex_sign().unwrap().pos.unwrap();
        let text = screen_rows(&s).1.iter().map(|r| r.text.trim().to_string()).collect::<Vec<_>>().join(" ");
        assert!(text.contains(&format!(", seismograph: at {pos})")), "{text}");
        let clicked = assert_every_ship_action_has_a_click(
            "analyse minerals\nresearch seismograph\nanalyse bio\nresearch springs\nfit springs 1\nlaunch\nextract\nextract\nextract",
        );
        for action in ["research seismograph", "research springs", "fit springs 1", "fit springs 3"] {
            assert!(clicked.contains(action), "{action}: {clicked:?}");
        }
    }

    /// The key of the card waits for a hex, `Esc` cancels, and a click on a highlighted hex leaps.
    #[test]
    fn the_card_key_and_a_click_leap() {
        let start = |seed: u64| {
            let mut s = Session::new(seed);
            s.apply_all(&lines("analyse bio\nresearch springs\nfit springs 1\nfit springs 2\nfit springs 3\nlaunch")).unwrap();
            s
        };
        let target = |s: &Session| {
            legal_actions(s.game()).into_iter().find_map(|a| if let Action::Leap { to } = a { Some(to) } else { None })
        };
        let mut s = (1..=20).map(start).find(|s| target(s).is_some()).expect("a leap in the first hand");
        let to = target(&s).unwrap();
        let before = View::from_game(s.game()).active().unwrap().clone();
        let slot = slot_of(before.hand(), Card::Leap).unwrap();
        s.key(Key::Slot(slot));
        assert_eq!((s.pending, s.message.as_str()), (Some(Card::Leap), "Leap: click a highlighted hex (Esc cancels)."));
        assert_fits(&s);
        s.key(Key::Cancel);
        assert_eq!(s.pending, None);
        // The option `--card leap` selects the same card.
        s.select_card(Card::Leap).unwrap();
        s.click(before.pos);
        assert!(s.message.starts_with("Leap cannot target ") && s.message.contains("highlighted hex"), "{}", s.message);
        assert_eq!(s.pending, Some(Card::Leap));
        s.click(to);
        assert!(s.message.contains(&format!(" leaps to {to}")), "{}", s.message);
        let view = View::from_game(s.game());
        assert_eq!((s.pending, view.unit(before.id).unwrap().pos), (None, to));
        assert!(Session::new(1).select_card(Card::Leap).is_err());
        assert!(Session::flying(1).select_card(Card::Leap).unwrap_err().contains("does not have the card leap"));
    }

    /// Random campaigns with escapes and extractions: the result screen, the ship screen (with each selection)
    /// and the market always fit.
    #[test]
    fn the_ship_and_the_result_screen_fit_in_random_campaigns() {
        let mut escapes = 0;
        for seed in 1..=20 {
            let mut s = Session::new(seed);
            let mut rng = brassblight_core::Rng::new(seed);
            for _ in 0..60 {
                match s.campaign.expedition() {
                    Some(game) => {
                        let legal = legal_actions(game);
                        let turns = rng.next_u64() % 4;
                        let leave = [Action::Escape, Action::Extract].into_iter().find(|a| legal.contains(a));
                        let action = leave.filter(|_| turns == 0).unwrap_or(Action::EndTurn);
                        escapes += usize::from(action == Action::Escape);
                        s.act(&action);
                    }
                    None => {
                        if s.screen() == Screen::Result {
                            assert_fits(&s);
                            s.key(Key::Other);
                        }
                        assert_fits(&s);
                        // A click selects an upgrade only when at least one mech can get it.
                        for u in Upgrade::ALL {
                            if (1..=3).any(|id| s.campaign.ship_action_problem(ShipAction::Fit(u, id)).is_none()) {
                                s.selected = Some(Choice::Fit(u));
                                assert_fits(&s);
                            }
                        }
                        s.selected = None;
                        s.key(Key::Market);
                        assert_fits(&s);
                        s.key(Key::Market);
                        let infos = s.campaign.ship_actions();
                        let legal: Vec<ShipAction> =
                            infos.iter().filter(|i| i.locked.is_none()).filter_map(|i| ShipAction::parse(&i.action).ok()).collect();
                        s.ship_act(legal[(rng.next_u64() % legal.len() as u64) as usize]);
                    }
                }
            }
        }
        assert!(escapes > 0, "no unit escapes");
    }

    /// The row of `select <planet>` on the ship screen.
    fn planet_row(s: &Session, planet: Planet) -> crate::panel::Line {
        let text = format!(" select {planet} ");
        let mut rows = screen_rows(s).1.into_iter().filter(|r| r.text.contains(&text));
        let row = rows.next().unwrap_or_else(|| panic!("no row of {planet}"));
        assert!(rows.next().is_none(), "one row for each planet");
        row
    }

    #[test]
    fn a_click_and_p_select_a_planet() {
        let mut s = Session::new(1);
        assert_fits(&s);
        for p in Planet::ALL {
            let row = planet_row(&s, p);
            assert!(row.text.contains(p.name()) && row.text.contains(&p.apex().describe()), "{}", row.text);
            assert!(row.text.contains(p.apex().name) && row.text.contains(p.level().name()), "{}", row.text);
        }
        assert!(planet_row(&s, Planet::Rustmoor).text.contains("SELECTED"));
        assert!(planet_row(&s, Planet::Ironreach).text.contains("LOCKED"));
        s.click_row("[click] select fumefen ");
        assert_eq!((s.campaign.planet(), s.screen()), (Planet::Fumefen, Screen::Ship));
        assert!(planet_row(&s, Planet::Fumefen).text.contains("SELECTED"));
        // P skips the locked planet.
        s.key(Key::Planet);
        assert_eq!(s.campaign.planet(), Planet::Rustmoor);
        s.key(Key::Planet);
        assert_eq!(s.campaign.planet(), Planet::Fumefen);
        // A click on a locked planet shows the reason and changes nothing.
        let before = s.campaign.snapshot();
        s.click_row(" select ironreach ");
        assert!(s.message.contains("Iron Reach is locked: it opens after 1 VICTORY on Rustmoor or Fume Fen"), "{}", s.message);
        s.click_row(" select fumefen ");
        assert!(s.message.contains("Fume Fen is selected already"), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
        s.key(Key::Launch);
        assert_eq!(s.game().planet(), Planet::Fumefen);
        // P does nothing in an expedition.
        s.key(Key::Planet);
        assert!(s.message.starts_with("P (planet) works only on the ship"), "{}", s.message);
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        assert!(screen_rows(&s).1.iter().any(|r| r.text.contains("Planet: Fume Fen.   Pay: ")));
        s.key(Key::Other);
        assert_fits(&s);
    }

    #[test]
    fn every_legal_market_action_has_a_click() {
        let mut clicked = assert_every_ship_action_has_a_click("hire sabeth 1\nlaunch\nextract\nextract\nextract");
        clicked.extend(assert_every_ship_action_has_a_click("buy tinker 1"));
        for action in ["buy strider 2", "buy strider 3", "buy bulwark 1", "hire agna 1", "hire corvin 2", "hire sabeth 3"] {
            assert!(clicked.contains(action), "{action}: {clicked:?}");
        }
        assert!(!clicked.contains("buy strider 1"), "Ada has a strider already");
    }

    #[test]
    fn m_and_a_click_open_and_close_the_market() {
        let mut s = Session::new(1);
        let before = s.campaign.snapshot();
        for _ in 0..2 {
            s.key(Key::Market);
            assert_eq!(s.screen(), Screen::Market);
            s.click_row("[key M] ship");
            assert_eq!(s.screen(), Screen::Ship);
            s.click_row("[key M] market");
            assert_eq!(s.screen(), Screen::Market);
            s.key(Key::Market);
            assert_eq!(s.screen(), Screen::Ship);
        }
        // Esc first cancels a selection, then closes the market.
        s.key(Key::Market);
        s.click_row("[click] buy strider");
        assert_eq!(s.selected, Some(Choice::Buy(Model::Strider)));
        s.key(Key::Cancel);
        assert_eq!((s.selected, s.screen(), s.message.as_str()), (None, Screen::Market, "Cancelled."));
        s.key(Key::Cancel);
        assert_eq!((s.screen(), s.message.as_str()), (Screen::Ship, "The market is closed."));
        s.key(Key::Cancel);
        assert_eq!((s.screen(), s.message.as_str()), (Screen::Ship, "Nothing to cancel."));
        // A selection does not stay after the view closes.
        s.key(Key::Market);
        s.click_row("[click] hire agna");
        s.key(Key::Market);
        assert_eq!((s.selected, s.campaign.snapshot()), (None, before));
        // L launches from the market. The ship screen opens after the expedition. M does nothing outside.
        s.key(Key::Market);
        s.key(Key::Launch);
        assert_eq!(s.screen(), Screen::Expedition);
        s.key(Key::Market);
        assert!(s.message.starts_with("M (market) works only on the ship"), "{}", s.message);
        assert!(s.open_market().is_err());
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        assert_eq!(s.screen(), Screen::Result);
        s.key(Key::Market);
        assert_eq!(s.screen(), Screen::Ship, "the first input only closes the result screen");
        // `--market` opens it from the result screen too.
        let mut s = Session::new(1);
        s.apply_all(&lines("extract\nextract\nextract")).unwrap();
        s.open_market().unwrap();
        assert_eq!(s.screen(), Screen::Market);
    }

    #[test]
    fn keys_and_clicks_buy_a_mech_and_hire_a_pilot() {
        // The line below the selected model.
        let mut s = Session::new(1);
        s.key(Key::Market);
        s.click_row("[click] buy tinker");
        assert_eq!(s.message, "buy tinker: click the mech (Esc cancels).");
        s.click_row("  buy tinker 2 ");
        assert!(s.message.starts_with("Brask [2] gets the mech tinker "), "{}", s.message);
        assert_eq!((s.campaign.roster()[1].model, s.selected, s.screen()), (Model::Tinker, None, Screen::Market));
        assert_eq!(s.campaign.stock().minerals, 1);
        // The line of the roster.
        let mut s = Session::new(1);
        s.click_row("[key M] market");
        s.click_row("[click] hire sabeth");
        s.click_row("[3] Cog");
        assert!(s.message.starts_with("Sabeth [3] joins the squad"), "{}", s.message);
        assert!(s.campaign.is_hired(Pilot::Sabeth));
        let row = |s: &Session, start: &str| {
            screen_rows(s).1.into_iter().find(|r| r.text.starts_with(start)).unwrap_or_else(|| panic!("no '{start}'")).text
        };
        assert!(row(&s, "[3] Sabeth").contains(" tinker   trait: mechanic "), "{}", row(&s, "[3] Sabeth"));
        // The ship screen shows the mech and the trait too.
        s.key(Key::Cancel);
        assert!(row(&s, "[3] Sabeth").contains(" tinker   trait: mechanic "));
        s.key(Key::Launch);
        assert_eq!(View::from_game(s.game()).unit(3).unwrap().mech_text(), "tinker, mechanic");
    }

    #[test]
    fn a_buy_or_hire_that_is_not_legal_shows_the_reason() {
        let mut s = Session::new(1);
        s.key(Key::Market);
        let before = s.campaign.snapshot();
        s.click_row("  -     buy ripper");
        assert_eq!(
            s.message,
            "'buy ripper' is not legal now: it costs 8 minerals, 1 bio material, and the stock is minerals 4, bio material \
             2, apex parts 0."
        );
        // The same model, on the line below the model and on the roster line. The selection stays.
        s.click_row("[click] buy strider");
        for row in ["  buy strider 1 ", "[1] Ada "] {
            s.message.clear();
            s.click_row(row);
            assert_eq!(s.message, "'buy strider 1' is not legal now: the mech of Ada [1] is a strider already.");
        }
        assert_eq!((s.campaign.snapshot(), s.selected), (before, Some(Choice::Buy(Model::Strider))));
        s.key(Key::Cancel);
        s.click_row("[click] hire agna");
        s.click_row("[1] Ada ");
        let before = s.campaign.snapshot();
        s.click_row("  -     hire agna");
        assert!(s.message.contains("Agna is hired already (one time in a campaign)"), "{}", s.message);
        assert_eq!((s.campaign.snapshot(), s.selected), (before, None));
    }

    #[test]
    fn after_a_retreat_the_ship_opens_and_a_second_launch_works() {
        for by_click in [false, true] {
            let mut s = Session::flying(1);
            for _ in 0..3 {
                s.key(Key::Extract);
            }
            assert_eq!(s.screen(), Screen::Result);
            let (_, rows) = screen_rows(&s);
            assert!(rows.iter().any(|r| r.text.starts_with("Expedition 1: RETREAT in round 1: 3 squad units")), "{rows:#?}");
            if by_click {
                s.click_at(800.0, 450.0);
            } else {
                s.key(Key::Other);
            }
            assert_eq!(s.screen(), Screen::Ship);
            assert!(screen_rows(&s).1.iter().any(|r| r.text.starts_with("Expedition 1: RETREAT")));
            s.key(Key::Launch);
            assert_eq!(s.screen(), Screen::Expedition);
            assert_eq!(s.game().seed(), s.campaign.expedition_seed(2));
            // The rocks of the first map are forgotten.
            assert_eq!(s.known_rocks, View::from_game(s.game()).rocks());
            assert!(screen_rows(&s).1[0].text.contains("expedition 2"));
        }
    }

    #[test]
    fn restart_needs_a_second_r() {
        let mut s = Session::new(1);
        s.apply_all(&lines("analyse minerals\nlaunch\nend_turn")).unwrap();
        let before = s.campaign.snapshot();
        s.key(Key::Restart);
        assert!(s.message.starts_with("Restart the campaign with seed 1?"), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
        // Any other input only cancels: end_turn and a click do not act. Then one R asks again.
        s.key(Key::EndTurn);
        assert!(s.message.starts_with("The restart is cancelled."), "{}", s.message);
        s.key(Key::Restart);
        s.click_at(100.0, 450.0);
        s.key(Key::Restart);
        assert_eq!(s.campaign.snapshot(), before);
        s.key(Key::Restart);
        assert_eq!(s.campaign.snapshot(), Campaign::new(1).snapshot());
        assert_eq!((s.screen(), s.message.as_str()), (Screen::Ship, "The campaign starts again with seed 1."));
    }

    #[test]
    fn each_offered_bonus_has_a_key_and_a_click() {
        // Everybody waits until round 8: the blight gives each unit mutation 3 and an offer.
        let with_offer = || {
            let mut s = Session::flying(1);
            while s.game().round() < 8 {
                s.key(Key::EndTurn);
            }
            s
        };
        let start = with_offer();
        let id = View::from_game(start.game()).active().unwrap().id;
        let offer: Vec<_> = start.game().legal_actions().into_iter().filter(|a| a.action.starts_with("mutate ")).collect();
        assert_eq!(offer.len(), 3);
        for (i, info) in offer.iter().enumerate() {
            let key = info.action.trim_start_matches("mutate ");
            // The panel shows the key and the full effect.
            let name = ["Q", "W", "T"][i];
            let line = format!("key {name}  {}: {}", info.action, info.description);
            assert!(crate::panel::panel_lines(&start).iter().any(|l| l.text == line), "{line}");
            let (mut by_key, mut by_click) = (with_offer(), with_offer());
            by_key.key(Key::Mutate(i + 1));
            by_click.click_row(&format!("key {name}  mutate "));
            assert_eq!(by_key.campaign.snapshot(), by_click.campaign.snapshot());
            assert!(by_key.message.contains(" mutates: "), "{}", by_key.message);
            let state = by_key.game().snapshot();
            for unit in state["units"].as_array().unwrap().iter().filter(|u| u["faction"] == "squad") {
                let expected = if unit["id"] == id { serde_json::json!([key]) } else { serde_json::json!([]) };
                assert_eq!(unit["mutations"], expected);
            }
        }
    }

    #[test]
    fn mutation_keys_without_an_offer_do_nothing() {
        let mut s = Session::flying(1);
        let before = s.campaign.snapshot();
        for n in 1..=3 {
            s.message.clear();
            s.key(Key::Mutate(n));
            assert!(s.message.starts_with("The active unit has no open mutation offer."), "{}", s.message);
        }
        assert_eq!(s.campaign.snapshot(), before);
    }

    #[test]
    fn click_moves_the_active_unit() {
        let mut s = Session::flying(1);
        let to = legal_actions(s.game())
            .into_iter()
            .find_map(|a| match a {
                Action::Move { to } => Some(to),
                _ => None,
            })
            .expect("a move");
        s.dirty = false;
        // A click on the screen point of the hex.
        let (x, y) = map_layout(Game::MAP_RADIUS).hex_center(to);
        s.click_at(x as f32, y as f32);
        assert!(s.dirty);
        assert!(s.message.starts_with("Ada moves to "), "{}", s.message);
        assert_eq!(View::from_game(s.game()).unit(1).unwrap().pos, to);
        // A click on a hex with nothing to do changes nothing.
        let before = s.game().events().len();
        s.click(Hex::new(40, 40));
        assert_eq!(s.message, "Nothing to do at (40, 40).");
        assert_eq!(s.game().events().len(), before);
    }

    #[test]
    fn a_click_on_a_far_hex_does_go() {
        // The nearest visible hex 2 steps away that `go` accepts, on the first seed that has one.
        let near = Hex::new(0, 0).neighbors();
        let two_steps = near.iter().flat_map(|h| h.neighbors()).filter(|h| h.distance(Hex::new(0, 0)) == 2);
        let to = two_steps
            .into_iter()
            .find(|h| Session::flying(1).campaign.expedition_act(&Action::Go { to: *h }).is_ok())
            .expect("a hex for go");
        let (mut clicked, mut text) = (Session::flying(1), Session::flying(1));
        let (x, y) = map_layout(Game::MAP_RADIUS).hex_center(to);
        clicked.click_at(x as f32, y as f32);
        text.apply_all(&[format!("go {} {}", to.q, to.r)]).unwrap();
        assert!(clicked.message.starts_with(&format!("Ada goes toward {to}")), "{}", clicked.message);
        assert_eq!((&clicked.message, clicked.campaign.snapshot()), (&text.message, text.campaign.snapshot()));
        // An adjacent hex still gives a move, also when a far hex gives go.
        let mut s = Session::flying(1);
        let step = near.into_iter().find(|h| legal_actions(s.game()).contains(&Action::Move { to: *h })).unwrap();
        s.click(step);
        assert!(s.message.starts_with(&format!("Ada moves to {step}")), "{}", s.message);
        // A hex that go does not accept: the last line has the reason, and nothing changes.
        let mut s = Session::flying(1);
        let view = View::from_game(s.game());
        let sites: Vec<Hex> = [view.wreck_marks(), view.cache_marks(), view.pod_marks()].concat();
        let unseen = view.tiles.iter().find(|t| t.visibility == "unseen" && !sites.contains(&t.hex())).unwrap().hex();
        let before = s.campaign.snapshot();
        s.click(unseen);
        assert!(s.message.contains(&format!("{unseen} has not been seen yet")), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
        // With a card that waits for a target, a far click does not walk.
        s.pending = Some(Card::Jab);
        s.click(to);
        assert!(s.message.starts_with(&format!("Jab cannot target {to}")), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
    }

    #[test]
    fn a_click_on_an_unseen_pod_goes_to_it_and_b_absorbs_it() {
        let unseen_pod = |s: &Session| {
            let view = View::from_game(s.game());
            view.pod_marks().into_iter().find(|h| view.tiles.iter().any(|t| t.hex() == *h && t.visibility == "unseen"))
        };
        let mut s = (1..=20).map(Session::flying).find(|s| unseen_pod(s).is_some()).expect("a pod on an unseen hex");
        let at = unseen_pod(&s).unwrap();
        s.key(Key::Absorb);
        assert!(s.message.starts_with("Absorb works only on a full blight pod (*)"), "{}", s.message);
        s.click(at);
        assert!(s.message.contains(&format!(" goes toward {at}")), "{}", s.message);
        for _ in 0..40 {
            if legal_actions(s.game()).contains(&Action::Absorb) {
                break;
            }
            let events = s.game().events().len();
            s.click(at);
            if s.game().events().len() == events {
                s.key(Key::EndTurn);
            }
        }
        s.key(Key::Absorb);
        assert!(s.message.contains(&format!(" absorbs the blight pod at {at}: +3 mutation")), "{}", s.message);
        assert!(s.game().pods().iter().any(|p| p.absorbed && p.pos == at));
    }

    #[test]
    fn a_click_on_an_unseen_cache_goes_to_it_and_c_searches_it() {
        let mut s = Session::flying(1);
        let at = s.game().caches()[0].pos;
        s.key(Key::Search);
        assert!(s.message.starts_with("Search works only on a supply cache (C)"), "{}", s.message);
        for _ in 0..40 {
            if legal_actions(s.game()).contains(&Action::Search) {
                break;
            }
            let events = s.game().events().len();
            s.click(at);
            if s.game().events().len() == events {
                s.key(Key::EndTurn);
            }
        }
        s.key(Key::Search);
        assert!(s.message.contains(" searches the supply cache at "), "{}", s.message);
        assert!(s.game().caches().iter().any(|c| c.searched));
    }

    /// The number key after the hand plays the one-use item: one use goes, the hand stays, and without a use
    /// the key has no function.
    #[test]
    fn a_number_key_plays_an_item() {
        let mut s = with_item("surge");
        let active = |s: &Session| View::from_game(s.game()).active().unwrap().clone();
        let before = active(&s);
        let uses = before.items[0].uses;
        let slot = before.hand().len() + 1;
        // The panel names the same key.
        let (_, rows) = screen_rows(&s);
        assert!(rows.iter().any(|r| r.text.starts_with(&format!("key {slot} ")) && r.text.contains("play surge")), "{rows:#?}");
        for left in (0..uses).rev() {
            s.key(Key::Slot(slot));
            let unit = active(&s);
            assert_eq!((unit.id, unit.hand()), (before.id, before.hand()), "{}", s.message);
            assert_eq!(unit.items.first().map_or(0, |i| i.uses), left, "{}", s.message);
        }
        s.key(Key::Slot(slot));
        assert_eq!(s.message, format!("No card in hand slot {slot}."));
    }

    /// The item key waits for a hex, `Esc` cancels, and a click on a highlighted hex places the trap.
    #[test]
    fn the_item_key_and_a_click_place_a_trap() {
        let mut s = with_item("trap");
        let before = View::from_game(s.game()).active().unwrap().clone();
        let (slot, uses) = (before.hand().len() + 1, before.items[0].uses);
        let at = legal_actions(s.game())
            .into_iter()
            .find_map(|a| if let Action::PlaceTrap { at } = a { Some(at) } else { None })
            .expect("a target hex");
        s.key(Key::Slot(slot));
        assert_eq!((s.pending, s.message.as_str()), (Some(Card::Trap), "Trap: click a highlighted hex (Esc cancels)."));
        s.key(Key::Cancel);
        assert_eq!((s.pending, s.message.as_str()), (None, "Cancelled."));
        s.key(Key::Slot(slot));
        // The hex of the unit is not a target; the trap still waits.
        s.click(before.pos);
        assert!(s.message.starts_with("Trap cannot target ") && s.message.contains("highlighted hex"), "{}", s.message);
        assert_eq!((s.pending, s.game().traps().len()), (Some(Card::Trap), 0));
        s.click(at);
        assert!(s.message.contains(&format!(" places a trap at {at}")), "{}", s.message);
        assert_eq!(s.pending, None);
        let view = View::from_game(s.game());
        assert_eq!((view.trap_marks(), view.traps[0].owner), (vec![at], before.id));
        assert_eq!(view.unit(before.id).unwrap().items[0].uses, uses - 1);
    }

    /// The first game (from seed 1 on) in which a unit searches a cache with this item and has AP left.
    fn with_item(item: &str) -> Session {
        let mut s = Session::flying(1);
        let found = (1..=40).any(|seed| {
            s = Session::flying(seed);
            let caches = View::from_game(s.game()).caches;
            let Some(at) = caches.iter().find(|c| c.content == item).map(|c| c.pos) else { return false };
            for _ in 0..40 {
                if s.campaign.expedition().is_none() {
                    return false;
                }
                if legal_actions(s.game()).contains(&Action::Search) {
                    s.key(Key::Search);
                    return s.campaign.expedition().is_some()
                        && View::from_game(s.game()).active().is_some_and(|u| !u.items.is_empty());
                }
                if s.campaign.expedition_act(&Action::Go { to: at }).is_err() {
                    s.campaign.expedition_act(&Action::EndTurn).unwrap();
                }
            }
            false
        });
        assert!(found, "a unit with {item} and AP");
        s
    }

    #[test]
    fn key_e_ends_the_turn() {
        let mut s = Session::flying(1);
        s.key(Key::EndTurn);
        assert!(s.message.starts_with("Ada ends the turn"), "{}", s.message);
        assert_ne!(s.game().active_label().as_deref(), Some("Ada [1]"));
    }

    #[test]
    fn card_keys() {
        let mut s = Session::flying(1);
        let hand = View::from_game(s.game()).active().unwrap().hand().to_vec();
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
        s.pending = Some(Card::Jab);
        s.key(Key::Cancel);
        assert_eq!((s.pending, s.message.as_str()), (None, "Cancelled."));
    }

    #[test]
    fn key_s_salvages_a_wreck() {
        let mut s = Session::flying(1);
        s.key(Key::Salvage);
        assert!(s.message.starts_with("Salvage works only on a wreck (W)"), "{}", s.message);
        // Each squad unit walks to the first wreck; the first unit on it with AP left salvages.
        let at = s.game().wrecks()[0].pos;
        // The wreck draws its sprite until the salvage.
        assert!(View::from_game(s.game()).wreck_marks().contains(&at));
        assert!(brassblight_sprites::sprite(crate::view::WRECK_SPRITE).is_some());
        for _ in 0..40 {
            if legal_actions(s.game()).contains(&Action::Salvage) {
                break;
            }
            if s.campaign.expedition_act(&Action::Go { to: at }).is_err() {
                s.campaign.expedition_act(&Action::EndTurn).unwrap();
            }
        }
        let content = s.game().wrecks()[0].content;
        s.key(Key::Salvage);
        assert!(s.message.contains(&format!("salvages the wreck at {at}")), "{}", s.message);
        let view = View::from_game(s.game());
        assert!(view.wrecks[0].salvaged && !view.wreck_marks().contains(&at));
        let cards = format!("new cards in hand: {0}, {0}", content.key());
        assert!(s.message.contains(&cards), "{}", s.message);
    }

    #[test]
    fn key_x_extracts_and_rocks_are_remembered() {
        let mut s = Session::flying(1);
        let start = s.known_rocks.clone();
        // Ada starts on the landing zone: X extracts her, and Cog is next.
        s.key(Key::Extract);
        assert!(s.message.starts_with("Ada extracts at (0, 0)"), "{}", s.message);
        assert_eq!(View::from_game(s.game()).extracted, [1]);
        assert_eq!(s.game().active_label().as_deref(), Some("Cog [3]"));
        // Cog walks out two hexes (1 AP left): rocks that come into sight are added; none is
        // forgotten.
        for _ in 0..2 {
            let here = View::from_game(s.game()).active().unwrap().pos;
            let to = legal_actions(s.game()).into_iter().find_map(|a| match a {
                Action::Move { to } if to.distance(Hex::new(0, 0)) > here.distance(Hex::new(0, 0)) => Some(to),
                _ => None,
            });
            s.click(to.expect("a move away from (0, 0)"));
        }
        assert!(s.known_rocks.is_superset(&start));
        // Three hexes from (0, 0) is off the landing zone: X does nothing.
        let view = View::from_game(s.game());
        let cog = view.active().unwrap();
        assert_eq!((cog.id, cog.pos.distance(Hex::new(0, 0))), (3, 3));
        assert!(!view.is_landing(cog.pos));
        let before = s.game().events().len();
        s.key(Key::Extract);
        assert!(s.message.starts_with("Extract works only on a landing-zone hex"), "{}", s.message);
        assert_eq!(s.game().events().len(), before);
    }
}
