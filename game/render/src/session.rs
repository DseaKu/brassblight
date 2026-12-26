//! The render mode's session: one `Campaign`, the card that waits for a target, the open
//! view, menu and panel, what is under the mouse and the last message. Input goes through `click_at`,
//! `right_click_at`, `wheel` and `key`; every change of the state goes through `Campaign::ship_act` and
//! `Campaign::expedition_act`, exactly as in the text mode.

use crate::anim::{Before, Playback, Timeline};
use crate::areas::{Tile, ship_frame};
use crate::camera::Camera;
use crate::frame::Frame;
use crate::hud::{self, Button, Hit};
use crate::input::{Key, KeyCommand, key_command, offers, slot_of, target_action, target_prompt, wrong_target};
use crate::layout::Layout;
use crate::radial::{self, EntryAction};
use crate::ship::{not_now, tile_menu, ui_message};
use crate::tips::Tips;
use crate::view::{View, legal_actions, squad_sprite};
use brassblight_core::{Action, Campaign, Card, Game, Hex, ShipAction};
use std::collections::BTreeSet;
use std::path::PathBuf;

/// Command-line options.
#[derive(Clone, Debug, Default, PartialEq)]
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
    /// The size of the screenshot in pixels. Only with `screenshot`.
    pub size: Option<(i32, i32)>,
    /// Open the radial menu of this hex (after the actions).
    pub menu: Option<Hex>,
    /// Open the radial menu of this tile of the ship or of the market (after the actions).
    pub ship_menu: Option<Tile>,
    /// Open this panel (after the actions).
    pub panel: Option<Panel>,
    /// Show the full map: the smallest scale.
    pub overview: bool,
    /// Draw the playback of the last action at this time in seconds. Only with `screenshot`.
    pub anim: Option<f32>,
    /// Open the help screen (after the actions).
    pub help_screen: bool,
    /// Show the tip that the player sees after the actions. Only with `screenshot`; the window always has the tips.
    pub tips: bool,
}

pub const USAGE: &str = "Usage: brassblight-render [--seed N] [--actions FILE] [--market] [--card KEY] [--menu Q,R] \
                         [--ship-menu KEY] [--log | --details] [--overview] [--help-screen] \
                         [--screenshot PATH [--size WxH] [--anim SECONDS] [--tips] [--sprites]]";

/// Two whole numbers with `sep` between them, for example `3,-2`.
fn pair(text: &str, sep: char) -> Option<(i32, i32)> {
    let (a, b) = text.split_once(sep)?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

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
                "--overview" => opts.overview = true,
                "--help-screen" => opts.help_screen = true,
                "--tips" => opts.tips = true,
                "--anim" => {
                    let v = value()?;
                    let seconds = v.parse().ok().filter(|s: &f32| s.is_finite() && *s >= 0.0);
                    opts.anim = Some(seconds.ok_or_else(|| format!("--anim needs seconds from 0 on, not '{v}'. {USAGE}"))?);
                }
                "--size" => {
                    let v = value()?;
                    let size = pair(&v, 'x').filter(|(w, h)| (320..=8192).contains(w) && (200..=8192).contains(h));
                    let bad = || format!("--size needs WxH from 320x200 to 8192x8192, not '{v}'. {USAGE}");
                    opts.size = Some(size.ok_or_else(bad)?);
                }
                "--menu" => {
                    let v = value()?;
                    let hex = pair(&v, ',').map(|(q, r)| Hex::new(q, r));
                    opts.menu = Some(hex.ok_or_else(|| format!("--menu needs a hex Q,R, not '{v}'. {USAGE}"))?);
                }
                "--ship-menu" => {
                    let v = value()?;
                    let keys = "mech1, mech2, mech3, analysis, research, a model key or a pilot key";
                    let bad = || format!("--ship-menu needs {keys}, not '{v}'. {USAGE}");
                    opts.ship_menu = Some(Tile::from_menu_key(&v).ok_or_else(bad)?);
                }
                "--log" | "--details" => {
                    let panel = if a == "--log" { Panel::Log } else { Panel::Details };
                    if opts.panel.is_some_and(|p| p != panel) {
                        return Err(format!("only one of --log and --details can be open. {USAGE}"));
                    }
                    opts.panel = Some(panel);
                }
                "-h" | "--help" => return Err(USAGE.to_string()),
                other => return Err(format!("unknown argument: {other}. {USAGE}")),
            }
        }
        if opts.sprites && opts.screenshot.is_none() {
            return Err(format!("--sprites works only with --screenshot PATH. {USAGE}"));
        }
        for (name, given) in [("--size", opts.size.is_some()), ("--anim", opts.anim.is_some()), ("--tips", opts.tips)] {
            if given && opts.screenshot.is_none() {
                return Err(format!("{name} works only with --screenshot PATH. {USAGE}"));
            }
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

/// The panel on the right. Only one is open at a time. The ship has only the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panel {
    /// All events of the expedition, or on the ship all events of the campaign.
    Log,
    /// The full state as text.
    Details,
}

/// The menu of the button `Menu`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum System {
    Closed,
    /// The buttons `Restart` and `Close`.
    List,
    /// The question before a restart.
    Confirm,
}

/// How long the last events and the note show, in seconds.
const TOAST_SECONDS: f32 = 8.0;
/// A press of a mouse button is a drag when the mouse moves more than this, in points. Else it is a click.
const DRAG_START: f32 = 5.0;

/// The mouse buttons that move the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grab {
    /// A short press is a click.
    Left,
    /// A short press does nothing.
    Middle,
}

/// A mouse button that is down on the map. The positions are in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drag {
    button: Grab,
    start: (f32, f32),
    last: (f32, f32),
    /// The mouse moved more than `DRAG_START`, so it is no click.
    moved: bool,
}

pub struct Session {
    /// The size of the window.
    pub frame: Frame,
    /// The scale and the place of the map.
    pub camera: Camera,
    drag: Option<Drag>,
    /// The round and the active unit after the last action, to find the start of a turn.
    turn: Option<(u32, u32)>,
    /// The mouse, in pixels. `None` outside the window.
    pub pointer: Option<(f32, f32)>,
    /// What is under the mouse.
    pub hit: Hit,
    /// The hex of the open radial menu.
    pub menu: Option<Hex>,
    /// The tile of the open radial menu on the ship or in the market.
    pub tile_menu: Option<Tile>,
    /// The open panel.
    pub panel: Option<Panel>,
    /// The rows that the player scrolled in the open panel: up from the newest event in the log, down from the top in
    /// the details.
    pub scroll: usize,
    /// The unit that the player looks for on the map.
    pub focus: Option<u32>,
    /// The unit whose mutation offer the player selected with a click on its card. `None`: the first offer shows
    /// (`input::offers`). The next turn and the last choice of the unit reset it.
    pub offer_unit: Option<u32>,
    pub system: System,
    /// The help screen is open. It takes all inputs.
    pub help: bool,
    /// The tips of the first expedition.
    pub tips: Tips,
    /// True when each action starts a playback of its cues. False for the actions of a file.
    pub animate: bool,
    /// The playback of the last action. The action itself is done already. The next input only finishes the playback.
    pub playback: Option<Playback>,
    /// The last message when it is not an event, for example the reason of a rejection.
    pub note: Option<String>,
    /// The seconds in which the last events and the note still show.
    toast: f32,
    /// The part of a row and the part of a scale step that the mouse wheel moved.
    wheel_rest: f32,
    zoom_rest: f32,
    pub campaign: Campaign,
    pub seed: u64,
    /// Every hex the squad has seen as rock in this expedition, to draw a mined rock with its own
    /// sprite (the rules treat it as scrub). Rocks under the fog are added when they come into sight.
    pub known_rocks: BTreeSet<Hex>,
    /// A card that waits for a target click.
    pub pending: Option<Card>,
    /// The sprites of the squad in the last expedition, for the result view: the roster can change after it.
    pub squad_sprites: [&'static str; 3],
    /// The result of the last input, shown on every screen.
    pub message: String,
    /// True when the whole scene must be drawn again.
    pub dirty: bool,
    /// True when only the HUD, the menus and the tooltips must be drawn again.
    pub hud_dirty: bool,
    /// The last expedition is over, and the player has not left its result screen.
    show_result: bool,
    /// The market view is open (on the ship). A launch closes it.
    market_open: bool,
}

impl Session {
    /// A new campaign on the ship.
    pub fn new(seed: u64) -> Session {
        Session {
            frame: Frame::default(),
            camera: Camera::default(),
            drag: None,
            turn: None,
            pointer: None,
            hit: Hit::Nothing,
            menu: None,
            tile_menu: None,
            panel: None,
            scroll: 0,
            focus: None,
            offer_unit: None,
            system: System::Closed,
            help: false,
            tips: Tips::default(),
            animate: false,
            playback: None,
            note: None,
            toast: 0.0,
            wheel_rest: 0.0,
            zoom_rest: 0.0,
            campaign: Campaign::new(seed),
            seed,
            known_rocks: BTreeSet::new(),
            pending: None,
            squad_sprites: [1, 2, 3].map(|id| squad_sprite(None, id)),
            message: "Click a tile to open its menu. The button Menu restarts the campaign.".to_string(),
            dirty: true,
            hud_dirty: true,
            show_result: false,
            market_open: false,
        }
    }

