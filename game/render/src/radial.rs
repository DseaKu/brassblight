//! The radial menu of a hex: all actions that the active unit can do now for this hex, in a ring around it. The
//! entries come from the legal actions of the core, `go` from `Game::go_preview` and `march` from `Game::why_not`. No
//! game rules here.
//! The tiles of the ship use the same ring; `ship::tile_menu` makes their entries.

use crate::frame::Frame;
use crate::input::hex_of;
use crate::layout::Rect;
use crate::paint::{Canvas, LARGE, NORMAL, SMALL, place_near, row_h, wrapped};
use crate::ship::not_now;
use crate::view::{View, legal_actions};
use brassblight_core::game::MARCH_ROUNDS;
use brassblight_core::{Action, ActionInfo, Game, GoPreview, Hex, ShipAction};
use std::fmt;

/// The size of one entry, in points.
pub const ENTRY_W: i32 = 124;
pub const ENTRY_H: i32 = 38;
/// The height of the entries in a menu with a warning: they have a third row.
pub const TALL_H: i32 = 52;
/// The width of the entries in a menu of the ship: their costs can name two materials.
pub const SHIP_ENTRY_W: i32 = 184;
/// The free space between two entries at least, in points.
const ENTRY_GAP: i32 = 6;
/// The width of the box with the description, in points.
const DETAIL_W: i32 = 380;

/// What a click on an entry does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntryAction {
    Game(Action),
    Ship(ShipAction),
}

/// The action text of the text mode.
impl fmt::Display for EntryAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EntryAction::Game(action) => write!(f, "{action}"),
            EntryAction::Ship(action) => write!(f, "{action}"),
        }
    }
}

/// One action of the menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The short name, for example `Attack`.
    pub label: String,
    /// The AP cost, and for a hit its chance and its damage, for example `2 AP  75%  3 dmg`. On the ship: the materials.
    pub cost: String,
    pub action: EntryAction,
    /// The full description.
    pub detail: String,
    /// The warning of the core (`ActionInfo::warning`).
    pub warning: Option<String>,
    /// Why the action is not legal now. The entry is grey then. Only on the ship.
    pub locked: Option<String>,
}

/// The menu of a hex, or of a tile of the ship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Menu {
    /// The name in the middle of the ring. `None` for a hex.
    pub title: Option<String>,
    pub entries: Vec<Entry>,
    /// Only without entries: a short reason, for example `Out of range`, and the full text of the core.
    pub reason: Option<(String, String)>,
    /// The known track of the apex on this hex, for example `Tracks: the Brassback went NE, 2 rounds ago`. Without a
    /// track: `unseen_go_text`.
    pub note: Option<String>,
}

/// The short name of an action.
pub fn label(action: &Action) -> String {
    let name = match action {
        Action::Move { .. } => "Move",
        Action::Go { .. } => "Go",
        Action::March { .. } => "March",
        Action::Climb { .. } => "Climb",
        Action::Mine { .. } => "Mine",
        Action::Flank { .. } => "Flank",
        Action::Attack { .. } => "Attack",
        Action::Play { card, .. } => card.name(),
        Action::PlaceTrap { .. } => "Trap",
        Action::Leap { .. } => "Leap",
        Action::Salvage => "Salvage",
        Action::Search => "Search",
        Action::Absorb => "Absorb",
        Action::Repair => "Repair",
        Action::Mutate { bonus } => bonus.name(),
        Action::Extract => "Extract",
        Action::Escape => "Escape",
        Action::EndTurn => "End turn",
    };
    name.to_string()
}

/// The description of the core without the parts for the text mode.
pub fn detail_text(info: &ActionInfo) -> String {
    let text = info.description.replace(" Arguments are absolute target coordinates.", "");
    // The rules text of a card starts with its command: `aim (1 AP): ...`.
    match text.split_once(" AP): ") {
        Some((head, rest)) if info.action.starts_with("play ") && head.len() < 24 => rest.to_string(),
        _ => text,
    }
}

fn entry(action: Action, info: &ActionInfo) -> Entry {
    let mut cost = format!("{} AP", info.ap_cost);
    if let Some(chance) = info.hit_chance {
        cost += &format!("  {chance}%");
    }
    // `3 damage (carapace ...)`: the number is sufficient here, the description has the rest.
    if let Some(damage) = info.damage.as_ref().and_then(|d| d.split(' ').next()) {
        cost += &format!("  {damage} dmg");
    }
    Entry {
        label: label(&action),
        cost,
        action: EntryAction::Game(action),
        detail: detail_text(info),
        warning: info.warning.clone(),
        locked: None,
    }
}

