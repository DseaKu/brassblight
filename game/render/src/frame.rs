//! The size of the window or of the screenshot, and the places of the map and of the HUD in it.
//!
//! All places are in physical pixels with the origin at the top-left corner, so that the sprites stay on whole
//! pixels. The sizes of the HUD are in points: `Frame::px` turns them into pixels with the scale factor of the
//! screen, so text and buttons have the same size on each screen.

use crate::layout::{Layout, Rect};
use brassblight_core::Game;

/// The smallest size of the window, in points.
pub const MIN_SIZE: (i32, i32) = (1280, 720);
/// The default size of a screenshot, in pixels.
pub const SHOT_SIZE: (i32, i32) = (1920, 1080);

/// The height of the top bar and of the bottom bar, in points. With the smallest window, the map has exactly
/// the space for scale 2 between them.
pub const TOP_H: i32 = 36;
pub const BOTTOM_H: i32 = 76;
/// The width of the columns left and right of the map at least, in points.
pub const SIDE_W: i32 = 240;
/// The space around the parts of the HUD, in points.
pub const GAP: i32 = 8;
/// The width of the open panel (`Details` or `Log`), in points.
pub const PANEL_W: i32 = 600;
/// The largest width of the messages in the right column, in points.
const MESSAGE_W: i32 = 420;

/// The size of the window: physical pixels, and the pixels of one point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub w: i32,
    pub h: i32,
    pub sf: f32,
}

impl Default for Frame {
    fn default() -> Frame {
        Frame::new(SHOT_SIZE.0, SHOT_SIZE.1, 1.0)
    }
}

impl Frame {
    pub fn new(w: i32, h: i32, sf: f32) -> Frame {
        Frame { w: w.max(1), h: h.max(1), sf: if sf > 0.0 { sf } else { 1.0 } }
    }

    /// Points to pixels.
    pub fn px(&self, points: i32) -> i32 {
        (points as f32 * self.sf).round() as i32
    }