    /// The size of the window. A new size draws the scene again.
    pub fn set_frame(&mut self, frame: Frame) {
        if self.frame != frame {
            self.frame = frame;
            self.camera.clamp(&frame, self.panel.is_some());
            (self.menu, self.tile_menu, self.drag, self.dirty) = (None, None, None, true);
        }
    }

    /// The size of the window with the scale of the HUD. The screens of the ship fill the window.
    pub fn ui_frame(&self) -> Frame {
        if self.campaign.expedition().is_some() { self.frame } else { ship_frame(&self.frame) }
    }

    /// The places of the hexes on the screen, from the camera.
    pub fn map_layout(&self) -> Layout {
        self.camera.layout(&self.frame)
    }

    /// Changes the camera. When the map moves, an open radial menu closes. Only a new scale draws the map again.
    fn change_camera(&mut self, change: impl FnOnce(&mut Camera, &Frame, bool)) {
        let before = self.map_layout();
        change(&mut self.camera, &self.frame, self.panel.is_some());
        let after = self.map_layout();
        if after != before {
            (self.menu, self.hud_dirty) = (None, true);
            self.dirty |= after.scale != before.scale;
        }
    }

    /// Puts `hex` in the middle of the free part of the window.
    pub fn center_on(&mut self, hex: Hex) {
        self.change_camera(|c, frame, panel| c.center_on(hex, frame, panel));
    }

    /// The turn of the squad unit on `hex` starts for the player: the camera goes there, and the offer of the active
    /// unit shows first again.
    fn start_turn_at(&mut self, hex: Hex) {
        self.center_on(hex);
        self.offer_unit = None;
    }

    /// Shows the full map.
    pub fn show_all(&mut self) {
        self.change_camera(|c, frame, panel| c.show_all(frame, panel));
    }

    /// Centers the camera on the unit with this id, when the squad sees it.
    fn center_on_unit(&mut self, id: u32) {
        let pos = self.campaign.expedition().and_then(|g| View::from_game(g).unit(id).map(|u| u.pos));
        if let Some(pos) = pos {
            self.center_on(pos);
        }
    }

    /// A mouse button goes down at `(x, y)`, in points. On the map the session waits for `mouse_up`: only then it is
    /// clear if this is a click or a drag. On the HUD, a menu and the ship the left button works at once.
    pub fn mouse_down(&mut self, button: Grab, x: f32, y: f32) {
        if self.drag.is_some() || self.skip() {
            return;
        }
        let at = self.frame.to_pixels(x, y);
        if self.system == System::Closed && hud::on_map(self, at.0, at.1) {
            self.drag = Some(Drag { button, start: at, last: at, moved: false });
        } else if button == Grab::Left {
            self.click_at(x, y);
        }
    }

    /// The mouse is at `(x, y)` now, in points. With a button down, the map follows the mouse.
    pub fn drag_to(&mut self, x: f32, y: f32) {
        let Some(mut drag) = self.drag else { return };
        let (x, y) = self.frame.to_pixels(x, y);
        let far = |a: f32, b: f32| (a - b).abs() > DRAG_START * self.frame.sf;
        drag.moved |= far(x, drag.start.0) || far(y, drag.start.1);
        if drag.moved && (x, y) != drag.last {
            let (dx, dy) = (x - drag.last.0, y - drag.last.1);
            drag.last = (x, y);
            // Also when the camera is at its limit: a drag closes the menu.
            (self.menu, self.hud_dirty) = (None, true);
            self.change_camera(|c, frame, panel| c.drag(dx, dy, frame, panel));
        }
        self.drag = Some(drag);
    }

    /// The mouse button goes up. A short press of the left button is a click on the place where it went down.
    pub fn mouse_up(&mut self, button: Grab) {
        let Some(drag) = self.drag.take_if(|d| d.button == button) else { return };
        self.hud_dirty = true;
        if button == Grab::Left && !drag.moved {
            self.click_at(drag.start.0 / self.frame.sf, drag.start.1 / self.frame.sf);
        }
    }

    /// True while the player moves the map.
    pub fn dragging(&self) -> bool {
        self.drag.is_some_and(|d| d.moved)
    }

    /// The mouse is at this position in points now, or outside the window.
    pub fn mouse_move(&mut self, position: Option<(f32, f32)>) {
        let pointer = position.map(|(x, y)| self.frame.to_pixels(x, y));
        if pointer == self.pointer && !self.dirty && !self.hud_dirty {
            return;
        }
        self.pointer = pointer;
        // No tooltip and no hover ring while the map moves and during a playback.
        let pointed = pointer.filter(|_| !self.dragging() && self.playback.is_none());
        let hit = pointed.map_or(Hit::Nothing, |(x, y)| hud::hit(self, x, y));
        if hit != self.hit {
            self.hit = hit;
            self.hud_dirty = true;
        }
    }

    /// The hex under the mouse, if the HUD does not hide it.
    pub fn hover(&self) -> Option<Hex> {
        match self.hit {
            Hit::Map(hex) => Some(hex),
            _ => None,
        }
    }

    /// The time goes on by `seconds`: the playback, and then the last events disappear after some time.
    pub fn tick(&mut self, seconds: f32) {
        if let Some(playback) = &mut self.playback {
            let old = playback.hud_state();
            playback.time += seconds;
            self.hud_dirty |= playback.hud_state() != old;
            if playback.time >= playback.timeline.total() {
                self.skip();
            }
            return;
        }
        if self.toast > 0.0 {
            self.toast -= seconds;
            self.hud_dirty |= self.toast <= 0.0;
        }
    }

    /// Finishes the playback of the last action: the window shows the state after it. True when there was one.
    fn skip(&mut self) -> bool {
        let Some(playback) = self.playback.take() else { return false };
        self.dirty = true;
        if let Some(hex) = playback.center {
            self.start_turn_at(hex);
        }
        self.update_tips();
        true
    }

    /// Puts the playback of the last action at the time `seconds`, for a screenshot. An error without a playback.
    pub fn show_playback(&mut self, seconds: f32) -> Result<(), String> {
        let playback = self.playback.as_mut().ok_or("the last action has no visible effect, or another option ended it")?;
        playback.time = seconds;
        if seconds >= playback.timeline.total() {
            self.skip();
        }
        (self.dirty, self.hud_dirty) = (true, true);
        Ok(())
    }

    /// Adds the tips for the current state. Only the first expedition of the campaign has tips.
    pub fn update_tips(&mut self) {
        let first = self.campaign.expedition().filter(|_| self.tips.on && self.campaign.reports().is_empty());
        self.tips.update(first.map(View::from_game).as_ref());
        self.hud_dirty = true;
    }

    /// Opens the help screen. An open radial menu and the menu of the button `Menu` close.
    pub fn open_help(&mut self) {
        (self.help, self.menu, self.tile_menu, self.system) = (true, None, None, System::Closed);
        self.hud_dirty = true;
    }

    fn close_help(&mut self) {
        (self.help, self.hud_dirty) = (false, true);
    }

    /// True while the last events and the note show.
    pub fn toast_shown(&self) -> bool {
        self.toast > 0.0
    }

    /// The mouse wheel turns; more than 0 is up. Over the open panel it scrolls by `rows` rows. Over the map it changes
    /// the scale by `steps` steps. Over the other parts of the HUD it does nothing.
    pub fn wheel(&mut self, rows: f32, steps: f32) {
        let Some((x, y)) = self.pointer.filter(|_| self.system == System::Closed && !self.help) else { return };
        if !hud::on_map(self, x, y) {
            return self.scroll_panel(rows, x, y);
        }
        self.zoom_rest += steps;
        let whole = self.zoom_rest.trunc();
        self.zoom_rest -= whole;
        if whole != 0.0 {
            self.change_camera(|c, frame, panel| c.zoom(whole.clamp(-20.0, 20.0) as i32, (x, y), frame, panel));
        }
    }