/// The short form of a warning of the core, for the entry itself: at most 18 characters.
fn short_warning(text: &str) -> String {
    // `3 AP unused, lost; unplayed cards discarded: aim, jab`: one of the two parts, or both.
    if let Some((ap, _)) = text.split_once(" AP unused, lost") {
        return format!("{ap} AP{} lost", if text.contains("cards discarded") { ", cards" } else { "" });
    }
    [
        // The core adds this warning after another one.
        ("no extract in this turn", "no extract after"),
        ("cards discarded", "cards lost"),
        ("[wakes", "wakes an enemy"),
        ("turns at the start", "turns into enemy"),
        ("unstable", "becomes unstable"),
        ("[AP after this card", "no AP to attack"),
        ("no target in range", "no target in range"),
        ("discards the new cards", "new cards lost"),
        ("discard the hand", "discards the hand"),
        ("carries no materials", "loses materials"),
    ]
    .into_iter()
    .find(|(part, _)| text.contains(part))
    .map_or("has a warning", |(_, short)| short)
    .to_string()
}

/// The preview of a `go` to a hex that is 2 or more hexes away.
fn far_go(game: &Game, view: &View, hex: Hex) -> Option<GoPreview> {
    let here = view.active()?.pos;
    if here.distance(hex) < 2 {
        return None;
    }
    game.go_preview(hex).ok()
}

/// `Go: 6 steps, into unseen ground`: only for a `go` whose way crosses ground that the squad has not seen.
pub fn unseen_go_text(game: &Game, view: &View, hex: Hex) -> Option<String> {
    let go = far_go(game, view, hex).filter(|go| go.through_unseen)?;
    Some(format!("Go: {} steps, into unseen ground", go.steps))
}

/// `go` to a hex that is 2 or more hexes away.
fn go_entry(game: &Game, view: &View, hex: Hex) -> Option<Entry> {
    let go = far_go(game, view, hex)?;
    let now = go.ap_cost / Action::MOVE_AP;
    let mut detail = if now < go.steps {
        format!("Walk toward {hex}: {} steps, {now} of them in this turn. The walk stops when an enemy comes into sight.", go.steps)
    } else {
        format!("Walk to {hex}: {} steps. The walk stops when an enemy comes into sight.", go.steps)
    };
    if go.through_unseen {
        detail += " The way crosses unseen ground, so it can become longer.";
    }
    let cost = format!("{} AP  {} steps", go.ap_cost, go.steps);
    let action = EntryAction::Game(Action::Go { to: hex });
    Some(Entry { label: "Go".to_string(), cost, action, detail, warning: go.warning, locked: None })
}

/// `march` of the whole squad to `hex`, when the core accepts it.
fn march_entry(game: &Game, hex: Hex) -> Option<Entry> {
    let action = Action::March { to: hex };
    if game.why_not(&action).is_some() {
        return None;
    }
    let detail = format!(
        "March: whole squad, up to {MARCH_ROUNDS} rounds. Each unit walks toward {hex} in its turn. It costs rounds, and so \
         it costs mutation time. The march stops when an enemy comes into sight or when something else happens."
    );
    let cost = format!("up to {MARCH_ROUNDS} rounds");
    Some(Entry { label: label(&action), cost, action: EntryAction::Game(action), detail, warning: None, locked: None })
}

/// The short form of a reason of the core.
fn short_reason(text: &str) -> &'static str {
    [
        ("out of range", "Out of range"),
        ("not adjacent", "Out of range"),
        (" AP, ", "Not enough AP"),
        (" is rock", "Rock blocks this hex"),
        ("is a ridge", "Ridge: climb from the next hex"),
        ("occupied", "This hex is occupied"),
        ("route", "No known way"),
        ("path", "No known way"),
    ]
    .into_iter()
    .find(|(part, _)| text.contains(part))
    .map_or("No action here", |(_, short)| short)
}

/// Why the active unit can do nothing for `hex`: the reason of the core for the usual action on it.
fn reason(game: &Game, view: &View, hex: Hex) -> (String, String) {
    let here = view.active().map_or(hex, |u| u.pos);
    let usual = match view.unit_at(hex) {
        Some(u) if u.is_squad() => {
            return ("No action here".to_string(), format!("No card or item in the hand works on {} now.", u.name));
        }
        Some(enemy) => Action::Attack { target: enemy.id },
        None if here.distance(hex) >= 2 => Action::Go { to: hex },
        None => match view.terrain(hex) {
            Some("rock") => Action::Mine { at: hex },
            Some("ridge") => Action::Climb { to: hex },
            _ => Action::Move { to: hex },
        },
    };
    let text = game.why_not(&usual).unwrap_or_default();
    (short_reason(&text).to_string(), text)
}

