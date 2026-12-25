//! The places of all areas of the ship, the market and the result view. The painting and the clicks both use these
//! places, so they always agree.
//!
//! The screens of the ship are as large as the window: `ship_frame` makes the window at least 1280x720 points large, so
//! all tiles and texts have space at each size.

use crate::frame::{Frame, MIN_SIZE};
use crate::layout::Rect;
use brassblight_core::{Model, Pilot, Planet};

/// The space between two areas, in points.
const GAP: i32 = 12;
const TOP_H: i32 = 40;
/// The height of the row with the message and the large button.
const BOTTOM_H: i32 = 56;
/// The height of the heading above a row of tiles.
const HEAD_H: i32 = 20;
/// The width of the open log. The tiles use the rest of the window, so the log never hides a tile.
const LOG_W: i32 = 410;
/// The size of the box with the result, without the height of its texts.
const RESULT_W: i32 = 680;
const RESULT_UNIT_H: i32 = 60;
const RESULT_BUTTON: (i32, i32) = (220, 40);

/// A tile or a large button on the ship or in the market.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile {
    /// The mech of this unit id (1 to 3).
    Mech(u32),
    Analysis,
    Research,
    Market,
    LastExpedition,
    Planet(Planet),
    Launch,
    /// The market: a mech model.
    Model(Model),
    /// The market: a pilot.
    Pilot(Pilot),
    /// The market: `Back to the ship`.
    Back,
}

impl Tile {
    /// The tile of a key of the option `--ship-menu`: `mech1` to `mech3`, `analysis`, `research`, a model or a pilot.
    pub fn from_menu_key(key: &str) -> Option<Tile> {
        match key {
            "mech1" => Some(Tile::Mech(1)),
            "mech2" => Some(Tile::Mech(2)),
            "mech3" => Some(Tile::Mech(3)),
            "analysis" => Some(Tile::Analysis),
            "research" => Some(Tile::Research),
            _ => Model::from_key(key).map(Tile::Model).or_else(|| Pilot::from_key(key).map(Tile::Pilot)),
        }
    }
}

/// The places on the ship or in the market, in pixels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Areas {
    pub top_bar: Rect,
    pub log_button: Rect,
    pub help_button: Rect,
    pub menu_button: Rect,
    /// The headings above the rows of tiles.
    pub headings: Vec<(&'static str, Rect)>,
    /// All tiles, with the large button at the bottom.
    pub tiles: Vec<(Tile, Rect)>,
    pub message: Rect,
    /// The open log.
    pub log: Option<Rect>,
}

/// The places of the result view, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResultAreas {
    pub rect: Rect,
    /// The outcome, the reason and the other texts.
    pub text: Rect,
    /// One row for each squad unit.
    pub units: [Rect; 3],
    pub button: Rect,
}

/// The window with the scale of the ship screens: 1280x720 points fill it.
pub fn ship_frame(frame: &Frame) -> Frame {
    let sf = (frame.w as f32 / MIN_SIZE.0 as f32).min(frame.h as f32 / MIN_SIZE.1 as f32);
    Frame { sf, ..*frame }
}

/// `count` columns with the same width in `w` pixels from `x` on: the left border and the width.
fn columns(x: i32, w: i32, count: usize, gap: i32) -> Vec<(i32, i32)> {
    let count = count as i32;
    let each = (w - gap * (count - 1)) / count;
    (0..count).map(|i| (x + (each + gap) * i, each)).collect()
}

