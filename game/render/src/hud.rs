//! The HUD of an expedition: the top bar, the squad on the left, the bottom bar with the cards, the messages and the
//! open panel on the right, the tooltips and the menu for the restart. `build` places everything, `hit` says what is
//! under the mouse, and `overlay` has the shapes for the renderer. All values come from the core.
//!
//! On the ship, `build` has the tiles of `ship` instead of the HUD. The panel, the menus and the tooltips are the same.

use crate::anim::Before;
use crate::areas::Tile;
use crate::help;
use crate::input::offers;
use crate::layout::Rect;
use crate::log_view::{event_style, log_rows, squad_names};
use crate::paint::{Canvas, LARGE, NORMAL, Paint, SMALL, cols, place_near, row_h, style_key, wrapped};
use crate::panel::{Line, goal_text, panel_rows, threat_text};
use crate::radial::{self, detail_text};
use crate::rows::{TextArea, wrap};
use crate::session::{Panel, Screen, Session, System};
use crate::ship;
use crate::tips;
use crate::view::{UnitView, View, actions_of, legal_actions};
use brassblight_core::game::{COVER_SCRUB, HEIGHT_BONUS, MUTATION_LIMIT};
use brassblight_core::{Action, ActionInfo, Card, Game, Hex};

/// How many of the last events show at most for a short time when the log is closed, and how many rows they have
/// together with the note.
pub const TOAST_EVENTS: usize = 3;
pub const TOAST_ROWS: usize = 4;
/// The size of the arrow to an enemy that is out of the window, in points.
const ARROW_SIZE: (i32, i32) = (50, 28);
/// The height of the panel at least, in points, also with many messages above and below it.
const PANEL_MIN_H: i32 = 300;

/// A part of the HUD that a click uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Button {
    /// Show this unit on the map: the camera centers on it. The offer of a unit with an open one shows too.
    Unit(u32),
    /// The arrow at the window edge to this enemy, which is in sight of the squad but out of the window.
    Arrow(u32),
    /// Play the card or the one-use item in this place of `UnitView::playable`.
    Card(usize),
    /// Take this bonus of the mutation offer.
    Bonus(Action),
    EndTurn,
    Log,
    Details,
    /// Open the help screen.
    Help,
    CloseHelp,
    /// The tip: show the next one, or never show one again.
    TipOk,
    NoTips,
    /// Open the menu with `Restart` and `Close`.
    Menu,
    Restart,
    Close,
    /// The answers to the question before a restart.
    ConfirmRestart,
    CancelRestart,
    /// A tile of the ship or of the market.
    Tile(Tile),
    /// Close the result view.
    ToShip,
    /// A text on the ship that has only a tooltip. A click does nothing.
    Info(&'static str),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Widget {
    pub rect: Rect,
    pub button: Button,
    /// The tooltip: rows of text with their palette keys.
    pub tip: Vec<(String, char)>,
}

/// The open panel with the rows that it shows now.
#[derive(Clone, Debug, PartialEq)]
pub struct PanelView {
    pub rect: Rect,
    pub area: TextArea,
    pub rows: Vec<Line>,
    /// How far the player can scroll, in rows.
    pub scroll_max: usize,
}

/// Everything of the HUD on its place.
pub struct Hud {
    /// The areas that take a click, with their names. They do not overlap.
    pub parts: Vec<(&'static str, Rect)>,
    pub widgets: Vec<Widget>,
    pub panel: Option<PanelView>,
    pub paints: Vec<Paint>,
}

/// What is under the mouse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hit {
    /// Nothing that takes a click. An open menu closes.
    Nothing,
    /// A part of the HUD without a function.
    Blocked,
    Button(Button),
    /// A line of the details panel with this action.
    Row(Action),
    /// An entry of the open radial menu.
    Entry(usize),
    /// A hex of the map.
    Map(Hex),
}

pub(crate) fn mouse_on(session: &Session, rect: &Rect) -> bool {
    session.pointer.is_some_and(|(x, y)| rect.has(x, y))
}

/// Draws a button with its name. `active` marks it, and a button that is not `enabled` is grey.
pub(crate) fn button(canvas: &mut Canvas, rect: Rect, label: &str, hot: bool, active: bool) {
    canvas.fill(rect, if hot { 'h' } else { 'd' }, 1.0);
    canvas.border(rect, if active || hot { 'B' } else { 'b' }, if active { 2 } else { 1 });
    let y = rect.y + (rect.h - canvas.row_h(LARGE)) / 2;
    canvas.centered(rect, y, LARGE, 'w', label);
}

/// A bar for HP: `value` of `max`.
fn bar(canvas: &mut Canvas, rect: Rect, value: u32, max: u32, key: char) {
    canvas.fill(rect, 'i', 1.0);
    let w = rect.w * value.min(max) as i32 / max.max(1) as i32;
    if value > 0 {
        canvas.fill(Rect { w: w.max(1), ..rect }, key, 1.0);
    }
}

/// `1 round`, `4 rounds`.
fn rounds(n: u32) -> String {
    format!("{n} round{}", if n == 1 { "" } else { "s" })
}

/// When the blight makes a squad unit an enemy: `blight: enemy in 4 rounds`, or `unstable: enemy in 2 rounds`. Empty
/// without the estimate.
fn turns_text(unit: &UnitView) -> String {
    let state = if unit.mutation.is_some_and(|m| m >= MUTATION_LIMIT) { "unstable" } else { "blight" };
    match unit.turns_in {
        Some(0) => format!("{state}: enemy this round"),
        Some(n) => format!("{state}: enemy in {}", rounds(n)),
        None => String::new(),
    }
}

/// Cuts `rows` to `max` rows with at most `cols` characters. Dots show that a part is missing.
pub(crate) fn shorten(rows: &mut Vec<(String, char)>, max: usize, cols: usize) {
    if rows.len() > max {
        rows.truncate(max);
        if let Some((text, _)) = rows.last_mut() {
            *text = text.chars().take(cols.saturating_sub(4)).collect::<String>() + " ...";
        }
    }
}