/// The menu of `hex` for the active unit.
pub fn menu(game: &Game, view: &View, hex: Hex) -> Menu {
    let units: Vec<(u32, Hex)> = view.units.iter().map(|u| (u.id, u.pos)).collect();
    let here = view.active().map(|u| u.pos);
    let mut entries: Vec<Entry> = go_entry(game, view, hex).into_iter().collect();
    if let Some(here) = here {
        let legal = legal_actions(game).into_iter().zip(game.legal_actions());
        let on_hex = legal.filter(|(a, _)| hex_of(a, &units, here) == Some(hex));
        entries.extend(on_hex.map(|(a, info)| entry(a, &info)));
    }
    // Next to `Go` or `Move`.
    if let Some(march) = march_entry(game, hex) {
        entries.insert(entries.len().min(1), march);
    }
    let reason = entries.is_empty().then(|| reason(game, view, hex));
    Menu { title: None, entries, reason, note: view.track_text(hex).or_else(|| unseen_go_text(game, view, hex)) }
}

impl Menu {
    /// The action of a right click: `attack` on an enemy, else `move` or `go`.
    pub fn default_entry(&self) -> Option<&Entry> {
        let usual = |e: &&Entry| {
            matches!(e.action, EntryAction::Game(Action::Attack { .. } | Action::Move { .. } | Action::Go { .. }))
        };
        self.entries.iter().find(usual)
    }

    /// The size of one entry, in points.
    fn entry_size(&self) -> (i32, i32) {
        let tall = self.entries.iter().any(|e| e.warning.is_some());
        (if self.title.is_some() { SHIP_ENTRY_W } else { ENTRY_W }, if tall { TALL_H } else { ENTRY_H })
    }

    /// The place of the title in the middle of `tile`. The ring goes around it.
    pub fn title_box(&self, frame: &Frame, tile: Rect) -> Rect {
        let (w, h) = (frame.px(SHIP_ENTRY_W), frame.px(ENTRY_H));
        Rect { x: tile.x + (tile.w - w) / 2, y: tile.y + (tile.h - h) / 2, w, h }
    }

    /// The places of the entries around the sprite of a hex or around the title (`middle`), in `area`.
    pub fn ring(&self, frame: &Frame, middle: Rect, area: Rect) -> Ring {
        ring(frame, middle, self.entries.len(), self.entry_size(), area)
    }
}

/// The places of the entries of a menu, in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub boxes: Vec<Rect>,
    /// The rectangle around all entries.
    pub bounds: Rect,
    /// The place in the middle of the entries. It moves with them.
    pub middle: Rect,
}

impl Ring {
    pub fn entry_at(&self, x: f32, y: f32) -> Option<usize> {
        self.boxes.iter().position(|b| b.has(x, y))
    }

    /// The rectangle around all entries and the place in the middle. A menu with one entry has the middle outside of
    /// `bounds`.
    fn with_middle(&self) -> Rect {
        let (a, b) = (self.bounds, self.middle);
        let (x, y) = (a.x.min(b.x), a.y.min(b.y));
        Rect { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y }
    }
}

/// Places `count` entries with the size `entry` (points) around the hex with the sprite `hex`, from the top on
/// clockwise. They do not overlap, and they do not hide the hex. When the ring does not fit in `area`, it moves into it
/// as one block.
fn ring(frame: &Frame, hex: Rect, count: usize, entry: (i32, i32), area: Rect) -> Ring {
    let (w, h, gap) = (frame.px(entry.0), frame.px(entry.1), frame.px(ENTRY_GAP));
    let (cx, cy) = ((hex.x + hex.w / 2) as f32, (hex.y + hex.h / 2) as f32);
    let at = |radius: f32| -> Vec<Rect> {
        (0..count)
            .map(|i| {
                let angle = std::f32::consts::TAU * i as f32 / count as f32;
                // The entries are wide, so the ring is wide too.
                let (x, y) = (cx + 1.5 * radius * angle.sin(), cy - radius * angle.cos());
                Rect { x: x.round() as i32 - w / 2, y: y.round() as i32 - h / 2, w, h }
            })
            .collect()
    };
    let free = |boxes: &[Rect]| {
        boxes.iter().enumerate().all(|(i, b)| {
            let grown = b.grown(gap);
            !grown.overlaps(&hex) && !boxes[..i].iter().any(|other| grown.overlaps(other))
        })
    };
    let step = frame.px(2).max(1);
    let radius = (1..).map(|n| (n * step) as f32).find(|r| free(&at(*r))).expect("a large ring has space");
    let boxes = at(radius);
    let left = boxes.iter().map(|b| b.x).min().unwrap_or(hex.x);
    let top = boxes.iter().map(|b| b.y).min().unwrap_or(hex.y);
    let right = boxes.iter().map(|b| b.x + b.w).max().unwrap_or(hex.x + hex.w);
    let bottom = boxes.iter().map(|b| b.y + b.h).max().unwrap_or(hex.y + hex.h);
    let bounds = Rect { x: left, y: top, w: right - left, h: bottom - top };
    let moved = bounds.moved_into(&area);
    let (dx, dy) = (moved.x - bounds.x, moved.y - bounds.y);
    let shifted = |b: Rect| Rect { x: b.x + dx, y: b.y + dy, ..b };
    Ring { boxes: boxes.into_iter().map(shifted).collect(), bounds: moved, middle: shifted(hex) }
}