    /// Scrolls the panel when it is under the point `(x, y)`, in pixels.
    fn scroll_panel(&mut self, rows: f32, x: f32, y: f32) {
        let Some(view) = hud::build(self).panel.filter(|p| p.rect.has(x, y)) else { return };
        let Some(panel) = self.panel else { return };
        self.wheel_rest += if panel == Panel::Log { rows } else { -rows };
        let whole = self.wheel_rest.trunc();
        self.wheel_rest -= whole;
        let max = view.scroll_max;
        let scroll = (self.scroll.min(max) as i64 + whole as i64).clamp(0, max as i64) as usize;
        if scroll != self.scroll {
            self.scroll = scroll;
            self.hud_dirty = true;
        }
    }

    /// Opens `panel` and closes the other one. When it is open already, it closes.
    pub fn toggle_panel(&mut self, panel: Panel) {
        self.panel = if self.panel == Some(panel) { None } else { Some(panel) };
        (self.scroll, self.wheel_rest, self.hud_dirty) = (0, 0.0, true);
        self.change_camera(|c, frame, panel| c.clamp(frame, panel));
    }

    /// Opens a panel for a screenshot, also from the result view. The details need an expedition.
    pub fn open_panel(&mut self, panel: Panel) -> Result<(), String> {
        if panel == Panel::Details && self.campaign.expedition().is_none() {
            return Err("the details need an expedition, and the squad is on the ship".to_string());
        }
        (self.show_result, self.panel) = (false, None);
        self.toggle_panel(panel);
        Ok(())
    }

    /// Opens the radial menu of `hex`. An error on the ship and for a hex that is not on the map.
    pub fn open_menu(&mut self, hex: Hex) -> Result<(), String> {
        self.campaign.expedition().ok_or("a menu needs an expedition, and the squad is on the ship")?;
        if !Self::on_map(hex) {
            return Err(format!("{hex} is off the map"));
        }
        (self.menu, self.hud_dirty) = (Some(hex), true);
        Ok(())
    }

    /// Opens the radial menu of `hex` for a screenshot. The camera moves when the hex is not in the free part of the
    /// window.
    pub fn show_menu(&mut self, hex: Hex) -> Result<(), String> {
        let area = self.frame.clear_area(self.panel.is_some());
        if Self::on_map(hex) && !area.contains(&self.map_layout().sprite_box(hex)) {
            self.center_on(hex);
        }
        self.open_menu(hex)
    }

    fn close_menu(&mut self) {
        (self.menu, self.tile_menu, self.hud_dirty) = (None, None, true);
    }