/// The place of the menu button in the top bar.
fn menu_button(session: &Session) -> Rect {
    let f = &session.frame;
    let w = f.px(64);
    let in_expedition = Rect { x: f.w - f.px(8) - w, y: f.px(5), w, h: f.px(26) };
    ship::areas_of(session).map_or(in_expedition, |areas| areas.menu_button)
}

/// The question before a restart.
fn restart_question(session: &Session) -> String {
    format!("Restart the campaign with seed {}? All progress is lost.", session.seed)
}

/// The open menu: its box and its buttons. `None` when it is closed.
fn system_menu(session: &Session) -> Option<(Rect, Vec<Widget>)> {
    let f = &session.ui_frame();
    let (gap, h) = (f.px(8), f.px(32));
    let widget = |rect, button| Widget { rect, button, tip: Vec::new() };
    match session.system {
        System::Closed => None,
        System::List => {
            let anchor = menu_button(session);
            let (w, box_h) = (f.px(136), 2 * h + 3 * gap);
            let rect = Rect { x: anchor.x + anchor.w - w, y: anchor.y + anchor.h + gap, w, h: box_h };
            let row = |i: i32| Rect { x: rect.x + gap, y: rect.y + gap + (h + gap) * i, w: w - 2 * gap, h };
            Some((rect, vec![widget(row(0), Button::Restart), widget(row(1), Button::Close)]))
        }
        System::Confirm => {
            let (w, box_h) = (f.px(460), f.px(110));
            let rect = Rect { x: (f.w - w) / 2, y: (f.h - box_h) / 2, w, h: box_h };
            let bw = (w - 3 * gap) / 2;
            let column = |i: i32| Rect { x: rect.x + gap + (bw + gap) * i, y: rect.y + box_h - gap - h, w: bw, h };
            Some((rect, vec![widget(column(0), Button::ConfirmRestart), widget(column(1), Button::CancelRestart)]))
        }
    }
}

/// What the HUD shows of the state before an action, for the playback of this action.
pub fn before_action(game: &Game) -> Before {
    let (view, infos) = (View::from_game(game), game.legal_actions());
    let legal = actions_of(&infos);
    let cards = view.active().map(UnitView::playable).unwrap_or_default();
    let problems = cards.into_iter().filter_map(|card| Some((card, problem_with(game, &legal, card)?))).collect();
    let warnings = warnings(game, &view);
    Before { view, infos, warnings, problems }
}

/// The warnings below the top bar: short texts. The details panel has the full texts.
fn warnings(game: &Game, view: &View) -> Vec<(String, char)> {
    let name = |id: u32| view.unit(id).map(|u| u.name.clone()).unwrap_or_default();
    let mut out = Vec::new();
    for w in game.blight_warnings() {
        let way = match w.arrival_round {
            None => ". No known way to the landing zone".to_string(),
            Some(n) if n >= w.turn_round => format!(". It can reach the landing zone only in round {n}"),
            Some(_) => String::new(),
        };
        out.push((format!("BLIGHT WARNING: {} turns into an enemy in round {}{way}.", name(w.unit), w.turn_round), 'C'));
    }
    for t in view.threats.iter().filter(|t| t.lethal) {
        if let (Some(target), Some(hit)) = (t.target, t.target_hit()) {
            out.push((format!("DANGER: {} attacks {}: {}% (lethal)", name(t.enemy), name(target), hit.chance), 'C'));
        }
    }
    if let Some(note) = game.open_turn_note() {
        // `OPEN TURN: Ada has 0 AP on a landing-zone hex. ...`: the first sentence.
        let first = note.split_once(". ").map_or(note.as_str(), |(first, _)| first);
        out.push((format!("{first}. Extract the unit, or end the turn."), 'B'));
    }
    if let Some(hint) = game.return_hint() {
        // `RETURN: nearest landing hex (1, -1); send one call: ...`: the rest is for the text mode.
        let first = hint.split(';').next().unwrap_or_default();
        out.push((format!("{first}. Go there and extract."), 'G'));
    }
    out
}

/// The terrain of a hex and its effect.
fn terrain_text(view: &View, hex: Hex, mined: bool) -> String {
    match view.terrain(hex) {
        None => "Not seen yet".to_string(),
        Some("scrub") if mined => format!("Mined rock: cover, {COVER_SCRUB} to hit a unit on it"),
        Some("scrub") => format!("Scrub: cover, {COVER_SCRUB} to hit a unit on it"),
        Some("rock") => "Rock: blocks the way and the sight. A unit next to it can mine it".to_string(),
        Some("ridge") => format!("Ridge: high ground, {HEIGHT_BONUS:+} to hit units below. A unit must climb it"),
        Some(_) => "Plain: no effect".to_string(),
    }
}

/// The tooltip of the hex under the mouse: `hex_tip`, and the text of a `go` into unseen ground.
fn hover_tip(session: &Session, view: &View, hex: Hex) -> Vec<(String, char)> {
    let mut out = hex_tip(session, view, hex);
    // While a card waits for a target, a click does not walk.
    let game = session.campaign.expedition().filter(|_| session.pending.is_none());
    out.extend(game.and_then(|game| radial::unseen_go_text(game, view, hex)).map(|text| (text, 'T')));
    out
}