/// A row of tiles: its heading, its part of the height, and its tiles.
type Row = (&'static str, i32, Vec<Tile>);

fn screen(f: &Frame, log_open: bool, rows: [Row; 3], button: Tile) -> Areas {
    let (gap, head) = (f.px(GAP), f.px(HEAD_H));
    let top_bar = Rect { x: 0, y: 0, w: f.w, h: f.px(TOP_H) };
    let (bw, bh) = (f.px(72), f.px(28));
    let menu_button = Rect { x: f.w - gap - bw, y: (top_bar.h - bh) / 2, w: bw, h: bh };
    let help_button = Rect { x: menu_button.x - f.px(8) - bw, ..menu_button };
    let log_button = Rect { x: help_button.x - f.px(8) - bw, ..menu_button };

    let top = top_bar.h + gap;
    let log_w = f.px(LOG_W);
    let log = log_open.then(|| Rect { x: f.w - gap - log_w, y: top, w: log_w, h: f.h - gap - top });
    let w = log.map_or(f.w, |r| r.x) - 2 * gap;

    let bottom = Rect { x: gap, y: f.h - gap - f.px(BOTTOM_H), w, h: f.px(BOTTOM_H) };
    let (button_x, button_w) = columns(gap, w, 3, gap)[2];
    let message = Rect { w: button_x - 2 * gap, ..bottom };

    let space = bottom.y - top - 3 * (head + gap);
    let parts: i32 = rows.iter().map(|(_, part, _)| part).sum();
    let (mut headings, mut tiles) = (Vec::new(), Vec::new());
    let mut y = top;
    for (name, part, row) in rows {
        headings.push((name, Rect { x: gap, y, w, h: head }));
        y += head;
        let h = space * part / parts;
        tiles.extend(row.iter().zip(columns(gap, w, row.len(), gap)).map(|(tile, (x, w))| (*tile, Rect { x, y, w, h })));
        y += h + gap;
    }
    tiles.push((button, Rect { x: button_x, w: button_w, ..bottom }));
    Areas { top_bar, log_button, help_button, menu_button, headings, tiles, message, log }
}

fn mechs() -> Vec<Tile> {
    (1..=3).map(Tile::Mech).collect()
}

/// The places on the ship. `f` comes from `ship_frame`.
pub fn ship(f: &Frame, log_open: bool) -> Areas {
    let stations = vec![Tile::Analysis, Tile::Research, Tile::Market, Tile::LastExpedition];
    let planets = Planet::ALL.into_iter().map(Tile::Planet).collect();
    screen(f, log_open, [("SQUAD", 185, mechs()), ("STATIONS", 105, stations), ("PLANETS", 145, planets)], Tile::Launch)
}

/// The places in the market.
pub fn market(f: &Frame, log_open: bool) -> Areas {
    let models = Model::ALL.into_iter().map(Tile::Model).collect();
    let pilots = Pilot::ALL.into_iter().map(Tile::Pilot).collect();
    screen(f, log_open, [("SQUAD", 185, mechs()), ("NEW MECHS", 155, models), ("NEW PILOTS", 95, pilots)], Tile::Back)
}

/// The width of the texts in the result view, in pixels.
pub fn result_text_w(f: &Frame) -> i32 {
    f.px(RESULT_W - 2 * GAP)
}

/// The places of the result view in the middle of the window. `text_h` is the height of its texts.
pub fn result(f: &Frame, text_h: i32) -> ResultAreas {
    let (gap, unit_h) = (f.px(GAP), f.px(RESULT_UNIT_H));
    let (bw, bh) = (f.px(RESULT_BUTTON.0), f.px(RESULT_BUTTON.1));
    let (w, h) = (f.px(RESULT_W), text_h + 3 * unit_h + bh + 6 * gap);
    let rect = Rect { x: (f.w - w) / 2, y: (f.h - h) / 2, w, h };
    let text = Rect { x: rect.x + gap, y: rect.y + gap, w: result_text_w(f), h: text_h };
    let first = text.y + text_h + gap;
    let units = [0, 1, 2].map(|i| Rect { y: first + (unit_h + gap) * i, h: unit_h, ..text });
    let button = Rect { x: rect.x + (w - bw) / 2, y: rect.y + h - gap - bh, w: bw, h: bh };
    ResultAreas { rect, text, units, button }
}

impl Areas {
    /// The place of `tile`. `None` when this screen does not have it.
    pub fn place(&self, tile: Tile) -> Option<Rect> {
        self.tiles.iter().find(|(t, _)| *t == tile).map(|(_, r)| *r)
    }

    /// All areas that must not overlap.
    pub fn all(&self) -> Vec<Rect> {
        let mut out = vec![self.top_bar, self.message];
        out.extend(self.headings.iter().map(|(_, r)| *r));
        out.extend(self.tiles.iter().map(|(_, r)| *r));
        out.extend(self.log);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_two_areas_overlap_and_all_are_in_the_window() {
        let sizes = [(1280, 720), (1920, 1080), (3024, 1800), (1280, 1024), (3440, 1440), (1921, 1081)];
        for ((w, h), sf) in sizes.into_iter().flat_map(|size| [(size, 1.0), (size, 2.0)]) {
            let f = ship_frame(&Frame::new(w, h, sf));
            for log_open in [false, true] {
                for areas in [ship(&f, log_open), market(&f, log_open)] {
                    let all = areas.all();
                    for (i, r) in all.iter().enumerate() {
                        assert!(r.w > 0 && r.h > 0 && f.rect().contains(r), "{f:?}: {r:?}");
                        assert!(all[..i].iter().all(|o| !o.overlaps(r)), "{f:?}: {r:?}");
                    }
                    let buttons = [areas.log_button, areas.help_button, areas.menu_button];
                    assert!(buttons.iter().all(|b| areas.top_bar.contains(b)));
                    assert!(!buttons[0].overlaps(&buttons[1]) && !buttons[1].overlaps(&buttons[2]));
                }
            }
            let r = result(&f, f.px(200));
            let parts = [r.text, r.units[0], r.units[1], r.units[2], r.button];
            for (i, part) in parts.iter().enumerate() {
                assert!(r.rect.contains(part) && f.rect().contains(&r.rect), "{f:?}: {r:?}");
                assert!(parts[..i].iter().all(|o| !o.overlaps(part)), "{f:?}: {r:?}");
            }
        }
    }

    #[test]
    fn each_menu_key_has_its_tile() {
        assert_eq!(Tile::from_menu_key("mech2"), Some(Tile::Mech(2)));
        assert_eq!(Tile::from_menu_key("research"), Some(Tile::Research));
        assert_eq!(Tile::from_menu_key("ripper"), Some(Tile::Model(Model::Ripper)));
        assert_eq!(Tile::from_menu_key("agna"), Some(Tile::Pilot(Pilot::Agna)));
        for key in ["mech4", "launch", "market", ""] {
            assert_eq!(Tile::from_menu_key(key), None, "{key}");
        }
    }
}