    /// Opens the radial menu of a tile, also from the result view and from the other view of the ship. An error in an
    /// expedition and for a tile without a menu.
    pub fn open_tile_menu(&mut self, tile: Tile) -> Result<(), String> {
        if self.campaign.expedition().is_some() {
            return Err("this menu needs the ship, and the squad is on an expedition".to_string());
        }
        tile_menu(&self.campaign, tile).ok_or("this tile has no menu")?;
        self.show_result = false;
        self.market_open = match tile {
            Tile::Model(_) | Tile::Pilot(_) => true,
            // Both views have the mechs.
            Tile::Mech(_) => self.market_open,
            _ => false,
        };
        (self.tile_menu, self.hud_dirty) = (Some(tile), true);
        Ok(())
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

    /// Opens or closes the market view.
    fn toggle_market(&mut self) {
        self.market_open = !self.market_open;
        self.tile_menu = None;
        self.say(if self.market_open {
            "The market is open. Click a mech model or a pilot, then select who gets it."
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
        self.skip();
        let was_out = self.campaign.expedition().is_some();
        let before = self.campaign.expedition().filter(|_| self.animate).map(hud::before_action);
        let result = act(&mut self.campaign);
        let before = before.filter(|_| result.is_ok());
        self.pending = None;
        (self.menu, self.tile_menu, self.focus) = (None, None, None);
        self.dirty = true;
        (self.toast, self.note) = (TOAST_SECONDS, None);
        match self.campaign.expedition().map(View::from_game) {
            Some(view) => {
                self.market_open = false;
                if !was_out {
                    self.known_rocks.clear();
                    (self.panel, self.scroll) = (None, 0);
                    let mech = |id| view.unit(id).and_then(|u| u.mech.as_deref());
                    self.squad_sprites = [1, 2, 3].map(|id| squad_sprite(mech(id), id));
                }
                self.known_rocks.extend(view.rocks());
                self.playback = before.and_then(|before| self.playback_of(before, &view));
                // At the start of a turn the camera goes to the active squad unit. It follows no enemy.
                let turn = view.active().filter(|u| u.is_squad()).map(|u| ((view.round, u.id), u.pos));
                if let Some((turn, pos)) = turn.filter(|(turn, _)| self.turn != Some(*turn)) {
                    self.turn = Some(turn);
                    // For the player, the turn starts after the playback.
                    match &mut self.playback {
                        Some(playback) => playback.center = Some(pos),
                        None => self.start_turn_at(pos),
                    }
                }
                // The selected unit has no bonus to choose any more: the next open offer shows.
                let open = |id: &u32| view.unit(*id).is_some_and(|u| u.has_offer());
                self.offer_unit = self.offer_unit.filter(open);
            }
            None => {
                (self.show_result, self.turn) = (was_out, None);
                if was_out {
                    (self.panel, self.scroll) = (None, 0);
                }
            }
        }
        if self.playback.is_none() {
            self.update_tips();
        }
        match result {
            Ok(text) => {
                self.message = ui_message(&text);
                Ok(())
            }
            Err(e) => {
                // The last sentence of a rejection is for the text mode.
                self.message = e.replace(" Call the actions tool for the list.", "");
                self.note = Some(self.message.clone());
                Err(e)
            }
        }
    }

    /// The playback of the last action with the camera of this moment. `None` when the window shows no effect of it.
    fn playback_of(&self, before: Before, after: &View) -> Option<Playback> {
        let (window, layout) = (self.frame.rect(), self.map_layout());
        let cues = self.campaign.expedition()?.cues();
        let timeline = Timeline::new(&before.view, after, cues, |hex| window.overlaps(&layout.sprite_box(hex)));
        (timeline.total() > 0.0).then_some(Playback { timeline, time: 0.0, before, center: None })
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
        (self.toast, self.note) = (TOAST_SECONDS, Some(self.message.clone()));
        self.dirty = true;
    }

    /// Starts the campaign again with the same seed. The window stays. The tips start again too, but not after
    /// `No more tips`.
    fn restart(&mut self) {
        let (frame, pointer, animate, tips) = (self.frame, self.pointer, self.animate, Tips::new(self.tips.on));
        *self = Session { frame, pointer, animate, tips, ..Session::new(self.seed) };
        self.say(format!("The campaign starts again with seed {}.", self.seed));
    }

    /// Closes the menu of the button `Menu`. A question that waits for its answer counts as cancelled.
    fn close_system(&mut self) {
        let asked = self.system == System::Confirm;
        self.system = System::Closed;
        self.hud_dirty = true;
        if asked {
            self.say("The restart is cancelled. The campaign goes on.");
        }
    }

    /// The part of each input that comes first: any input closes the menu of the button `Menu`, and any input closes
    /// the result view. True when the input is used up.
    fn intercept(&mut self) -> bool {
        if self.system != System::Closed {
            self.close_system();
            return true;
        }
        if self.show_result {
            self.show_result = false;
            self.say("The squad is on the ship. Select a planet and launch the next expedition.");
            return true;
        }
        false
    }

    /// Does what a button of the HUD or of the menus says.
    fn press(&mut self, button: Button) {
        self.hud_dirty = true;
        match button {
            Button::Unit(id) => {
                self.focus = if self.focus == Some(id) { None } else { Some(id) };
                self.center_on_unit(id);
                let view = self.campaign.expedition().map(View::from_game);
                if view.is_some_and(|v| v.unit(id).is_some_and(|u| u.has_offer())) {
                    self.offer_unit = Some(id);
                }
            }
            Button::Arrow(id) => {
                self.focus = Some(id);
                self.center_on_unit(id);
            }
            Button::Card(i) => {
                let hand = self.campaign.expedition().map(View::from_game).and_then(|v| v.active().map(|u| u.playable()));
                let card = hand.and_then(|h| h.get(i).copied());
                let problem = self.campaign.expedition().zip(card).and_then(|(game, card)| hud::card_problem(game, card));
                if let Some(why) = problem {
                    // The same words as in the tooltip.
                    return self.say(why);
                }
                // A second click on the card that waits for a target cancels it.
                self.key(if card.is_some() && self.pending == card { Key::Cancel } else { Key::Slot(i + 1) });
            }
            Button::Bonus(action) => self.act(&action),
            Button::EndTurn => self.act(&Action::EndTurn),
            Button::Log => self.toggle_panel(Panel::Log),
            Button::Details => self.toggle_panel(Panel::Details),
            Button::Menu => self.system = if self.system == System::Closed { System::List } else { System::Closed },
            Button::Help => self.open_help(),
            Button::CloseHelp => self.close_help(),
            Button::TipOk => self.tips.next(),
            Button::NoTips => self.tips.stop(),
            Button::Restart => self.system = System::Confirm,
            Button::Close | Button::CancelRestart => self.close_system(),
            Button::ConfirmRestart => self.restart(),
            Button::Tile(tile) => self.press_tile(tile),
            Button::ToShip => {
                self.intercept();
            }
            Button::Info(_) => {}
        }
    }

    /// A click on a tile of the ship or of the market.
    fn press_tile(&mut self, tile: Tile) {
        match tile {
            Tile::Planet(planet) => {
                let action = ShipAction::Select(planet);
                match self.campaign.ship_action_problem(action) {
                    None => self.ship_act(action),
                    Some(why) => self.say(not_now(&why)),
                }
            }
            Tile::Launch => self.ship_act(ShipAction::Launch),
            Tile::Market | Tile::Back => self.toggle_market(),
            Tile::LastExpedition if self.campaign.reports().is_empty() => self.say(not_now("no expedition is finished")),
            Tile::LastExpedition => (self.show_result, self.dirty) = (true, true),
            Tile::Mech(_) | Tile::Analysis | Tile::Research | Tile::Model(_) | Tile::Pilot(_) => {
                let _ = self.open_tile_menu(tile);
            }
        }
    }

    /// A left click on the point `(x, y)` of the window, in points.
    pub fn click_at(&mut self, x: f32, y: f32) {
        if self.skip() {
            return;
        }
        let (x, y) = self.frame.to_pixels(x, y);
        let hit = hud::hit(self, x, y);
        if self.help {
            // On the box, only the button does something.
            if hit != Hit::Blocked {
                self.close_help();
            }
            return;
        }
        if self.system != System::Closed {
            return match hit {
                Hit::Button(button) => self.press(button),
                Hit::Blocked => {}
                _ => self.close_system(),
            };
        }
        if hit == Hit::Button(Button::Menu) {
            return self.press(Button::Menu);
        }
        if self.intercept() {
            return;
        }
        if self.focus.is_some() && !matches!(hit, Hit::Button(Button::Unit(_) | Button::Arrow(_))) {
            (self.focus, self.hud_dirty) = (None, true);
        }
        match hit {
            Hit::Entry(i) => {
                let Some(entry) = self.menu_now().and_then(|m| m.entries.into_iter().nth(i)) else { return };
                if let Some(why) = entry.locked {
                    // The menu stays open, so the player can click another entry.
                    return self.say(not_now(&why));
                }
                self.close_menu();
                self.do_entry(&entry.action);
            }
            // A click outside of the open menu only closes it.
            _ if self.menu.is_some() || self.tile_menu.is_some() => self.close_menu(),
            Hit::Button(button) => self.press(button),
            Hit::Row(action) => self.act(&action),
            Hit::Map(hex) => self.click(hex),
            Hit::Blocked | Hit::Nothing => {}
        }
    }

    /// The entries of the open radial menu.
    fn menu_now(&self) -> Option<radial::Menu> {
        match self.campaign.expedition() {
            Some(game) => Some(radial::menu(game, &View::from_game(game), self.menu?)),
            None => tile_menu(&self.campaign, self.tile_menu?),
        }
    }

    /// Does the action of an entry of a radial menu.
    fn do_entry(&mut self, action: &EntryAction) {
        match action {
            EntryAction::Game(action) => self.act(action),
            EntryAction::Ship(action) => self.ship_act(*action),
        }
    }

    /// A left click on `hex` in an expedition: the target of the card that waits for one, else the radial menu.
    pub fn click(&mut self, hex: Hex) {
        let Some(game) = self.campaign.expedition() else {
            return;
        };
        let Some(card) = self.pending else {
            let _ = self.open_menu(hex);
            return;
        };
        let units: Vec<(u32, Hex)> = View::from_game(game).units.iter().map(|u| (u.id, u.pos)).collect();
        match target_action(&legal_actions(game), &units, hex, card) {
            Some(action) => self.act(&action),
            None => self.say(wrong_target(card, hex)),
        }
    }

    /// A right click on the point `(x, y)` of the window, in points. It closes a menu, or cancels a card.
    /// Without them, a right click on a hex does the default action.
    pub fn right_click_at(&mut self, x: f32, y: f32) {
        if self.skip() {
            return;
        }
        if self.help {
            return self.close_help();
        }
        if self.intercept() {
            return;
        }
        if self.menu.is_some() || self.tile_menu.is_some() || self.pending.is_some() {
            return self.key(Key::Cancel);
        }
        let (x, y) = self.frame.to_pixels(x, y);
        if let Hit::Map(hex) = hud::hit(self, x, y) {
            self.right_click(hex);
        }
    }

    /// A right click on `hex` in an expedition: `attack` on an enemy, else `move` or `go`. When this action has a
    /// warning or does not exist, the radial menu opens.
    pub fn right_click(&mut self, hex: Hex) {
        if self.open_menu(hex).is_err() {
            return;
        }
        let entry = self.menu_now().and_then(|m| m.default_entry().filter(|e| e.warning.is_none()).cloned());
        if let Some(entry) = entry {
            self.do_entry(&entry.action);
        }
    }

    /// A key press.
    pub fn key(&mut self, key: Key) {
        if self.skip() {
            return;
        }
        if self.help {
            if matches!(key, Key::Help | Key::Cancel) {
                self.close_help();
            }
            return;
        }
        if self.system == System::Confirm && key == Key::Restart {
            return self.restart();
        }
        if self.intercept() || key == Key::Other {
            return;
        }
        if key == Key::Help {
            return self.open_help();
        }
        if key == Key::Cancel && (self.menu.is_some() || self.tile_menu.is_some()) {
            return self.close_menu();
        }
        if key == Key::Cancel && self.pending.is_none() && (self.panel.is_some() || self.focus.is_some()) {
            (self.panel, self.focus, self.hud_dirty) = (None, None, true);
            self.change_camera(|c, frame, panel| c.clamp(frame, panel));
            return;
        }
        let command = match self.campaign.expedition() {
            Some(game) => {
                let view = View::from_game(game);
                let mut legal = legal_actions(game);
                if matches!(key, Key::Mutate(_)) {
                    // Only the offer that the HUD shows: the first one.
                    let shown = offers(&legal, view.active_unit.unwrap_or_default(), self.offer_unit).into_iter().next();
                    legal = shown.map(|(_, actions)| actions).unwrap_or_default();
                }
                key_command(key, &view.active().map(|u| u.playable()).unwrap_or_default(), &legal)
            }
            None => match key {
                Key::Launch => return self.ship_act(ShipAction::Launch),
                Key::Market => return self.toggle_market(),
                Key::Planet => return self.ship_act(ShipAction::Select(self.campaign.next_open_planet())),
                Key::Cancel if self.market_open => return self.toggle_market(),
                Key::Restart => KeyCommand::Restart,
                Key::Cancel => KeyCommand::Cancel,
                _ => KeyCommand::Nothing("This key works only in an expedition. Click a tile of the ship.".to_string()),
            },
        };
        match command {
            KeyCommand::Act(action) => self.act(&action),
            KeyCommand::AwaitTarget(card) => {
                self.pending = Some(card);
                self.menu = None;
                self.say(target_prompt(card));
                // The HUD shows the prompt as long as the card waits.
                self.note = None;
            }
            KeyCommand::Restart => (self.system, self.hud_dirty) = (System::Confirm, true),
            KeyCommand::Cancel => {
                let waits = self.pending.take().is_some();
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

    /// All rows of the details panel of an expedition.
    fn rows(&self) -> (crate::rows::TextArea, Vec<crate::panel::Line>) {
        let area = crate::rows::TextArea::panel(&self.frame, self.frame.right_column(true));
        (area, crate::panel::panel_rows(self, &area))
    }

    /// All texts of the ship, the market or the result view with their tooltips, or of the details panel in an
    /// expedition. One space is between two words.
    pub(crate) fn text(&self) -> String {
        let rows: Vec<String> = if self.campaign.expedition().is_some() {
            self.rows().1.into_iter().map(|r| r.text).collect()
        } else {
            let hud = hud::build(self);
            let painted = hud.paints.into_iter().filter_map(|p| match p.shape {
                crate::paint::Shape::Text { text, .. } => Some(text),
                _ => None,
            });
            painted.chain(hud.widgets.into_iter().flat_map(|w| w.tip).map(|(text, _)| text)).collect()
        };
        rows.iter().flat_map(|r| r.split_whitespace()).collect::<Vec<_>>().join(" ")
    }

    /// Clicks the middle of `rect`, which is in pixels.
    pub(crate) fn click_rect(&mut self, rect: crate::layout::Rect) {
        let (x, y) = self.point_of(rect);
        self.click_at(x, y);
    }

    /// The middle of `rect` in points.
    pub(crate) fn point_of(&self, rect: crate::layout::Rect) -> (f32, f32) {
        let middle = |start: i32, size: i32| (start as f32 + size as f32 / 2.0) / self.frame.sf;
        (middle(rect.x, rect.w), middle(rect.y, rect.h))
    }

    /// Clicks a button of the HUD or a tile of the ship on its place.
    pub(crate) fn click_button(&mut self, button: &Button) {
        let hud = hud::build(self);
        let widget = hud.widgets.iter().find(|w| w.button == *button).unwrap_or_else(|| panic!("no button {button:?}"));
        self.click_rect(widget.rect);
    }

    pub(crate) fn click_tile(&mut self, tile: Tile) {
        self.click_button(&Button::Tile(tile));
    }

    /// Clicks the entry with this action text in the open radial menu.
    pub(crate) fn click_entry(&mut self, action: &str) {
        let (menu, ring) = hud::open_menu(self).expect("an open menu");
        let i = menu.entries.iter().position(|e| e.action.to_string() == action);
        self.click_rect(ring.boxes[i.unwrap_or_else(|| panic!("no entry '{action}' in {menu:#?}"))]);
    }

    /// Clicks everything that a ship action needs, from the ship or from the market.
    pub(crate) fn click_ship(&mut self, action: &str) {
        let tile = match ShipAction::parse(action).unwrap() {
            ShipAction::Analyse(_) => Tile::Analysis,
            ShipAction::Research(_) | ShipAction::ResearchShip(_) => Tile::Research,
            ShipAction::Fit(_, id) => Tile::Mech(id),
            ShipAction::Buy(model, _) => Tile::Model(model),
            ShipAction::Hire(pilot, _) => Tile::Pilot(pilot),
            ShipAction::Select(planet) => Tile::Planet(planet),
            ShipAction::Launch => Tile::Launch,
        };
        match (tile, self.screen()) {
            (Tile::Mech(_), _) => {}
            (Tile::Model(_) | Tile::Pilot(_), Screen::Ship) => self.click_tile(Tile::Market),
            (Tile::Analysis | Tile::Research | Tile::Planet(_) | Tile::Launch, Screen::Market) => self.click_tile(Tile::Back),
            _ => {}
        }
        self.click_tile(tile);
        if !matches!(tile, Tile::Planet(_) | Tile::Launch) {
            assert_eq!(self.tile_menu, Some(tile));
            self.click_entry(action);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::tests::check_places;
    use brassblight_core::{Cue, Model, Pilot, Planet, ShipUpgrade, Upgrade};

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(str::to_string).collect()
    }

    fn lines(text: &str) -> Vec<String> {
        parse_actions(text).unwrap()
    }

    #[test]
    fn options() {
        assert_eq!(Options::parse(args("")).unwrap(), Options { seed: 1, ..Options::default() });
        let o = Options::parse(args("--screenshot a.png --size 1280x720 --menu 3,-2 --log")).unwrap();
        assert_eq!((o.size, o.menu, o.panel), (Some((1280, 720)), Some(Hex::new(3, -2)), Some(Panel::Log)));
        assert_eq!(Options::parse(args("--details")).unwrap().panel, Some(Panel::Details));
        assert!(!o.overview && Options::parse(args("--overview")).unwrap().overview);
        for (key, tile) in [("mech3", Tile::Mech(3)), ("research", Tile::Research), ("ripper", Tile::Model(Model::Ripper))] {
            assert_eq!(Options::parse(args(&format!("--ship-menu {key}"))).unwrap().ship_menu, Some(tile));
        }
        for (bad, text) in [
            ("--ship-menu bridge", "--ship-menu needs mech1, mech2, mech3, analysis, research, a model key or a pilot key, not 'bridge'"),
            ("--ship-menu", "--ship-menu needs a value"),
            ("--size 1280x720", "--size works only with --screenshot PATH"),
            ("--screenshot a.png --size 1280", "--size needs WxH"),
            ("--screenshot a.png --size 10x10", "--size needs WxH"),
            ("--menu 3", "--menu needs a hex Q,R, not '3'"),
            ("--menu", "--menu needs a value"),
            ("--anim 0.5", "--anim works only with --screenshot PATH"),
            ("--tips", "--tips works only with --screenshot PATH"),
            ("--screenshot a.png --anim -1", "--anim needs seconds from 0 on, not '-1'"),
            ("--screenshot a.png --anim x", "--anim needs seconds from 0 on, not 'x'"),
            ("--log --details", "only one of --log and --details can be open"),
        ] {
            let err = Options::parse(args(bad)).unwrap_err();
            assert!(err.starts_with(text), "{err}");
        }
        let o = Options::parse(args("--screenshot a.png --anim 0.5 --tips --help-screen")).unwrap();
        assert_eq!((o.anim, o.tips, o.help_screen), (Some(0.5), true, true));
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
        // L does nothing in an expedition. A click on the large button launches too.
        s.key(Key::Launch);
        assert!(s.message.starts_with("Launch works only on the ship"), "{}", s.message);
        let mut s = Session::new(4);
        assert!(s.text().contains("Launch to Rustmoor"), "{}", s.text());
        s.click_tile(Tile::Launch);
        assert_eq!(s.screen(), Screen::Expedition);
    }

    #[test]
    fn keys_and_clicks_fit_plating_on_ada() {
        let mut s = Session::new(1);
        s.click_ship("analyse minerals");
        assert!(s.message.starts_with("The ship analyses minerals."), "{}", s.message);
        s.click_ship("research plating");
        assert!(s.message.contains("Click a mech to fit it.") && !s.message.contains("<unit id>"), "{}", s.message);
        s.click_tile(Tile::Mech(1));
        assert_eq!(s.tile_menu, Some(Tile::Mech(1)));
        // Esc closes the menu and pays nothing.
        s.key(Key::Cancel);
        assert_eq!((s.tile_menu, s.campaign.stock().minerals), (None, 1));
        s.click_ship("fit plating 1");
        assert!(s.message.starts_with("The mech of Ada [1] gets plating"), "{}", s.message);
        assert_eq!((s.tile_menu, s.campaign.stock().minerals), (None, 0));
        assert!(s.text().contains("Minerals 0") && s.text().contains("Slot 1 plating Slot 2 free"), "{}", s.text());
        s.key(Key::Launch);
        let hp = |g: &Game| View::from_game(g).unit(1).unwrap().max_hp;
        assert_eq!(hp(s.game()), hp(&Game::new(1)) + 3);
    }

    #[test]
    fn the_menu_of_a_mech_fits_an_upgrade_on_this_mech() {
        let mut s = Session::new(1);
        s.apply_all(&lines("analyse minerals\nresearch plating")).unwrap();
        s.click_tile(Tile::Mech(2));
        assert!(s.campaign.roster()[1].upgrades.is_empty(), "the click only opens the menu");
        s.click_entry("fit plating 2");
        assert_eq!(s.campaign.roster()[1].upgrades, [Upgrade::Plating]);
        assert!(s.campaign.roster()[0].upgrades.is_empty() && s.campaign.roster()[2].upgrades.is_empty());
    }

    #[test]
    fn a_ship_action_that_is_not_legal_shows_the_reason() {
        let mut s = Session::new(1);
        let before = s.campaign.snapshot();
        for (action, why) in [
            ("research lens", "Not now: it needs 'analyse bio' first."),
            ("analyse apex", "it costs 1 apex part, and the stock is"),
            ("fit plating 1", "it needs 'research plating' first"),
        ] {
            s.click_ship(action);
            assert!(s.message.contains(why), "{}", s.message);
            assert!(s.tile_menu.is_some() && s.campaign.snapshot() == before, "{action}: the menu stays open");
            s.key(Key::Cancel);
        }
        // An illegal action of an expedition.
        let mut s = Session::flying(1);
        let before = s.campaign.snapshot();
        s.key(Key::Salvage);
        assert!(s.message.starts_with("Salvage works only on a wreck"), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
    }

    /// All texts of the current screen are in their areas, and no two areas overlap. The details panel of an expedition
    /// scrolls.
    fn assert_fits(s: &Session) {
        check_places(s);
        if s.screen() == Screen::Expedition {
            let (area, rows) = s.rows();
            assert!(rows.iter().all(|r| r.text.chars().count() <= area.cols()));
        }
    }

    /// Every legal ship action, with each unit id, is available with the mouse alone on the ship or in the market, and
    /// the clicks do exactly this action. The states are the start, each step of a script, and the
    /// return from an expedition. In each state, both views fit.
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
            // A market action of the core stands for one action for each unit.
            let actions = s.campaign.ship_actions().into_iter().filter(|i| i.locked.is_none()).flat_map(|i| {
                match i.action.strip_suffix("<unit id>") {
                    Some(start) => (1..=3).map(|id| format!("{start}{id}")).collect(),
                    None => vec![i.action],
                }
            });
            let legal = |a: &String| s.campaign.ship_action_problem(ShipAction::parse(a).unwrap()).is_none();
            for action in actions.filter(legal) {
                let mut by_click = ship(n);
                by_click.click_ship(&action);
                assert_eq!(by_click.tile_menu, None, "{action}: the menu closes");
                let mut by_text = ship(n);
                by_text.campaign.act_text(&action).unwrap();
                assert_eq!(by_click.campaign.snapshot(), by_text.campaign.snapshot(), "{action}");
                clicked.insert(action);
            }
        }
        clicked
    }

    /// The entry with this action text in the menu of a tile.
    fn entry_of(s: &Session, tile: Tile, action: &str) -> radial::Entry {
        let entries = tile_menu(&s.campaign, tile).expect("a menu").entries;
        entries.into_iter().find(|e| e.action.to_string() == action).unwrap_or_else(|| panic!("no entry '{action}'"))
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
        // Before the analysis the research shows with its reason.
        let research = entry_of(&s, Tile::Research, "research escape");
        assert_eq!((research.cost.as_str(), research.locked.as_deref()), ("1 mineral", Some("it needs 'analyse minerals' first")));
        s.click_ship("analyse minerals");
        s.click_ship("research escape");
        assert_fits(&s);
        for id in [1, 3] {
            s.click_ship(&format!("fit escape {id}"));
            assert_fits(&s);
        }
        assert_eq!([0, 1, 2].map(|i| s.campaign.roster()[i].upgrades.len()), [1, 0, 1]);
        s.key(Key::Launch);
        for name in ["Ada", "Cog"] {
            assert_fits(&s);
            assert!(s.text().contains(" escape (1 AP)"), "{name}");
            s.key(Key::Escape);
            assert!(s.message.starts_with(&format!("{name} escapes from ")), "{}", s.message);
        }
        // Brask has no device: no action in the panel, and the key gives the reason.
        assert!(!s.text().contains(" escape (1 AP)") && s.text().contains("Escaped: 2"));
        s.key(Key::Escape);
        assert!(s.message.starts_with("Escape works only when the mech has the escape device"), "{}", s.message);
        while s.screen() == Screen::Expedition {
            s.key(Key::Extract);
        }
        // The result view shows the end text and one row for each unit. The tile opens the same view again.
        for _ in 0..2 {
            assert_eq!(s.screen(), Screen::Result);
            assert_fits(&s);
            let text = s.text();
            for part in [
                "an escape does not count for VICTORY",
                "Ada [1]: escaped in round 1 Damage taken 0 ",
                "Brask [2]: extracted in round ",
                "Cog [3]: escaped in round 1 ",
            ] {
                assert!(text.contains(part), "{part}: {text}");
            }
            s.key(Key::Other);
            assert_eq!(s.screen(), Screen::Ship);
            assert_fits(&s);
            s.click_tile(Tile::LastExpedition);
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
        assert_fits(&s);
        for (action, cost) in [("research springs", "1 bio material"), ("research seismograph", "2 minerals")] {
            let entry = entry_of(&s, Tile::Research, action);
            assert!(entry.cost == cost && entry.locked.is_some(), "{entry:?}");
        }
        assert!(s.text().contains("Ship upgrades: none"));
        s.click_ship("analyse minerals");
        s.click_ship("research seismograph");
        assert_eq!(s.campaign.ship_upgrades(), [ShipUpgrade::Seismograph]);
        assert!(s.text().contains("Ship upgrades: seismograph"));
        // A ship upgrade has no entry in the menu of a mech.
        assert_eq!(tile_menu(&s.campaign, Tile::Mech(1)).unwrap().entries.len(), Upgrade::ALL.len());
        s.click_ship("analyse bio");
        s.click_ship("research springs");
        assert_fits(&s);
        s.click_ship("fit springs 2");
        assert_eq!(s.campaign.roster()[1].upgrades, [Upgrade::Springs]);
        assert_fits(&s);
        // The panel has the hex of the apex in the line with the goal.
        s.key(Key::Launch);
        assert_fits(&s);
        let pos = s.game().apex_sign().unwrap().pos.unwrap();
        let text = s.text();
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

    /// Random campaigns with escapes and extractions: the result view, the ship screen and the market always fit.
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

    /// All texts on the tile of a planet, then its tooltip.
    fn planet_text(s: &Session, planet: Planet) -> String {
        let hud = hud::build(s);
        let tile = hud.widgets.iter().find(|w| w.button == Button::Tile(Tile::Planet(planet))).expect("a tile");
        let on_tile = hud.paints.iter().filter(|p| tile.rect.contains(&p.rect));
        let painted = on_tile.filter_map(|p| match &p.shape {
            crate::paint::Shape::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
        painted.chain(tile.tip.iter().map(|(text, _)| text.clone())).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn a_click_and_p_select_a_planet() {
        let mut s = Session::new(1);
        assert_fits(&s);
        for p in Planet::ALL {
            let text = planet_text(&s, p);
            for part in [p.name(), &p.apex().describe(), p.apex().name, p.level().name(), &p.rewards_text()] {
                assert!(text.contains(part), "{part}: {text}");
            }
        }
        assert!(planet_text(&s, Planet::Rustmoor).contains("SELECTED"));
        assert!(planet_text(&s, Planet::Fumefen).contains("open"));
        assert!(planet_text(&s, Planet::Ironreach).contains("LOCKED"));
        s.click_tile(Tile::Planet(Planet::Fumefen));
        assert_eq!((s.campaign.planet(), s.screen()), (Planet::Fumefen, Screen::Ship));
        assert!(planet_text(&s, Planet::Fumefen).contains("SELECTED") && s.text().contains("Launch to Fume Fen"));
        // P skips the locked planet.
        s.key(Key::Planet);
        assert_eq!(s.campaign.planet(), Planet::Rustmoor);
        s.key(Key::Planet);
        assert_eq!(s.campaign.planet(), Planet::Fumefen);
        // A click on a locked planet shows the reason and changes nothing.
        let before = s.campaign.snapshot();
        s.click_tile(Tile::Planet(Planet::Ironreach));
        let why = "Not now: Iron Reach is locked: it opens after 1 VICTORY on Rustmoor or Fume Fen.";
        assert_eq!(s.message, why);
        assert!(planet_text(&s, Planet::Ironreach).contains(why));
        s.click_tile(Tile::Planet(Planet::Fumefen));
        assert!(s.message.contains("Fume Fen is selected already"), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
        s.key(Key::Launch);
        assert_eq!(s.game().planet(), Planet::Fumefen);
        // P does nothing in an expedition.
        s.key(Key::Planet);
        assert!(s.message.starts_with("The selection of a planet works only on the ship"), "{}", s.message);
        for _ in 0..3 {
            s.key(Key::Extract);
        }
        assert!(s.text().contains("Planet: Fume Fen Round: 1 Pay: nothing"), "{}", s.text());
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
            s.click_tile(Tile::Back);
            assert_eq!(s.screen(), Screen::Ship);
            s.click_tile(Tile::Market);
            assert_eq!(s.screen(), Screen::Market);
            s.key(Key::Market);
            assert_eq!(s.screen(), Screen::Ship);
        }
        // Esc first closes a radial menu, then the market.
        s.key(Key::Market);
        s.click_tile(Tile::Model(Model::Strider));
        assert_eq!(s.tile_menu, Some(Tile::Model(Model::Strider)));
        s.key(Key::Cancel);
        assert_eq!((s.tile_menu, s.screen()), (None, Screen::Market));
        s.key(Key::Cancel);
        assert_eq!((s.screen(), s.message.as_str()), (Screen::Ship, "The market is closed."));
        s.key(Key::Cancel);
        assert_eq!((s.screen(), s.message.as_str()), (Screen::Ship, "Nothing to cancel."));
        // A menu does not stay after the view closes.
        s.key(Key::Market);
        s.click_tile(Tile::Pilot(Pilot::Agna));
        s.key(Key::Market);
        assert_eq!((s.tile_menu, s.campaign.snapshot()), (None, before));
        // L launches from the market. The ship screen opens after the expedition. M does nothing outside.
        s.key(Key::Market);
        s.key(Key::Launch);
        assert_eq!(s.screen(), Screen::Expedition);
        s.key(Key::Market);
        assert!(s.message.starts_with("The market works only on the ship"), "{}", s.message);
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
        let mut s = Session::new(1);
        s.key(Key::Market);
        s.click_tile(Tile::Model(Model::Tinker));
        assert_eq!(entry_of(&s, Tile::Model(Model::Tinker), "buy tinker 2").label, "Replace Brask [2]");
        s.click_entry("buy tinker 2");
        assert!(s.message.starts_with("Brask [2] gets the mech tinker "), "{}", s.message);
        assert_eq!((s.campaign.roster()[1].model, s.tile_menu, s.screen()), (Model::Tinker, None, Screen::Market));
        assert_eq!(s.campaign.stock().minerals, 1);
        let mut s = Session::new(1);
        s.click_ship("hire sabeth 3");
        assert!(s.message.starts_with("Sabeth [3] joins the squad"), "{}", s.message);
        assert!(s.campaign.is_hired(Pilot::Sabeth) && s.text().contains("HIRED"));
        assert!(s.text().contains("Sabeth [3] Mech: tinker Trait: mechanic HP"), "{}", s.text());
        // The ship screen shows the mech and the trait too.
        s.key(Key::Cancel);
        assert_eq!(s.screen(), Screen::Ship);
        assert!(s.text().contains("Sabeth [3] Mech: tinker Trait: mechanic HP"));
        s.key(Key::Launch);
        assert_eq!(View::from_game(s.game()).unit(3).unwrap().mech_text(), "tinker, mechanic");
    }

    #[test]
    fn a_buy_or_hire_that_is_not_legal_shows_the_reason() {
        let mut s = Session::new(1);
        s.key(Key::Market);
        let before = s.campaign.snapshot();
        s.click_ship("buy ripper 1");
        assert_eq!(
            s.message,
            "Not now: it costs 8 minerals, 1 bio material, and the stock is minerals 4, bio material 2, apex parts 0."
        );
        s.key(Key::Cancel);
        // The same model. The menu stays open, so another mech needs only one more click.
        s.click_ship("buy strider 1");
        assert_eq!(s.message, "Not now: the mech of Ada [1] is a strider already.");
        assert_eq!((s.campaign.snapshot(), s.tile_menu), (before, Some(Tile::Model(Model::Strider))));
        s.key(Key::Cancel);
        s.click_ship("hire agna 1");
        let before = s.campaign.snapshot();
        s.click_ship("hire agna 2");
        assert!(s.message.contains("Agna is hired already (one time in a campaign)"), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
    }

    #[test]
    fn after_a_retreat_the_ship_opens_and_a_second_launch_works() {
        for by_click in [false, true] {
            let mut s = Session::flying(1);
            for _ in 0..3 {
                s.key(Key::Extract);
            }
            assert_eq!(s.screen(), Screen::Result);
            assert!(s.text().starts_with("Expedition 1: RETREAT 3 squad units extracted"), "{}", s.text());
            if by_click {
                s.click_at(800.0, 450.0);
            } else {
                s.key(Key::Other);
            }
            assert_eq!(s.screen(), Screen::Ship);
            assert!(s.text().contains("Last expedition 1: RETREAT Rustmoor, round 1"), "{}", s.text());
            s.key(Key::Launch);
            assert_eq!(s.screen(), Screen::Expedition);
            assert_eq!(s.game().seed(), s.campaign.expedition_seed(2));
            // The rocks of the first map are forgotten.
            assert_eq!(s.known_rocks, View::from_game(s.game()).rocks());
            assert!(s.rows().1[0].text.contains("expedition 2"));
        }
    }

    /// A session with animations in which an enemy attacked during the last action. The playback runs.
    fn with_enemy_attack() -> Session {
        for seed in 1..=20 {
            let mut s = Session::flying(seed);
            s.animate = true;
            for _ in 0..80 {
                let Some(game) = s.campaign.expedition() else { break };
                let view = View::from_game(game);
                let me = view.active().unwrap().pos;
                let foe = view.units.iter().filter(|u| !u.is_squad()).map(|u| u.pos).min_by_key(|h| h.distance(me));
                let legal = legal_actions(game);
                let near = |a: &&Action| match (a, foe) {
                    (Action::Move { to }, Some(foe)) => to.distance(foe) < me.distance(foe),
                    (Action::Move { to }, None) => to.distance(Hex::new(0, 0)) > me.distance(Hex::new(0, 0)),
                    _ => false,
                };
                let action = legal.iter().find(near).unwrap_or(&Action::EndTurn).clone();
                s.act(&action);
                let attacked = s.campaign.expedition().is_some_and(|g| {
                    let by_enemy = |c: &Cue| matches!(c, Cue::Attack { attacker, from: Some(_), .. } if *attacker > 3);
                    g.cues().iter().any(by_enemy)
                });
                if attacked && s.playback.is_some() {
                    return s;
                }
            }
        }
        panic!("no enemy attack");
    }

    #[test]
    fn each_input_during_a_playback_only_finishes_it() {
        let start = with_enemy_attack();
        let (snapshot, events) = (start.campaign.snapshot(), start.campaign.events().len());
        for input in 0..7 {
            let mut s = with_enemy_attack();
            assert_eq!(s.campaign.snapshot(), snapshot);
            s.tick(0.05);
            assert!(s.playback.is_some());
            let end_turn = {
                let hud = hud::build(&s);
                s.point_of(hud.widgets.iter().find(|w| w.button == Button::EndTurn).unwrap().rect)
            };
            let middle = (960.0, 500.0);
            match input {
                0 => s.key(Key::EndTurn),
                1 => s.key(Key::Other),
                2 => s.key(Key::Help),
                3 => s.right_click_at(middle.0, middle.1),
                4 | 5 => {
                    let (x, y) = if input == 4 { middle } else { end_turn };
                    s.mouse_down(Grab::Left, x, y);
                    s.mouse_up(Grab::Left);
                }
                _ => s.click_at(end_turn.0, end_turn.1),
            }
            assert!(s.playback.is_none() && s.dirty, "{input}");
            assert_eq!((s.campaign.snapshot(), s.campaign.events().len()), (snapshot.clone(), events), "{input}");
            assert!(s.menu.is_none() && !s.help && s.system == System::Closed && s.drag.is_none(), "{input}");
            // The next input works again.
            s.key(Key::EndTurn);
            assert_ne!(s.campaign.snapshot(), snapshot);
        }
    }

    #[test]
    fn a_playback_ends_by_itself_and_the_camera_moves_after_it() {
        let mut s = with_enemy_attack();
        let (total, center) = (s.playback.as_ref().unwrap().timeline.total(), s.playback.as_ref().unwrap().center);
        let layout = s.map_layout();
        assert!(total <= crate::anim::MAX_SECONDS);
        // The HUD has no hover, no rings and no new events now, and it fits at each time.
        s.mouse_move(Some((960.0, 500.0)));
        assert_eq!(s.hit, Hit::Nothing);
        let mut time = 0.0;
        while time + 0.1 < total {
            check_places(&s);
            assert!(hud::build(&s).parts.iter().all(|(name, _)| *name != "last events"));
            assert_eq!(s.map_layout(), layout);
            s.tick(0.1);
            time += 0.1;
        }
        s.tick(0.2);
        assert!(s.playback.is_none() && s.dirty && s.toast_shown());
        let mut after = s.camera;
        if let Some(hex) = center {
            after.center_on(hex, &s.frame, false);
        }
        assert_eq!(s.map_layout(), after.layout(&s.frame));
        assert!(hud::build(&s).parts.iter().any(|(name, _)| *name == "last events"));
    }

    /// The HP bar and the card of a target have the old value before the hit.
    #[test]
    fn the_hud_shows_the_hp_of_the_moment() {
        let s = with_enemy_attack();
        let before = &s.playback.as_ref().unwrap().before.view;
        for u in before.units.iter().filter(|u| u.is_squad()) {
            let text = format!("{}/{} HP", u.hp, u.max_hp);
            let paints = hud::build(&s).paints;
            assert!(paints.iter().any(|p| matches!(&p.shape, crate::paint::Shape::Text { text: t, .. } if *t == text)), "{text}");
        }
    }

    #[test]
    fn the_end_of_an_expedition_has_no_playback() {
        let mut s = Session::flying(1);
        s.animate = true;
        for _ in 0..2 {
            s.key(Key::Extract);
            assert!(s.playback.is_some());
            s.key(Key::Other);
        }
        s.key(Key::Extract);
        assert_eq!((s.playback.is_none(), s.screen()), (true, Screen::Result));
        // A rejected action has no playback, and a restart keeps the animations.
        s.key(Key::Other);
        s.key(Key::Launch);
        s.key(Key::Salvage);
        assert!(s.playback.is_none());
        s.key(Key::Restart);
        s.key(Key::Restart);
        assert!(s.animate);
    }

    #[test]
    fn restart_needs_a_second_r() {
        let mut s = Session::new(1);
        s.apply_all(&lines("analyse minerals\nlaunch\nend_turn")).unwrap();
        let before = s.campaign.snapshot();
        s.key(Key::Restart);
        assert_eq!(s.system, System::Confirm);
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
    fn each_offered_bonus_has_a_key_and_a_button() {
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
        assert_eq!(offer.len(), 9);
        // The first three are for the active unit.
        for (i, info) in offer.iter().take(3).enumerate() {
            let key = info.action.trim_start_matches("mutate ");
            // The panel shows the full effect.
            let line = format!("[click]  {}: {}", info.action, info.description);
            assert!(crate::panel::panel_lines(&start).iter().any(|l| l.text == line), "{line}");
            let (mut by_key, mut by_click) = (with_offer(), with_offer());
            by_key.key(Key::Mutate(i + 1));
            by_click.click_button(&Button::Bonus(Action::parse(&info.action).unwrap()));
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
            assert!(s.message.starts_with("No squad unit has an open mutation offer."), "{}", s.message);
        }
        assert_eq!(s.campaign.snapshot(), before);
    }

    #[test]
    fn a_right_click_moves_the_active_unit() {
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
        let (x, y) = s.point_of(s.map_layout().sprite_box(to));
        s.right_click_at(x, y);
        assert!(s.dirty);
        assert!(s.message.starts_with("Ada moves to "), "{}", s.message);
        assert_eq!(View::from_game(s.game()).unit(1).unwrap().pos, to);
        // A click off the map changes nothing.
        let before = s.game().events().len();
        s.click(Hex::new(40, 40));
        s.right_click(Hex::new(40, 40));
        assert_eq!((s.menu, s.game().events().len()), (None, before));
    }

    #[test]
    fn a_right_click_on_a_far_hex_does_go() {
        // The nearest visible hex 2 steps away that `go` accepts, on the first seed that has one.
        let near = Hex::new(0, 0).neighbors();
        let two_steps = near.iter().flat_map(|h| h.neighbors()).filter(|h| h.distance(Hex::new(0, 0)) == 2);
        let start = Session::flying(1);
        let previews: Vec<_> = two_steps.filter_map(|h| Some((h, start.game().go_preview(h).ok()?))).collect();
        let to = previews.iter().find(|(_, go)| go.warning.is_none()).expect("a hex for go").0;
        // A walk that ends the turn on the landing zone has a warning: the click only opens the menu.
        if let Some((hex, _)) = previews.iter().find(|(_, go)| go.warning.is_some()) {
            let mut s = Session::flying(1);
            s.right_click(*hex);
            assert_eq!((s.menu, s.campaign.snapshot()), (Some(*hex), start.campaign.snapshot()));
        }
        let (mut clicked, mut text) = (Session::flying(1), Session::flying(1));
        let (x, y) = clicked.point_of(clicked.map_layout().sprite_box(to));
        clicked.right_click_at(x, y);
        text.apply_all(&[format!("go {} {}", to.q, to.r)]).unwrap();
        assert!(clicked.message.starts_with(&format!("Ada goes toward {to}")), "{}", clicked.message);
        assert_eq!((&clicked.message, clicked.campaign.snapshot()), (&text.message, text.campaign.snapshot()));
        // An adjacent hex still gives a move, also when a far hex gives go.
        let mut s = Session::flying(1);
        let step = near.into_iter().find(|h| legal_actions(s.game()).contains(&Action::Move { to: *h })).unwrap();
        s.right_click(step);
        assert!(s.message.starts_with(&format!("Ada moves to {step}")), "{}", s.message);
        // A hex that go does not accept: the menu has the reason, and nothing changes.
        let mut s = Session::flying(1);
        let view = View::from_game(s.game());
        let far = |h: &Hex| h.distance(Hex::new(0, 0)) >= 2 && view.terrain(*h) == Some("rock");
        let rock = view.tiles.iter().map(|t| t.hex()).find(far).unwrap();
        let before = s.campaign.snapshot();
        s.right_click(rock);
        let (_, why) = s.menu_now().and_then(|m| m.reason).expect("a reason");
        assert!(why.contains(&format!("{rock} is rock")), "{why}");
        assert_eq!(s.campaign.snapshot(), before);
        s.key(Key::Cancel);
        assert_eq!(s.menu, None);
        // With a card that waits for a target, a far click does not walk.
        s.pending = Some(Card::Jab);
        s.click(to);
        assert!(s.message.starts_with(&format!("Jab cannot target {to}")), "{}", s.message);
        assert_eq!(s.campaign.snapshot(), before);
    }

    /// The mouse alone walks into the fog: a left click opens the menu with `Go`, and a click on the entry walks. A
    /// right click walks at once.
    #[test]
    fn a_click_on_an_unseen_hex_walks_toward_it() {
        let to = Hex::new(-5, -4);
        let fresh = || {
            let mut s = Session::flying(1);
            s.center_on(to);
            s
        };
        let mut s = fresh();
        let view = View::from_game(s.game());
        assert_eq!((view.terrain(to), view.unit_at(to).is_none()), (None, true));
        let (x, y) = s.point_of(s.map_layout().sprite_box(to));
        s.click_at(x, y);
        let menu = s.menu_now().expect("a menu");
        assert_eq!((s.menu, menu.entries.len(), menu.entries[0].label.as_str()), (Some(to), 2, "Go"));
        let (_, ring) = hud::open_menu(&s).unwrap();
        s.click_rect(ring.boxes[0]);
        assert!(s.message.starts_with(&format!("Ada goes toward {to}: ")), "{}", s.message);
        let mut right = fresh();
        right.right_click_at(x, y);
        assert_eq!((&right.message, right.campaign.snapshot()), (&s.message, s.campaign.snapshot()));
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
        s.right_click(at);
        assert!(s.message.contains(&format!(" goes toward {at}")), "{}", s.message);
        for _ in 0..40 {
            if legal_actions(s.game()).contains(&Action::Absorb) {
                break;
            }
            let events = s.game().events().len();
            // An action with a warning only opens the menu.
            s.right_click(at);
            s.menu = None;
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
            // An action with a warning only opens the menu.
            s.right_click(at);
            s.menu = None;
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
        // The panel has the action.
        let (_, rows) = s.rows();
        assert!(rows.iter().any(|r| r.text.starts_with("click ") && r.text.contains("play surge")), "{rows:#?}");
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
            s.right_click(to.expect("a move away from (0, 0)"));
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