/// The tooltip of a hex: the terrain, the content and the unit with its values. For an enemy also its next attack.
pub fn hex_tip(session: &Session, view: &View, hex: Hex) -> Vec<(String, char)> {
    let mined = session.known_rocks.contains(&hex);
    let mut out = vec![(format!("{hex}  {}", terrain_text(view, hex, mined)), 'w')];
    if view.is_landing(hex) {
        out.push(("Landing zone: squad units extract here".to_string(), 'w'));
    }
    if let Some(w) = view.wrecks.iter().find(|w| w.pos == hex) {
        let text = if w.salvaged { "Wreck: salvaged".to_string() } else { format!("Wreck: salvage gives 2 cards {}", w.content.name()) };
        out.push((text, 'B'));
    }
    if let Some(c) = view.caches.iter().find(|c| c.pos == hex) {
        let text = if c.searched { "Supply cache: searched".to_string() } else { format!("Supply cache: {}", c.content) };
        out.push((text, 'B'));
    }
    if let Some(p) = view.pods.iter().find(|p| p.pos == hex) {
        let text = if p.absorbed { "Blight pod: empty" } else { "Blight pod: full. A unit on it can absorb it" };
        out.push((text.to_string(), 'P'));
    }
    if view.traps.iter().any(|t| t.pos == hex) {
        out.push(("Steam trap: snaps when an enemy comes next to it".to_string(), 'B'));
    }
    out.extend(view.track_text(hex).map(|text| (text, 'H')));
    if let Some(u) = view.unit_at(hex) {
        let key = if u.is_squad() { 'T' } else { 'C' };
        out.push((format!("{}  HP {}/{}  AP {}", u.label(), u.hp, u.max_hp, u.ap_text()), key));
        out.push((format!("damage {}, range {}, speed {}", u.damage, u.range, u.speed), 'w'));
        let state = [u.mech_text(), u.statuses.join(", "), u.perks_text()];
        let state: Vec<String> = state.into_iter().filter(|s| !s.is_empty()).collect();
        if !state.is_empty() {
            out.push((state.join(", "), 's'));
        }
        if let Some(m) = u.mutation {
            out.push((format!("mutation {m}/{}  {}", view.blight.limit, turns_text(u)), 'P'));
        }
        if let Some(t) = view.threats.iter().find(|t| t.enemy == u.id) {
            let text = threat_text(view, t);
            out.push((format!("Next turn{}", text.replacen(" ->", ": attacks", 1)), 'C'));
        }
    }
    out
}

/// True when the active unit can play `card` now.
fn can_play(legal: &[Action], card: Card) -> bool {
    legal.iter().any(|a| match a {
        Action::Play { card: c, .. } => *c == card,
        Action::PlaceTrap { .. } => card == Card::Trap,
        Action::Leap { .. } => card == Card::Leap,
        _ => false,
    })
}

/// Why the active unit cannot play `card` now, for example `Not now: no target.` The tooltip of the grey card and the
/// message after a click on it have the same words. `None` for a card that works.
pub fn card_problem(game: &Game, card: Card) -> Option<String> {
    problem_with(game, &legal_actions(game), card)
}

fn problem_with(game: &Game, legal: &[Action], card: Card) -> Option<String> {
    if can_play(legal, card) {
        return None;
    }
    let why = if game.active_ap().is_some_and(|(ap, _)| ap < card.ap_cost()) {
        "not enough AP".to_string()
    } else if card.needs_target() || card.needs_hex() {
        "no target".to_string()
    } else {
        game.why_not(&Action::Play { card, target: None }).unwrap_or_else(|| "not legal".to_string())
    };
    Some(format!("Not now: {why}."))
}

/// The tooltip of a card button: the rules text, and `problem`, the reason why the card does not work now.
fn card_tip(infos: &[ActionInfo], card: Card, problem: Option<String>) -> Vec<(String, char)> {
    let rules = card.rules_text();
    let text = rules.split_once(" AP): ").map_or(rules.as_str(), |(_, rest)| rest);
    let mut out = vec![(format!("{} ({} AP): {text}", card.name(), card.ap_cost()), 'w')];
    if let Some(why) = problem {
        out.push((why, 'C'));
        return out;
    }
    let action = Action::Play { card, target: None }.to_string();
    let warning = infos.iter().find(|i| i.action == action).and_then(|i| i.warning.as_ref());
    out.extend(warning.map(|w| (format!("! {w}"), 'C')));
    if card.needs_target() || card.needs_hex() {
        out.push(("Click the card, then a marked target.".to_string(), 'T'));
    }
    out
}

/// Draws the open panel in `rect` with the rows that it shows now. The ship uses it for its log.
pub(crate) fn panel_box(canvas: &mut Canvas, session: &Session, kind: Panel, rect: Rect) -> PanelView {
    let f = canvas.frame;
    canvas.boxed(rect, 'b');
    let head = f.px(24);
    let title = match kind {
        Panel::Log => "LOG",
        Panel::Details => "DETAILS",
    };
    canvas.text(rect.x + f.px(10), rect.y + f.px(6), LARGE, 'B', title);
    let hint = "scroll with the mouse wheel";
    canvas.text(rect.x + rect.w - f.px(10) - canvas.text_w(hint, SMALL), rect.y + f.px(7), SMALL, 's', hint);
    let area = TextArea::panel(&f, Rect { y: rect.y + head, h: rect.h - head, ..rect });
    let rows = match kind {
        Panel::Log => log_rows(session, &area),
        Panel::Details => panel_rows(session, &area),
    };
    let scroll_max = rows.len().saturating_sub(area.max_rows());
    let scroll = session.scroll.min(scroll_max);
    // The log starts at the newest event, the details start at the top.
    let first = if kind == Panel::Log { scroll_max - scroll } else { scroll };
    let total = rows.len();
    let rows: Vec<Line> = rows.into_iter().skip(first).take(area.max_rows()).collect();
    for (i, l) in rows.iter().enumerate() {
        let (x, y) = area.row_pos(i);
        if l.click.is_some() {
            canvas.fill(Rect { x: rect.x + f.px(4), y, w: rect.w - f.px(12), h: area.row_h }, 'd', 1.0);
        }
        canvas.text(x, y, area.font_size / f.sf, style_key(l.style), l.text.clone());
    }
    if scroll_max > 0 {
        let track = Rect { x: rect.x + rect.w - f.px(6), y: area.y + f.px(4), w: f.px(4), h: area.h - f.px(8) };
        let h = (track.h * area.max_rows() as i32 / total as i32).max(f.px(16));
        let y = track.y + (track.h - h) * first as i32 / scroll_max as i32;
        canvas.fill(track, 'i', 1.0);
        canvas.fill(Rect { y, h, ..track }, 'b', 1.0);
    }
    PanelView { rect, area, rows, scroll_max }
}