/// The box near the ring: the note of the menu, and the full description of the entry under the mouse. `None` without
/// a text.
fn detail_box(frame: &Frame, note: Option<&str>, entry: Option<&Entry>, bounds: Rect) -> Option<(Rect, Vec<(String, char)>)> {
    let pad = frame.px(8);
    // Only a note: the box is as narrow as its text, so that it hides less.
    let note_w = |text: &str| Canvas::new(*frame).text_w(text, NORMAL) + frame.px(4) + 2 * pad;
    let w = match (entry, note) {
        (None, Some(text)) => note_w(text).min(frame.px(DETAIL_W)),
        _ => frame.px(DETAIL_W),
    };
    let mut lines: Vec<(String, char)> = note.map(|text| (text.to_string(), 'H')).into_iter().collect();
    if let Some(entry) = entry {
        lines.push((entry.detail.clone(), 'w'));
        lines.extend(entry.warning.iter().map(|text| (format!("! {text}"), 'C')));
        lines.extend(entry.locked.iter().map(|why| (not_now(why), 'C')));
    }
    if lines.is_empty() {
        return None;
    }
    let rows = wrapped(frame, w - 2 * pad, NORMAL, &lines);
    let h = row_h(frame, NORMAL) * rows.len() as i32 + 2 * pad;
    Some((place_near(bounds, (w, h), frame.px(8), frame.rect().grown(-frame.px(4))), rows))
}

