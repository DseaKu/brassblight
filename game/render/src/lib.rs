//! Brassblight render mode: a Bevy window (or an offscreen image for screenshots) that draws the
//! same game state as the text mode. All rules come from `brassblight-core`; this crate only reads
//! the state (`Game::snapshot`, events, legal actions) and turns mouse and keys into `Action`s.
//!
//! The parts without Bevy live here as plain functions with tests: the hex-to-pixel maths
//! (`layout`), the input mapping (`input`), the session that applies input to the campaign
//! (`session`), the side panel text (`panel`), the ship and result screens (`ship`), the market view
//! (`market`), the text rows with their click areas (`rows`), the view of the JSON state (`view`) and
//! the sprite sheet for the human review (`sheet`). The Bevy app is in `main.rs`.

pub mod input;
pub mod layout;
pub mod market;
pub mod panel;
pub mod rows;
pub mod session;
pub mod sheet;
pub mod ship;
pub mod view;

/// Screen size in pixels (window and screenshot). Large enough that the radius-12 map fits left of
/// the panel at scale 2 (32x32-pixel hexes).
pub const SCREEN_W: i32 = 1600;
pub const SCREEN_H: i32 = 900;
/// Gap around and between the map and the panel.
pub const MARGIN: i32 = 16;
/// Width of the side panel.
pub const PANEL_W: i32 = 600;

/// The map area: `(x, y, width, height)` in screen pixels, left of the panel.
pub fn map_area() -> (i32, i32, i32, i32) {
    (MARGIN, MARGIN, SCREEN_W - PANEL_W - 3 * MARGIN, SCREEN_H - 2 * MARGIN)
}

/// The panel area: `(x, y, width, height)` in screen pixels.
pub fn panel_area() -> (i32, i32, i32, i32) {
    (SCREEN_W - PANEL_W - MARGIN, MARGIN, PANEL_W, SCREEN_H - 2 * MARGIN)
}

/// The layout of a map of `radius` in the map area.
pub fn map_layout(radius: i32) -> layout::Layout {
    let (x, y, w, h) = map_area();
    layout::Layout::fit(radius, x, y, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::{Game, Hex};

    #[test]
    fn the_map_fits_left_of_the_panel() {
        let l = map_layout(Game::MAP_RADIUS);
        // Radius 12: 400 x 304 map pixels in a 952 x 868 area.
        assert_eq!(Game::MAP_RADIUS, 12);
        assert_eq!(map_area(), (16, 16, 952, 868));
        assert_eq!(l.scale, 2);
        let (_, _, w, h) = map_area();
        assert_eq!(layout::fit_scale(Game::MAP_RADIUS, w, h), l.scale);
        let (px, _, _, _) = panel_area();
        let r = Game::MAP_RADIUS;
        let (right, _) = l.hex_top_left(Hex::new(r, 0));
        assert!(right + l.sprite_size() <= px - MARGIN);
        let (_, bottom) = l.hex_top_left(Hex::new(0, r));
        assert!(bottom + l.sprite_size() <= SCREEN_H - MARGIN);
        let (left, _) = l.hex_top_left(Hex::new(-r, 0));
        let (_, top) = l.hex_top_left(Hex::new(0, -r));
        assert!(left >= MARGIN && top >= MARGIN);
    }
}