struct Builder<'a> {
    session: &'a Session,
    game: &'a Game,
    view: View,
    /// The legal actions, and the same list with the texts of the core.
    legal: Vec<Action>,
    infos: Vec<ActionInfo>,
    canvas: Canvas,
    parts: Vec<(&'static str, Rect)>,
    widgets: Vec<Widget>,
}

impl Builder<'_> {
    /// True for a button under the mouse. An open menu takes the mouse first.
    fn hot(&self, rect: &Rect) -> bool {
        let s = self.session;
        let covered = s.menu.is_some() || s.system != System::Closed || s.help || s.playback.is_some();
        !covered && mouse_on(s, rect)
    }

    /// Why `card` does not work now. During a playback: why it did not work before the action.
    fn problem(&self, card: Card) -> Option<String> {
        match &self.session.playback {
            Some(p) => p.before.problems.iter().find(|(c, _)| *c == card).map(|(_, why)| why.clone()),
            None => problem_with(self.game, &self.legal, card),
        }
    }

    fn widget(&mut self, rect: Rect, button: Button, tip: Vec<(String, char)>) {
        self.widgets.push(Widget { rect, button, tip });
    }

    fn top_bar(&mut self) {
        let f = self.session.frame;
        let bar = f.top_bar();
        self.parts.push(("top bar", bar));
        self.canvas.fill(bar, 'k', 1.0);
        // The turn order: the sprites of the units in sight, `?` for the others.
        let (size, step) = (f.px(28), f.px(31));
        let mut x = f.px(8);
        for id in self.view.turn_order.clone() {
            let rect = Rect { x, y: f.px(4), w: size, h: size };
            self.canvas.fill(rect, 'i', 0.6);
            match id.and_then(|id| self.view.unit(id)).cloned() {
                Some(u) => {
                    self.canvas.sprite(rect, u.sprite_id());
                    if u.active {
                        self.canvas.border(rect, 'B', 2);
                    } else if !u.is_squad() {
                        self.canvas.border(rect, 'r', 1);
                    }
                    let tip = format!("{}: speed {}. Click to show it on the map.", u.label(), u.speed);
                    self.widget(rect, Button::Unit(u.id), vec![(tip, 'w')]);
                }
                None => {
                    let y = rect.y + (size - self.canvas.row_h(LARGE)) / 2;
                    self.canvas.centered(rect, y, LARGE, 's', "?");
                }
            }
            x += step;
        }
        let y = f.px(10);
        let round = format!("Round {}", self.view.round);
        self.canvas.text(x + f.px(4), y, LARGE, 'B', round.clone());
        x += self.canvas.text_w(&round, LARGE) + f.px(16);

        let menu = menu_button(self.session);
        let hot = self.hot(&menu);
        button(&mut self.canvas, menu, "Menu", hot, self.session.system != System::Closed);
        self.widget(menu, Button::Menu, vec![("Restart the campaign".to_string(), 'w')]);
        let blight = format!("Blight {}/{}", self.view.blight.level, self.view.blight.limit);
        let help = Rect { x: menu.x - f.px(6) - menu.w, ..menu };
        let hot = self.hot(&help);
        button(&mut self.canvas, help, "Help", hot, false);
        self.widget(help, Button::Help, vec![("The rules and the mouse control".to_string(), 'w')]);
        let blight_x = help.x - f.px(12) - self.canvas.text_w(&blight, LARGE);
        self.canvas.text(blight_x, y, LARGE, 'P', blight);

        // The goal has the space between: one or two rows.
        let goal = goal_text(&self.view).replacen("goal: destroy", "Goal: destroy", 1).replace("at L to win", "at the landing zone to win");
        let w = blight_x - f.px(12) - x;
        let size = if wrap(&goal, cols(&f, w, NORMAL)).len() <= 2 { NORMAL } else { 9.5 };
        let mut rows = wrapped(&f, w, size, &[(goal, 'w')]);
        rows.truncate(2);
        let h = self.canvas.row_h(size) * rows.len() as i32;
        self.canvas.rows(x, (bar.h - h) / 2, size, rows);
    }

    /// The cards of the squad units, then the mutation offer of one unit: the unit that the player selected
    /// (`Session::offer_unit`), else the active unit, else the first other unit with an offer.
    fn left_column(&mut self) {
        let f = self.session.frame;
        let column = f.left_column();
        let (gap, h) = (f.px(6), f.px(72));
        let mut y = column.y;
        for u in self.view.units.clone().into_iter().filter(UnitView::is_squad) {
            let rect = Rect { x: column.x, y, w: column.w, h };
            y += h + gap;
            self.parts.push(("unit card", rect));
            let hot = self.hot(&rect);
            self.canvas.fill(rect, if hot { 'd' } else { 'k' }, 0.95);
            self.canvas.border(rect, if u.active { 'B' } else { 'i' }, if u.active { 2 } else { 1 });
            let size = f.px(44);
            self.canvas.sprite(Rect { x: rect.x + f.px(6), y: rect.y + f.px(6), w: size, h: size }, u.sprite_id());
            let (x, row) = (rect.x + f.px(56), f.px(16));
            let top = rect.y + f.px(5);
            self.canvas.text(x, top, LARGE, 'w', u.label());
            if u.has_offer() {
                self.canvas.text(rect.x + rect.w - f.px(6) - self.canvas.text_w("+ BONUS", SMALL), top, SMALL, 'G', "+ BONUS");
            }
            let hp = Rect { x, y: top + row + f.px(4), w: f.px(80), h: f.px(8) };
            bar(&mut self.canvas, hp, u.hp, u.max_hp, 'G');
            self.canvas.text(hp.x + hp.w + f.px(6), top + row, NORMAL, 'w', format!("{}/{} HP", u.hp, u.max_hp));
            let mutation = u.mutation.map(|m| format!("  mut {m}/{}", self.view.blight.limit)).unwrap_or_default();
            self.canvas.text(x, top + 2 * row, NORMAL, 'w', format!("AP {}{mutation}", u.ap_text()));
            let danger = u.turns_in.is_some_and(|n| n <= 3);
            // Below the sprite, so that the text has the full width of the card.
            self.canvas.text(rect.x + f.px(6), top + 3 * row, NORMAL, if danger { 'C' } else { 's' }, turns_text(&u));
            let mut tip = vec![(format!("Click to show {} at {} on the map.", u.name, u.pos), 'w')];
            if u.has_offer() {
                tip.push((format!("The click also shows the bonuses that {} can choose now.", u.name), 'G'));
            }
            if let Some(n) = u.turns_in {
                let when = if n == 0 { "in this round".to_string() } else { format!("in {}", rounds(n)) };
                let text = format!("The blight turns {} into an enemy {when}. Each kill and each pod makes this time shorter.", u.name);
                tip.push((text, 'P'));
            }
            self.widget(rect, Button::Unit(u.id), tip);
        }

        let active = self.view.active_unit.unwrap_or_default();
        let Some((id, offer)) = offers(&self.legal, active, self.session.offer_unit).into_iter().next() else { return };
        let Some(unit) = self.view.unit(id) else { return };
        let title = format!("{}: choose a bonus", unit.name);
        let head = Rect { x: column.x, y, w: column.w, h: f.px(20) };
        self.parts.push(("offer title", head));
        self.canvas.fill(head, 'k', 0.95);
        self.canvas.text(head.x + f.px(6), head.y + f.px(3), NORMAL, 'G', title);
        y += head.h + f.px(4);
        for action in offer {
            let Some(info) = self.infos.iter().find(|i| i.action == action.to_string()) else { continue };
            // `Choose the bonus Thick Hide for Brask [2]: +4 max HP ...`: the title has the unit, so only the name of
            // the bonus shows, then the full effect.
            let (name, effect) = (radial::label(&action), info.description.split_once(": ").map_or("", |(_, effect)| effect));
            let rows = wrapped(&f, column.w - f.px(14), SMALL, &[(effect.to_string(), 'w')]);
            let h = f.px(22) + self.canvas.row_h(SMALL) * rows.len() as i32 + f.px(4);
            let rect = Rect { x: column.x, y, w: column.w, h };
            y += h + f.px(5);
            self.parts.push(("offer", rect));
            let hot = self.hot(&rect);
            self.canvas.fill(rect, if hot { 'h' } else { 'd' }, 1.0);
            self.canvas.border(rect, 'G', 1);
            self.canvas.text(rect.x + f.px(7), rect.y + f.px(4), LARGE, 'G', name);
            self.canvas.rows(rect.x + f.px(7), rect.y + f.px(22), SMALL, rows);
            self.widget(rect, Button::Bonus(action), Vec::new());
        }
    }

    fn bottom_bar(&mut self) {
        let f = self.session.frame;
        let area = f.bottom_bar();
        self.parts.push(("bottom bar", area));
        self.canvas.fill(area, 'k', 1.0);
        // During a playback the active unit can be gone already.
        let before = self.session.playback.as_ref().and_then(|p| p.before.view.active());
        let Some(u) = self.view.active().or(before).cloned() else { return };
        // The active unit.
        let size = f.px(56);
        let sprite = Rect { x: f.px(8), y: area.y + (area.h - size) / 2, w: size, h: size };
        self.canvas.sprite(sprite, u.sprite_id());
        let (x, y) = (sprite.x + size + f.px(8), area.y + f.px(5));
        self.canvas.text(x, y, LARGE, 'B', u.label());
        let state: Vec<String> = [u.mech_text(), u.statuses.join(", ")].into_iter().filter(|s| !s.is_empty()).collect();
        self.canvas.text(x, y + f.px(17), SMALL, 's', state.join(", "));
        let hp = Rect { x, y: y + f.px(37), w: f.px(90), h: f.px(8) };
        bar(&mut self.canvas, hp, u.hp, u.max_hp, 'G');
        self.canvas.text(hp.x + hp.w + f.px(6), y + f.px(33), NORMAL, 'w', format!("HP {}/{}", u.hp, u.max_hp));
        for i in 0..u.max_ap.max(u.ap) as i32 {
            let pip = Rect { x: x + f.px(16) * i, y: y + f.px(52), w: f.px(12), h: f.px(12) };
            self.canvas.fill(pip, if i < u.ap as i32 { 'B' } else { 'i' }, 1.0);
        }
        self.canvas.text(hp.x + hp.w + f.px(6), y + f.px(51), NORMAL, 'w', format!("AP {}/{}", u.ap, u.max_ap));

        // The buttons at the right border.
        let (gap, bw, bh) = (f.px(6), f.px(86), f.px(46));
        let by = area.y + (area.h - bh) / 2;
        let end_x = f.w - f.px(8) - 3 * bw - 2 * gap;
        let info = self.infos.iter().find(|i| i.action == Action::EndTurn.to_string());
        let mut end_tip: Vec<(String, char)> = info.iter().map(|i| (detail_text(i), 'w')).collect();
        end_tip.extend(info.and_then(|i| i.warning.as_ref()).map(|w| (format!("! {w}"), 'C')));
        let panel = self.session.panel;
        for (i, (label, what, active, tip)) in [
            ("End turn", Button::EndTurn, false, end_tip),
            ("Log", Button::Log, panel == Some(Panel::Log), vec![("All events of this expedition".to_string(), 'w')]),
            ("Details", Button::Details, panel == Some(Panel::Details), vec![("The full state as text".to_string(), 'w')]),
        ]
        .into_iter()
        .enumerate()
        {
            let rect = Rect { x: end_x + (bw + gap) * i as i32, y: by, w: bw, h: bh };
            let hot = self.hot(&rect);
            button(&mut self.canvas, rect, label, hot, active);
            self.widget(rect, what, tip);
        }

        // The cards of the hand, then the one-use items.
        let cards = u.playable();
        let (cards_x, space) = (x + f.px(176), end_x - f.px(12) - x - f.px(176));
        let count = cards.len().max(1) as i32;
        let cw = f.px(112).min((space - gap * (count - 1)) / count);
        let ch = f.px(56);
        let waits = self.session.pending.and_then(|card| cards.iter().position(|c| *c == card));
        for (i, card) in cards.into_iter().enumerate() {
            let rect = Rect { x: cards_x + (cw + gap) * i as i32, y: area.y + (area.h - ch) / 2, w: cw, h: ch };
            let problem = self.problem(card);
            let playable = problem.is_none();
            let (hot, waits) = (self.hot(&rect), waits == Some(i));
            self.canvas.fill(rect, if hot { 'h' } else { 'd' }, if playable { 1.0 } else { 0.5 });
            let border = if waits { 'w' } else if playable { 'B' } else { 'i' };
            self.canvas.border(rect, border, if waits { 3 } else { 1 });
            let key = if playable { 'w' } else { 's' };
            let uses = u.items.iter().find(|item| item.item == card).map(|item| format!(" x{}", item.uses));
            self.canvas.centered(rect, rect.y + f.px(10), LARGE, key, &format!("{}{}", card.name(), uses.unwrap_or_default()));
            let cost = format!("{} AP", card.ap_cost());
            self.canvas.centered(rect, rect.y + f.px(30), SMALL, if playable { 'B' } else { 's' }, &cost);
            let tip = card_tip(&self.infos, card, problem);
            self.widget(rect, Button::Card(i), tip);
        }
    }

    /// A box with rows of text. Returns its height.
    fn message_box(&mut self, name: &'static str, rect: Rect, border: char, rows: Vec<(String, char)>) {
        let pad = self.session.frame.px(6);
        self.parts.push((name, rect));
        self.canvas.boxed(rect, border);
        self.canvas.rows(rect.x + pad, rect.y + pad, NORMAL, rows);
    }

    /// The warnings, the open panel, and the last events with the note, from top to bottom.
    fn right_column(&mut self) -> Option<PanelView> {
        let (session, f) = (self.session, self.session.frame);
        let column = f.right_column(session.panel.is_some());
        let (pad, gap, row) = (f.px(6), f.px(6), row_h(&f, NORMAL));
        let text_w = column.w - 2 * pad;
        // Warnings and events never need more than the space that the panel does not need.
        let reserve = if session.panel.is_some() { f.px(PANEL_MIN_H) + 2 * gap } else { gap };
        let mut free = ((column.h - reserve - 4 * pad) / row).max(2) as usize;

        let mut top = column.y;
        let texts = match &session.playback {
            Some(p) => p.before.warnings.clone(),
            None => warnings(self.game, &self.view),
        };
        let mut rows = wrapped(&f, text_w, NORMAL, &texts);
        if !rows.is_empty() {
            let most = free * 2 / 3;
            if rows.len() > most {
                rows.truncate(most.saturating_sub(1));
                rows.push(("... more in Details".to_string(), 'C'));
            }
            free -= rows.len();
            let h = row * rows.len() as i32 + 2 * pad;
            self.message_box("warnings", Rect { y: top, h, ..column }, 'C', rows);
            top += h + gap;
        }

        let mut bottom = column.y + column.h;
        let rows = self.toasts(text_w, free.min(TOAST_ROWS));
        if !rows.is_empty() {
            let h = row * rows.len() as i32 + 2 * pad;
            bottom -= h;
            self.message_box("last events", Rect { y: bottom, h, ..column }, 'b', rows);
            bottom -= gap;
        }

        let kind = session.panel?;
        let rect = Rect { y: top, h: bottom - top, ..column };
        self.parts.push(("panel", rect));
        Some(panel_box(&mut self.canvas, session, kind, rect))
    }

    /// The rows of the last events (not with the open log) and of the note of the session, at most `max` rows with the
    /// width `w`. The note comes first, then the newest events that fit completely.
    fn toasts(&self, w: i32, max: usize) -> Vec<(String, char)> {
        let f = self.session.frame;
        // The events of an action show after its playback.
        let shown = self.session.toast_shown() && self.session.playback.is_none();
        let mut texts: Vec<(String, char)> = Vec::new();
        texts.extend(self.session.note.iter().filter(|_| shown).map(|text| (format!("> {text}"), 'B')));
        texts.extend(self.session.pending.map(|card| (crate::input::target_prompt(card), 'w')));
        let mut out = wrapped(&f, w, NORMAL, &texts);
        shorten(&mut out, max, cols(&f, w, NORMAL));
        if !shown || self.session.panel == Some(Panel::Log) {
            return out;
        }
        let squad = squad_names(self.session);
        for e in self.game.events().iter().rev().take(TOAST_EVENTS) {
            let mut rows = wrapped(&f, w, NORMAL, &[(e.text.clone(), style_key(event_style(&e.text, &squad)))]);
            // Only the newest event can be cut, when it alone is too long.
            if out.is_empty() {
                shorten(&mut rows, max, cols(&f, w, NORMAL));
            }
            if out.len() + rows.len() > max {
                break;
            }
            rows.append(&mut out);
            out = rows;
        }
        out
    }

    /// The tip of the first expedition with its two buttons, on a free place between the other parts. It hides no squad
    /// unit, and no enemy when this is possible. An open radial menu hides it.
    fn tip(&mut self) {
        let Some(tip) = self.session.tips.now().filter(|_| self.session.menu.is_none()) else { return };
        let f = self.session.frame;
        let (pad, bh, w) = (f.px(8), f.px(26), f.px(300));
        let rows = wrapped(&f, w - 2 * pad, NORMAL, &[(tip.text(), 'w')]);
        let text_h = self.canvas.row_h(NORMAL) * rows.len() as i32;
        let h = text_h + bh + 3 * pad;
        let layout = self.session.map_layout();
        let units = |squad: bool| self.view.units.iter().filter(move |u| u.is_squad() == squad).map(|u| layout.sprite_box(u.pos));
        let taken: Vec<Rect> = self.parts.iter().map(|(_, r)| r.grown(f.px(4))).chain(units(true)).collect();
        let foes: Vec<Rect> = units(false).collect();
        let clear = f.clear_area(self.session.panel.is_some());
        let place = |area: Rect| tips::place((w, h), area.grown(-f.px(6)), &taken, &foes, f.px(8));
        let Some(rect) = place(clear).or_else(|| place(f.middle())) else { return };
        self.parts.push(("tip", rect));
        self.canvas.boxed(rect, 'B');
        self.canvas.rows(rect.x + pad, rect.y + pad, NORMAL, rows);
        let y = rect.y + rect.h - pad - bh;
        let (ok_w, stop_w) = (f.px(70), f.px(120));
        let ok = Rect { x: rect.x + pad, y, w: ok_w, h: bh };
        let stop = Rect { x: rect.x + rect.w - pad - stop_w, w: stop_w, ..ok };
        for (rect, label, what) in [(ok, "OK", Button::TipOk), (stop, "No more tips", Button::NoTips)] {
            let hot = self.hot(&rect);
            button(&mut self.canvas, rect, label, hot, false);
            self.widget(rect, what, Vec::new());
        }
    }

    /// True when the player sees the middle of `hex`: it is between the bars, and no part of the HUD is on it. The
    /// messages that show only for a short time do not count.
    fn shows(&self, hex: Hex) -> bool {
        let (x, y) = self.session.map_layout().hex_center(hex);
        let (x, y) = (x as f32, y as f32);
        let hides = |(name, r): &(&str, Rect)| *name != "last events" && r.has(x, y);
        self.session.frame.middle().has(x, y) && !self.parts.iter().any(hides)
    }

    /// An arrow at the window edge for each enemy in sight that the window does not show. It needs the places of all
    /// other parts, because it takes the nearest free place.
    fn arrows(&mut self) {
        let f = self.session.frame;
        let (w, h) = (f.px(ARROW_SIZE.0), f.px(ARROW_SIZE.1));
        let hidden: Vec<UnitView> = self.view.units.iter().filter(|u| !u.is_squad() && !self.shows(u.pos)).cloned().collect();
        if hidden.is_empty() {
            return;
        }
        // The places for the top-left corner: along the window edge, and along the edge of the space between the parts.
        let mut places: Vec<(i32, i32)> = Vec::new();
        for area in [f.middle(), f.clear_area(self.session.panel.is_some())] {
            let r = area.grown(-f.px(4));
            let (right, bottom, step) = (r.x + r.w - w, r.y + r.h - h, f.px(6).max(1) as usize);
            places.extend((r.x..=right).step_by(step).flat_map(|x| [(x, r.y), (x, bottom)]));
            places.extend((r.y..=bottom).step_by(step).flat_map(|y| [(r.x, y), (right, y)]));
        }
        let m = f.middle();
        let (cx, cy) = (m.x + m.w / 2, m.y + m.h / 2);
        for u in hidden {
            let (tx, ty) = self.session.map_layout().hex_center(u.pos);
            // Where the line from the middle of the window to the enemy crosses the window edge.
            let (dx, dy) = ((tx - cx) as f32, (ty - cy) as f32);
            let part = |d: f32, half: i32| if d == 0.0 { 1.0 } else { half as f32 / d.abs() };
            let k = part(dx, m.w / 2).min(part(dy, m.h / 2)).min(1.0);
            let (ex, ey) = (cx + (dx * k) as i32, cy + (dy * k) as i32);
            let far = |(x, y): &(i32, i32)| (x + w / 2 - ex).pow(2) + (y + h / 2 - ey).pow(2);
            let free = |(x, y): &&(i32, i32)| {
                let r = Rect { x: *x, y: *y, w, h }.grown(f.px(2));
                !self.parts.iter().any(|(_, p)| p.overlaps(&r))
            };
            let Some(&(x, y)) = places.iter().filter(free).min_by_key(|p| far(p)) else { continue };
            let rect = Rect { x, y, w, h };
            self.parts.push(("arrow", rect));
            let hot = self.hot(&rect);
            self.canvas.fill(rect, if hot { 'h' } else { 'k' }, 0.95);
            self.canvas.border(rect, 'r', if hot { 2 } else { 1 });
            let size = f.px(22);
            self.canvas.sprite(Rect { x: x + f.px(3), y: y + (h - size) / 2, w: size, h: size }, u.sprite_id());
            let angle = ((ty - y - h / 2) as f32).atan2((tx - x - w / 2) as f32);
            self.canvas.arrow(Rect { x: x + f.px(27), y: y + (h - f.px(20)) / 2, w: f.px(20), h: f.px(20) }, angle, 'C');
            let tip = format!("{} is out of the view. Click to show it on the map.", u.label());
            self.widget(rect, Button::Arrow(u.id), vec![(tip, 'w')]);
        }
    }
}