/// Draws the menu around `hex`: the sprite of a hex, or the title. `hovered` is the entry under the mouse.
pub fn paint(canvas: &mut Canvas, menu: &Menu, hex: Rect, area: Rect, hovered: Option<usize>) {
    let frame = canvas.frame;
    if menu.title.is_none() {
        canvas.border(hex, 'B', 2);
    }
    let pad = frame.px(8);
    if let Some((short, text)) = &menu.reason {
        let w = frame.px(280);
        let mut lines = wrapped(&frame, w - 2 * pad, LARGE, &[(short.clone(), 'B')]);
        lines.extend(wrapped(&frame, w - 2 * pad, LARGE, &[(text.clone(), 's')]));
        let note: Vec<(String, char)> = menu.note.iter().map(|text| (text.clone(), 'H')).collect();
        lines.extend(wrapped(&frame, w - 2 * pad, LARGE, &note));
        let h = canvas.row_h(LARGE) * lines.len() as i32 + 2 * pad;
        let place = place_near(hex, (w, h), frame.px(6), area);
        canvas.boxed(place, 'C');
        canvas.rows(place.x + pad, place.y + pad, LARGE, lines);
        return;
    }
    let ring = menu.ring(&frame, hex, area);
    if let Some(title) = &menu.title {
        canvas.fill(ring.middle, 'k', 1.0);
        canvas.border(ring.middle, 'B', 1);
        let y = ring.middle.y + (ring.middle.h - canvas.row_h(LARGE)) / 2;
        canvas.centered(ring.middle, y, LARGE, 'B', title);
    }
    for (i, (entry, b)) in menu.entries.iter().zip(&ring.boxes).enumerate() {
        let (hot, grey) = (hovered == Some(i), entry.locked.is_some());
        // On the ship, the texts of the tiles must not show through.
        canvas.fill(*b, if hot && !grey { 'h' } else { 'k' }, if menu.title.is_some() { 1.0 } else { 0.96 });
        let border = match (hot, &entry.warning) {
            (true, _) => 'w',
            (false, Some(_)) => 'C',
            (false, None) if grey => 'i',
            (false, None) => 'b',
        };
        canvas.border(*b, border, 1);
        canvas.centered(*b, b.y + frame.px(4), LARGE, if grey { 's' } else { 'w' }, &entry.label);
        let cost_key = match (grey, hot) {
            (true, _) => 's',
            (false, true) => 'w',
            (false, false) => 'B',
        };
        canvas.centered(*b, b.y + frame.px(21), SMALL, cost_key, &entry.cost);
        if let Some(text) = &entry.warning {
            canvas.centered(*b, b.y + frame.px(35), SMALL, if hot { 'w' } else { 'C' }, &short_warning(text));
        }
    }
    let entry = hovered.and_then(|i| menu.entries.get(i));
    if let Some((place, rows)) = detail_box(&frame, menu.note.as_deref(), entry, ring.with_middle()) {
        canvas.boxed(place, 'b');
        canvas.rows(place.x + pad, place.y + pad, NORMAL, rows);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::{Card, Upgrade};

    fn labels(menu: &Menu) -> Vec<&str> {
        menu.entries.iter().map(|e| e.label.as_str()).collect()
    }

    fn at(game: &Game, hex: Hex) -> Menu {
        menu(game, &View::from_game(game), hex)
    }

    #[test]
    fn entries_do_not_overlap_and_stay_in_the_window_at_each_corner() {
        for (w, h, sf) in [(1280, 720, 1.0), (1920, 1080, 1.0), (3024, 1800, 2.0)] {
            let frame = Frame::new(w, h, sf);
            let l = frame.map_layout();
            let corners = [(12, 0), (12, -12), (0, -12), (-12, 0), (-12, 12), (0, 12), (0, 0)].map(|(q, r)| Hex::new(q, r));
            // Also the corners of the window itself.
            let size = l.sprite_size();
            let mut places: Vec<Rect> = corners.iter().map(|h| l.sprite_box(*h)).collect();
            places.extend([(0, 0), (w - size, 0), (0, h - size), (w - size, h - size)].map(|(x, y)| Rect { x, y, w: size, h: size }));
            for hex in places {
                for count in 1..=12 {
                    for (area, entry_h) in [(frame.rect(), ENTRY_H), (frame.middle(), ENTRY_H), (frame.middle(), TALL_H)] {
                        let ring = ring(&frame, hex, count, (ENTRY_W, entry_h), area);
                        assert_eq!(ring.boxes.len(), count);
                        for (i, b) in ring.boxes.iter().enumerate() {
                            assert!(area.contains(b), "{frame:?} {hex:?} {count}: {b:?}");
                            assert!(ring.boxes[..i].iter().all(|o| !o.overlaps(b)), "{frame:?} {hex:?} {count}");
                            let (x, y) = (b.x as f32 + 1.0, b.y as f32 + 1.0);
                            assert_eq!(ring.entry_at(x, y), Some(i));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_description_of_an_entry_does_not_hide_the_ring() {
        let frame = Frame::new(1280, 720, 1.0);
        let l = frame.map_layout();
        let info = |text: String| Entry {
            label: "Go".into(),
            cost: "1 AP".into(),
            action: EntryAction::Game(Action::EndTurn),
            detail: text,
            warning: Some("a warning ".repeat(12)),
            locked: None,
        };
        for hex in [(12, 0), (12, -12), (0, -12), (-12, 0), (-12, 12), (0, 12), (0, 0)].map(|(q, r)| Hex::new(q, r)) {
            for (count, entry_h) in (1..=12).flat_map(|n| [(n, ENTRY_H), (n, TALL_H)]) {
                let ring = ring(&frame, l.sprite_box(hex), count, (ENTRY_W, entry_h), frame.middle());
                let entry = info("A long description. ".repeat(12));
                let note = Some("Tracks: the Brassback went NE, before the landing");
                // With the note of a track, and only the note.
                for (note, entry, least) in [(None, Some(&entry), 7), (note, Some(&entry), 8), (note, None, 1)] {
                    let (place, rows) = detail_box(&frame, note, entry, ring.with_middle()).unwrap();
                    assert!(rows.len() >= least && frame.rect().contains(&place), "{hex} {count}: {place:?}");
                    // The note does not hide the track on the hex.
                    assert!(!place.overlaps(&ring.middle), "{hex} {count}: {place:?} {ring:?}");
                    assert!(!place.overlaps(&ring.bounds), "{hex} {count}: {place:?} {ring:?}");
                }
                assert_eq!(detail_box(&frame, None, None, ring.bounds), None);
            }
        }
    }

    #[test]
    fn a_warning_has_a_short_form_that_fits_in_the_entry() {
        for (text, short) in [
            ("3 AP unused, lost", "3 AP lost"),
            ("2 AP unused, lost; unplayed cards discarded: aim, jab", "2 AP, cards lost"),
            ("unplayed cards discarded: aim, jab", "cards lost"),
            ("[wakes Blightling a, Brassback]", "wakes an enemy"),
            ("[a kill gives Ada mutation 12: unstable, Regrowth stops]", "becomes unstable"),
            ("[this pod gives Ada mutation 15: Ada turns at the start of its next turn, before it can act]", "turns into enemy"),
            ("[AP after this card: 1; attack costs 2]", "no AP to attack"),
            ("[no target in range now: aim ends with this turn, so move into range first]", "no target in range"),
            ("[no target in range now: aim ends with this turn; too few AP to move into range and attack]", "no target in range"),
            ("[AP after the salvage: 0; the end of this turn discards the new cards: patch, patch]", "new cards lost"),
            ("[ends the turn: no extract in this turn]", "no extract after"),
            ("[wakes Blightling a] [ends the turn: no extract in this turn]", "no extract after"),
        ] {
            assert_eq!(short_warning(text), short);
        }
        // All warnings of random games of the core have a short form. The entry of `End turn` names the lost AP.
        let columns = crate::paint::cols(&Frame::default(), ENTRY_W, SMALL);
        let mut seen = std::collections::BTreeSet::new();
        for seed in 1..=4 {
            let mut game = Game::new(seed);
            let mut rng = brassblight_core::Rng::new(seed);
            for _ in 0..80 {
                let infos = game.legal_actions();
                for text in infos.iter().filter_map(|i| i.warning.as_ref()) {
                    let short = short_warning(text);
                    assert!(short != "has a warning" && short.len() <= columns, "{text}: {short}");
                    seen.insert(short);
                }
                let Some(info) = infos.get(rng.below(infos.len().max(1) as u32) as usize) else { break };
                if info.action != "extract" {
                    game.act(&Action::parse(&info.action).unwrap()).unwrap();
                }
            }
        }
        assert!(seen.contains("3 AP lost") || seen.contains("3 AP, cards lost"), "{seen:?}");
    }

    #[test]
    fn a_free_hex_has_move_or_go_with_the_ap_cost() {
        let game = Game::new(1);
        let near = legal_actions(&game).into_iter().find_map(|a| if let Action::Move { to } = a { Some(to) } else { None });
        let m = at(&game, near.unwrap());
        assert!(labels(&m).contains(&"Move") && !labels(&m).contains(&"Go"), "{m:?}");
        let step = EntryAction::Game(Action::Move { to: near.unwrap() });
        assert_eq!((m.entries[0].cost.as_str(), &m.default_entry().unwrap().action), ("1 AP", &step));
        assert!(!m.entries[0].detail.contains("Arguments"), "{m:?}");
        // A far hex: `go` with the cost of the core.
        let view = View::from_game(&game);
        let here = view.active().unwrap().pos;
        let far = view.tiles.iter().map(|t| t.hex()).find(|h| here.distance(*h) >= 3 && game.go_preview(*h).is_ok()).unwrap();
        let go = game.go_preview(far).unwrap();
        let m = at(&game, far);
        assert_eq!(m.entries[0].cost, format!("{} AP  {} steps", go.ap_cost, go.steps));
        assert_eq!(m.default_entry().unwrap().action, EntryAction::Game(Action::Go { to: far }));
    }

    #[test]
    fn a_hex_without_an_action_has_a_short_reason() {
        let game = Game::new(1);
        let view = View::from_game(&game);
        let sites: Vec<Hex> = [view.wreck_marks(), view.cache_marks(), view.pod_marks()].concat();
        let here = view.active().unwrap().pos;
        let blocked = |h: &Hex| here.distance(*h) >= 2 && ["rock", "ridge"].map(Some).contains(&view.terrain(*h));
        let known = view.tiles.iter().map(|t| t.hex()).find(|h| blocked(h) && !sites.contains(h)).unwrap();
        let m = at(&game, known);
        let (short, text) = m.reason.clone().unwrap();
        assert!(m.entries.is_empty() && m.default_entry().is_none());
        assert!(["Rock blocks this hex", "Ridge: climb from the next hex"].contains(&short.as_str()), "{short}");
        assert_eq!(text, game.why_not(&Action::Go { to: known }).unwrap());
        // Another squad unit without a card for it.
        let m = at(&game, view.unit(2).unwrap().pos);
        assert!(m.reason.unwrap().1.contains("Brask"));
    }

    #[test]
    fn an_unseen_hex_has_go_and_the_text_names_the_unseen_ground() {
        let game = Game::new(1);
        let view = View::from_game(&game);
        let frame = Frame::new(1280, 720, 1.0);
        let l = frame.map_layout();
        let (mut unseen, mut seen) = (0, 0);
        for tile in &view.tiles {
            let hex = tile.hex();
            let m = at(&game, hex);
            if tile.visibility != "unseen" {
                let go = game.go_preview(hex).ok().filter(|_| labels(&m).contains(&"Go"));
                assert_eq!(unseen_go_text(&game, &view, hex).is_some(), go.is_some_and(|go| go.through_unseen), "{hex}");
                seen += 1;
                continue;
            }
            let go = game.go_preview(hex).unwrap();
            assert!(go.through_unseen && labels(&m) == ["Go", "March"] && m.reason.is_none(), "{m:?}");
            assert_eq!(m.default_entry().unwrap().action, EntryAction::Game(Action::Go { to: hex }));
            assert!(m.entries[0].detail.contains("unseen ground"), "{m:?}");
            assert_eq!(m.note, Some(format!("Go: {} steps, into unseen ground", go.steps)));
            // The text hides neither the hex nor the entry, with the mouse on the entry and without it.
            let ring = m.ring(&frame, l.sprite_box(hex), frame.middle());
            for entry in [None, m.entries.first(), m.entries.get(1)] {
                let (place, _) = detail_box(&frame, m.note.as_deref(), entry, ring.with_middle()).unwrap();
                assert!(!place.overlaps(&ring.middle) && !place.overlaps(&ring.bounds), "{hex}: {place:?} {ring:?}");
            }
            unseen += 1;
        }
        assert!(unseen > 100 && seen > 30, "{unseen} {seen}");
    }

    /// `March` is in the menu of each hex for which the core accepts it. With an enemy in sight no hex has it.
    #[test]
    fn march_is_in_the_menu_only_without_an_enemy_in_sight() {
        let mut game = Game::new(1);
        let view = View::from_game(&game);
        assert!(view.units.iter().all(|u| u.is_squad()));
        let mut found = 0;
        for hex in view.tiles.iter().map(|t| t.hex()) {
            let m = at(&game, hex);
            let march = m.entries.iter().find(|e| e.label == "March");
            assert_eq!(march.is_some(), game.why_not(&Action::March { to: hex }).is_none(), "{hex}");
            let Some(march) = march else { continue };
            assert_eq!((march.action.to_string(), march.cost.as_str()), (format!("march {} {}", hex.q, hex.r), "up to 3 rounds"));
            assert!(march.detail.starts_with("March: whole squad, up to 3 rounds."), "{march:?}");
            // A right click still walks with one unit.
            assert_ne!(m.default_entry(), Some(march));
            found += 1;
        }
        assert!(found > 100, "{found}");
        // Marches to the other side of the map until an enemy is in sight.
        let enemy = |game: &Game| View::from_game(game).units.iter().any(|u| !u.is_squad());
        for to in [Hex::new(10, 0), Hex::new(-10, 0)].into_iter().cycle().take(40) {
            if enemy(&game) || game.act(&Action::March { to }).is_err() && game.act(&Action::EndTurn).is_err() {
                break;
            }
        }
        assert!(enemy(&game) && game.outcome().is_none());
        for hex in View::from_game(&game).tiles.iter().map(|t| t.hex()) {
            assert!(!labels(&at(&game, hex)).contains(&"March"), "{hex}");
        }
    }

    #[test]
    fn the_active_unit_has_all_actions_without_a_target() {
        let mut squad = Game::basic_squad();
        squad[0].upgrades = vec![Upgrade::Escape];
        let game = Game::with_squad(1, &squad);
        let m = at(&game, View::from_game(&game).active().unwrap().pos);
        let labels = labels(&m);
        for label in ["Extract", "Escape", "End turn"] {
            assert!(labels.contains(&label), "{label}: {labels:?}");
        }
        assert!(!labels.contains(&"Move") && m.default_entry().is_none());
        // The warnings are the warnings of the core.
        for info in game.legal_actions().iter().filter(|i| ["escape", "end_turn"].contains(&i.action.as_str())) {
            let entry = m.entries.iter().find(|e| e.action.to_string() == info.action).unwrap();
            assert_eq!(entry.warning, info.warning);
        }
    }

    /// The warning of `go` shows in the menu, and a right click then opens the menu (`Session::right_click`).
    #[test]
    fn a_go_that_ends_the_turn_on_the_landing_zone_has_the_short_warning() {
        let found = (1..=20).any(|seed| {
            let game = Game::new(seed);
            let view = View::from_game(&game);
            let landing: Vec<Hex> = view.tiles.iter().filter(|t| t.landing).map(|t| t.hex()).collect();
            landing.into_iter().any(|hex| {
                let warning = game.go_preview(hex).ok().and_then(|go| go.warning);
                let entry = at(&game, hex).entries.into_iter().find(|e| e.label == "Go");
                assert_eq!(entry.as_ref().and_then(|e| e.warning.clone()), warning.clone().filter(|_| entry.is_some()));
                entry.and_then(|e| e.warning).is_some_and(|w| short_warning(&w) == "no extract after")
            })
        });
        // A walk of 3 steps inside the landing zone is rare, so another unit of the zone is sufficient.
        let last_ap = (1..=20).any(|seed| {
            let mut game = Game::new(seed);
            for _ in 0..2 {
                let landing = |a: &Action| {
                    matches!(a, Action::Move { to } if View::from_game(&game).is_landing(*to) && game.go_preview(*to).is_ok())
                };
                let Some(step) = legal_actions(&game).into_iter().find(landing) else { return false };
                game.act(&step).unwrap();
            }
            let here = View::from_game(&game).active().unwrap().pos;
            let menus = here.neighbors().into_iter().map(|h| at(&game, h));
            let warnings: Vec<String> = menus.flat_map(|m| m.entries).filter_map(|e| e.warning).collect();
            warnings.iter().any(|w| short_warning(w) == "no extract after")
        });
        assert!(found || last_ap);
    }

    /// Walks to a supply cache: its hex has `Search` for the unit on it.
    #[test]
    fn a_cache_hex_has_search_for_the_unit_on_it() {
        let mut game = Game::new(1);
        let to = game.caches()[0].pos;
        assert!(labels(&at(&game, to)).contains(&"Go"), "a cache is a target of go from the start");
        while game.act(&Action::Go { to }).is_ok() || !legal_actions(&game).contains(&Action::Search) {
            if !legal_actions(&game).contains(&Action::Search) && game.go_preview(to).is_err() {
                game.act(&Action::EndTurn).unwrap();
            }
        }
        let m = at(&game, to);
        assert!(labels(&m).contains(&"Search") && labels(&m).contains(&"End turn"), "{m:?}");
        assert!(m.entries.iter().find(|e| e.label == "Search").unwrap().detail.contains("Search the supply cache"));
    }

    /// The squad walks to a wreck with Patch and fights there: a hurt squad unit next to the active unit has Patch.
    #[test]
    fn a_hurt_squad_unit_has_patch() {
        for seed in 1..=40 {
            let mut game = Game::new(seed);
            let Some(wreck) = game.wrecks().iter().find(|w| w.content == Card::Patch).map(|w| w.pos) else { continue };
            for _ in 0..120 {
                if game.outcome().is_some() {
                    break;
                }
                let legal = legal_actions(&game);
                let view = View::from_game(&game);
                let me = view.active().unwrap();
                let on_other = |a: &&Action| matches!(a, Action::Play { card: Card::Patch, target: Some(t) } if *t != me.id);
                if let Some(action) = legal.iter().find(on_other) {
                    let Action::Play { target: Some(id), .. } = action else { unreachable!() };
                    let m = menu(&game, &view, view.unit(*id).unwrap().pos);
                    let wanted = EntryAction::Game(action.clone());
                    assert!(m.entries.iter().any(|e| e.action == wanted && e.label == "Patch" && e.cost == "1 AP"), "{m:?}");
                    // No entry for an enemy, and a right click does nothing to a squad unit.
                    assert!(!labels(&m).contains(&"Attack") && m.default_entry().is_none(), "{m:?}");
                    return;
                }
                let fight = legal.iter().find(|a| matches!(a, Action::Salvage | Action::Attack { .. }));
                let near = |a: &&Action| matches!(a, Action::Move { to } if to.distance(wreck) < me.pos.distance(wreck));
                let action = fight.or_else(|| legal.iter().find(near)).unwrap_or(&Action::EndTurn).clone();
                game.act(&action).unwrap();
            }
        }
        panic!("no game with a hurt squad unit and Patch");
    }

    /// Random games: an enemy has its attack and its cards with chance and damage, and a hurt squad unit has Patch.
    #[test]
    fn an_enemy_has_the_attack_and_the_cards_with_chance_and_damage() {
        let (mut attacks, mut jabs, mut reasons) = (0, 0, 0);
        for seed in 1..=12 {
            let mut game = Game::new(seed);
            let mut rng = brassblight_core::Rng::new(seed);
            for _ in 0..120 {
                if game.outcome().is_some() || (attacks > 0 && jabs > 0 && reasons > 0) {
                    break;
                }
                let view = View::from_game(&game);
                let infos = game.legal_actions();
                for enemy in view.units.iter().filter(|u| !u.is_squad()) {
                    let m = menu(&game, &view, enemy.pos);
                    let wanted = |i: &&ActionInfo| {
                        i.action == format!("attack {}", enemy.id) || i.action.ends_with(&format!(" {}", enemy.id)) && i.hit_chance.is_some()
                    };
                    let expected: Vec<&ActionInfo> = infos.iter().filter(wanted).collect();
                    assert_eq!(m.entries.len(), expected.len(), "{m:?}");
                    for (entry, info) in m.entries.iter().zip(expected) {
                        assert_eq!(entry.action.to_string(), info.action);
                        assert!(entry.cost.contains(&format!("{}%", info.hit_chance.unwrap())), "{entry:?}");
                        assert!(entry.cost.ends_with(" dmg"), "{entry:?}");
                        attacks += usize::from(entry.label == "Attack");
                        jabs += usize::from(matches!(entry.action, EntryAction::Game(Action::Play { card: Card::Jab, .. })));
                    }
                    if let Some((short, _)) = m.reason {
                        assert!(["Out of range", "Not enough AP"].contains(&short.as_str()), "{short}");
                        reasons += 1;
                    }
                }
                let legal: Vec<Action> = legal_actions(&game).into_iter().filter(|a| *a != Action::Extract).collect();
                // Go to the apex or an enemy when it is in sight, so that the squad fights.
                let foe = view.units.iter().find(|u| !u.is_squad()).map(|u| u.pos);
                let toward = foe.and_then(|f| {
                    let here = view.active().unwrap().pos;
                    let near = |a: &&Action| matches!(a, Action::Move { to } if to.distance(f) < here.distance(f));
                    legal.iter().find(near).cloned()
                });
                let action = toward.unwrap_or_else(|| legal[(rng.next_u64() % legal.len() as u64) as usize].clone());
                game.act(&action).unwrap();
            }
        }
        assert!(attacks > 0 && jabs > 0 && reasons > 0, "{attacks} {jabs} {reasons}");
    }
}