    /// A mouse position in points as pixels.
    pub fn to_pixels(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.sf, y * self.sf)
    }

    pub fn rect(&self) -> Rect {
        Rect { x: 0, y: 0, w: self.w, h: self.h }
    }

    pub fn top_bar(&self) -> Rect {
        Rect { x: 0, y: 0, w: self.w, h: self.px(TOP_H) }
    }

    pub fn bottom_bar(&self) -> Rect {
        let h = self.px(BOTTOM_H);
        Rect { x: 0, y: self.h - h, w: self.w, h }
    }

    /// The space between the two bars.
    pub fn middle(&self) -> Rect {
        let y = self.px(TOP_H);
        Rect { x: 0, y, w: self.w, h: self.h - y - self.px(BOTTOM_H) }
    }

    /// The full map: the largest whole-number scale at which it fits between the bars. The two side columns stay free.
    /// The scale steps of `Camera` start with this scale.
    pub fn map_layout(&self) -> Layout {
        let (middle, side) = (self.middle(), self.px(SIDE_W));
        let layout = Layout::fit(Game::MAP_RADIUS, side, middle.y, self.w - 2 * side, middle.h);
        Layout { sf: self.sf, ..layout }
    }

    /// The column left of the map, for the squad and the mutation offer.
    pub fn left_column(&self) -> Rect {
        let (gap, middle) = (self.px(GAP), self.middle());
        Rect { x: gap, y: middle.y + gap, w: self.px(SIDE_W) - 2 * gap, h: middle.h - 2 * gap }
    }

    /// The column for the messages at the right border. With an open panel it is as wide as the panel, else it does
    /// not touch the map.
    pub fn right_column(&self, panel_open: bool) -> Rect {
        let (gap, middle) = (self.px(GAP), self.middle());
        let w = if panel_open {
            self.px(PANEL_W)
        } else {
            let map = self.map_layout().bounds(Game::MAP_RADIUS);
            (self.w - map.x - map.w - 2 * gap).clamp(self.px(SIDE_W) - 2 * gap, self.px(MESSAGE_W))
        };
        Rect { x: self.w - gap - w, y: middle.y + gap, w, h: middle.h - 2 * gap }
    }

    /// The space between the bars and the two columns. No part of the HUD hides a hex here, only an arrow at the edge.
    pub fn clear_area(&self, panel_open: bool) -> Rect {
        let (middle, x) = (self.middle(), self.px(SIDE_W));
        let w = self.right_column(panel_open).x - self.px(GAP) - x;
        Rect { x, w: w.max(1), ..middle }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::Hex;

    /// The sizes of the acceptance criteria, the screen of the owner and some others.
    pub(crate) const FRAMES: [(i32, i32, f32); 8] = [
        (1280, 720, 1.0),
        (1920, 1080, 1.0),
        (3024, 1800, 1.0),
        (3024, 1800, 2.0),
        (2560, 1440, 2.0),
        (1280, 1024, 1.0),
        (1921, 1081, 1.5),
        (3440, 1440, 1.0),
    ];

    #[test]
    fn the_map_fits_between_the_bars_and_the_columns() {
        for (w, h, sf) in FRAMES {
            let f = Frame::new(w, h, sf);
            let (map, middle) = (f.map_layout().bounds(Game::MAP_RADIUS), f.middle());
            let inside = map.x >= 0 && map.x + map.w <= w && map.y >= middle.y && map.y + map.h <= middle.y + middle.h;
            assert!(inside, "{f:?}: {map:?}");
            for part in [f.top_bar(), f.bottom_bar(), f.left_column(), f.right_column(false)] {
                assert!(!part.overlaps(&map), "{f:?}: {part:?} {map:?}");
                assert!(part.x >= 0 && part.y >= 0 && part.x + part.w <= w && part.y + part.h <= h, "{f:?}: {part:?}");
            }
        }
    }

    #[test]
    fn the_scale_is_the_largest_whole_number_between_the_bars() {
        let scale = |w, h, sf| Frame::new(w, h, sf).map_layout().scale;
        assert_eq!([scale(1280, 720, 1.0), scale(1920, 1080, 1.0), scale(3024, 1800, 2.0)], [2, 3, 5]);
        for (w, h, sf) in [(1280, 720, 1.0), (1920, 1080, 1.0), (3024, 1800, 2.0), (3024, 1800, 1.0)] {
            let f = Frame::new(w, h, sf);
            let middle = f.middle();
            assert_eq!(f.map_layout().scale, crate::layout::fit_scale(Game::MAP_RADIUS, middle.w, middle.h), "{f:?}");
        }
    }

    #[test]
    fn a_position_in_points_gives_the_correct_hex_at_each_scale_factor() {
        for sf in [1.0, 2.0, 1.5] {
            for (w, h) in [(1280.0, 720.0), (1512.0, 900.0), (1920.0, 1080.0)] {
                let f = Frame::new((w * sf) as i32, (h * sf) as i32, sf);
                let l = f.map_layout();
                for hex in [(0, 0), (12, 0), (-12, 0), (0, -12), (0, 12), (5, -9), (-7, 3)].map(|(q, r)| Hex::new(q, r)) {
                    let (x, y) = l.hex_center(hex);
                    let (x, y) = f.to_pixels(x as f32 / sf, y as f32 / sf);
                    assert_eq!(l.pixel_to_hex(x, y), hex, "{f:?}");
                }
            }
        }
    }

    #[test]
    fn the_hud_has_the_same_size_in_points_on_each_screen() {
        let (one, two) = (Frame::new(1512, 900, 1.0), Frame::new(3024, 1800, 2.0));
        assert_eq!(two.top_bar().h, 2 * one.top_bar().h);
        assert_eq!(two.left_column().w, 2 * one.left_column().w);
        assert_eq!(two.right_column(true).w, 2 * one.right_column(true).w);
    }
}