/// The HUD of the running expedition, or else the ship, the market or the result view.
pub fn build(session: &Session) -> Hud {
    let Some(game) = session.campaign.expedition() else {
        return ship::build(session).expect("the ship has its screens when there is no expedition");
    };
    let canvas = Canvas::new(session.frame);
    // During a playback the HUD stays as it was before the action. Only the places and the HP of the units change.
    let (view, infos) = match &session.playback {
        Some(p) => (p.view(), p.before.infos.clone()),
        None => (View::from_game(game), game.legal_actions()),
    };
    let legal = actions_of(&infos);
    let mut b = Builder { session, game, view, legal, infos, canvas, parts: Vec::new(), widgets: Vec::new() };
    b.top_bar();
    b.left_column();
    b.bottom_bar();
    let panel = b.right_column();
    b.tip();
    b.arrows();
    Hud { parts: b.parts, widgets: b.widgets, panel, paints: b.canvas.paints }
}

/// The open radial menu, the place that its ring goes around, and the area for its entries. The menu belongs to a hex
/// of the map or to a tile of the ship.
fn menu_place(session: &Session) -> Option<(radial::Menu, Rect, Rect)> {
    let f = session.ui_frame();
    if let Some(game) = session.campaign.expedition() {
        let hex = session.menu?;
        let menu = radial::menu(game, &View::from_game(game), hex);
        return Some((menu, session.map_layout().sprite_box(hex), f.middle()));
    }
    let tile = session.tile_menu?;
    let (areas, menu) = (ship::areas_of(session)?, ship::tile_menu(&session.campaign, tile)?);
    let title = menu.title_box(&f, areas.place(tile)?);
    let below = Rect { y: areas.top_bar.h, h: f.h - areas.top_bar.h, ..f.rect() };
    Some((menu, title, below.grown(-f.px(4))))
}

/// The open radial menu with the places of its entries.
pub(crate) fn open_menu(session: &Session) -> Option<(radial::Menu, radial::Ring)> {
    let (menu, middle, area) = menu_place(session)?;
    let ring = menu.ring(&session.ui_frame(), middle, area);
    Some((menu, ring))
}

/// True when the point `(x, y)` (pixels) is on the map of an expedition or on the free space around it: not on a part
/// of the HUD and not on an entry of the radial menu. There the mouse moves the map and changes its scale.
pub fn on_map(session: &Session, x: f32, y: f32) -> bool {
    if session.help || session.campaign.expedition().is_none() || open_menu(session).is_some_and(|(_, ring)| ring.entry_at(x, y).is_some()) {
        return false;
    }
    !build(session).parts.iter().any(|(_, r)| r.has(x, y))
}

/// What is at the point `(x, y)`, in pixels. An open menu takes the mouse first, then the HUD, then the map.
pub fn hit(session: &Session, x: f32, y: f32) -> Hit {
    if session.help {
        return help::hit(session, x, y);
    }
    if let Some((rect, widgets)) = system_menu(session) {
        let widget = widgets.into_iter().find(|w| w.rect.has(x, y));
        return widget.map_or(if rect.has(x, y) { Hit::Blocked } else { Hit::Nothing }, |w| Hit::Button(w.button));
    }
    if let Some((_, ring)) = open_menu(session) {
        return ring.entry_at(x, y).map_or(Hit::Nothing, Hit::Entry);
    }
    let hud = build(session);
    if let Some(w) = hud.widgets.into_iter().find(|w| w.rect.has(x, y)) {
        return Hit::Button(w.button);
    }
    let row = hud.panel.and_then(|p| p.area.row_at(x, y).and_then(|i| p.rows.into_iter().nth(i)));
    if let Some(action) = row.and_then(|l| l.click) {
        return Hit::Row(action);
    }
    if hud.parts.iter().any(|(_, r)| r.has(x, y)) {
        return Hit::Blocked;
    }
    if session.campaign.expedition().is_none() {
        return Hit::Nothing;
    }
    let hex = session.map_layout().pixel_to_hex(x, y);
    if Session::on_map(hex) { Hit::Map(hex) } else { Hit::Nothing }
}

/// A tooltip next to `anchor`.
fn tooltip(canvas: &mut Canvas, anchor: Rect, tip: &[(String, char)]) {
    if tip.is_empty() {
        return;
    }
    let f = canvas.frame;
    let pad = f.px(7);
    let rows = wrapped(&f, f.px(340), NORMAL, tip);
    let w = rows.iter().map(|(text, _)| canvas.text_w(text, NORMAL)).max().unwrap_or(0) + 2 * pad;
    let h = canvas.row_h(NORMAL) * rows.len() as i32 + 2 * pad;
    let rect = place_near(anchor, (w, h), f.px(6), f.rect());
    canvas.boxed(rect, 's');
    canvas.rows(rect.x + pad, rect.y + pad, NORMAL, rows);
}

/// Everything above the map, or the whole screen of the ship: the HUD or the tiles, the marked unit, the tooltip, the
/// radial menu, the menu for the restart and the help screen.
pub fn overlay(session: &Session) -> Vec<Paint> {
    let mut canvas = Canvas::new(session.ui_frame());
    let hud = build(session);
    let layout = session.map_layout();
    let view = session.campaign.expedition().map(View::from_game);
    if let Some(u) = view.as_ref().and_then(|v| v.unit(session.focus?)) {
        let hex = layout.sprite_box(u.pos);
        canvas.border(hex.grown(session.frame.px(4)), 'w', 3);
        canvas.border(hex.grown(session.frame.px(14)), 'B', 2);
    }
    if session.screen() == Screen::Result {
        canvas.paints.extend(ship::background(session));
    }
    canvas.paints.extend(hud.paints);
    if let Some((menu, middle, area)) = menu_place(session) {
        let hovered = match session.hit {
            Hit::Entry(i) => Some(i),
            _ => None,
        };
        if view.is_none() {
            // The tiles are behind the menu.
            canvas.fill(session.frame.rect(), 'k', 0.65);
        }
        radial::paint(&mut canvas, &menu, middle, area, hovered);
    } else if session.system == System::Closed {
        match (&session.hit, &view) {
            (Hit::Map(hex), Some(view)) => tooltip(&mut canvas, layout.sprite_box(*hex), &hover_tip(session, view, *hex)),
            (Hit::Button(b), _) => {
                if let Some(w) = hud.widgets.iter().find(|w| w.button == *b && mouse_on(session, &w.rect)) {
                    tooltip(&mut canvas, w.rect, &w.tip);
                }
            }
            _ => {}
        }
    }
    if let Some((rect, widgets)) = system_menu(session) {
        if session.system == System::Confirm {
            canvas.fill(session.frame.rect(), 'k', 0.5);
        }
        canvas.boxed(rect, 'B');
        if session.system == System::Confirm {
            let f = canvas.frame;
            let rows = wrapped(&f, rect.w - f.px(24), LARGE, &[(restart_question(session), 'w')]);
            canvas.rows(rect.x + f.px(12), rect.y + f.px(14), LARGE, rows);
        }
        for w in widgets {
            let label = match w.button {
                Button::Close => "Close",
                Button::CancelRestart => "Cancel",
                _ => "Restart",
            };
            button(&mut canvas, w.rect, label, mouse_on(session, &w.rect), false);
        }
    }
    if session.help {
        canvas.paints.extend(help::build(session).canvas.paints);
    }
    canvas.paints
}

#[cfg(test)]
#[path = "hud_tests.rs"]
pub(crate) mod tests;
