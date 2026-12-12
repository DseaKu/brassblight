//! Hex-to-pixel maths. Pointy-top hexes in the same axial coordinates as the text mode: row `r`,
//! and the text map's column `2q + r` grows to the right.
//!
//! A hex sprite is `TILE` x `TILE` pixels (16x16). In map pixels (before scaling) the top-left
//! corner of hex `(q, r)` is at `(COL_STEP * q + COL_STEP / 2 * r, ROW_STEP * r)`, so hexes in
//! one row are 16 pixels apart and rows are 12 pixels apart: the hex masks of the sprites tile
//! the map exactly. Everything here uses screen pixels with the origin at the top-left corner and
//! y growing downwards (like `Window::cursor_position`). The scale is an integer, so sprites stay
//! crisp with nearest-neighbour sampling.

use brassblight_core::Hex;

/// Width and height of one sprite, in map pixels.
pub const TILE: i32 = 16;
/// Horizontal distance between neighbouring hexes in a row, in map pixels.
pub const COL_STEP: i32 = 16;
/// Vertical distance between rows, in map pixels.
pub const ROW_STEP: i32 = 12;

/// The size in map pixels (scale 1) of a hexagon-shaped map of `radius`: `(32R + 16, 24R + 16)`.
pub fn map_pixel_size(radius: i32) -> (i32, i32) {
    (2 * COL_STEP * radius + TILE, 2 * ROW_STEP * radius + TILE)
}

/// Where the map is drawn on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// Integer pixel scale (1 map pixel = `scale` x `scale` screen pixels).
    pub scale: i32,
    /// Screen pixel of the top-left corner of the sprite of hex (0, 0).
    pub origin: (i32, i32),
}

/// The largest integer scale (at least 1) at which a map of `radius` fits into `width` x `height`
/// screen pixels.
pub fn fit_scale(radius: i32, width: i32, height: i32) -> i32 {
    let (mw, mh) = map_pixel_size(radius);
    (width / mw).min(height / mh).max(1)
}

impl Layout {
    /// The largest integer scale (at least 1) at which a map of `radius` fits into the area at
    /// `(x, y)` of size `width` x `height` (`fit_scale`), centred in it.
    pub fn fit(radius: i32, x: i32, y: i32, width: i32, height: i32) -> Layout {
        let (mw, mh) = map_pixel_size(radius);
        let scale = fit_scale(radius, width, height);
        // The top-left hex sprite of the map is at map pixel (-COL_STEP * radius, -ROW_STEP * radius).
        let left = x + (width - mw * scale) / 2;
        let top = y + (height - mh * scale) / 2;
        Layout { scale, origin: (left + COL_STEP * radius * scale, top + ROW_STEP * radius * scale) }
    }

    /// Screen pixel of the top-left corner of the sprite of `h`.
    pub fn hex_top_left(&self, h: Hex) -> (i32, i32) {
        let s = self.scale;
        (self.origin.0 + s * (COL_STEP * h.q + COL_STEP / 2 * h.r), self.origin.1 + s * ROW_STEP * h.r)
    }

    /// Screen pixel of the centre of the sprite of `h` (a whole number of pixels).
    pub fn hex_center(&self, h: Hex) -> (i32, i32) {
        let (x, y) = self.hex_top_left(h);
        (x + TILE / 2 * self.scale, y + TILE / 2 * self.scale)
    }

    /// The size of one sprite on the screen, in pixels.
    pub fn sprite_size(&self) -> i32 {
        TILE * self.scale
    }

    /// The hex under screen point `(x, y)`. The answer can be off the map; the caller checks.
    /// It matches the sprite hex mask: every opaque pixel of a tile maps back to its hex.
    pub fn pixel_to_hex(&self, x: f32, y: f32) -> Hex {
        let s = self.scale as f32;
        // Map pixels relative to the centre of hex (0, 0).
        let mx = (x - self.origin.0 as f32) / s - (TILE / 2) as f32;
        let my = (y - self.origin.1 as f32) / s - (TILE / 2) as f32;
        let r = my / ROW_STEP as f32;
        let q = mx / COL_STEP as f32 - r / 2.0;
        cube_round(q, r)
    }
}

/// Rounds fractional axial coordinates to the nearest hex (cube rounding).
pub fn cube_round(q: f32, r: f32) -> Hex {
    let s = -q - r;
    let (mut rq, mut rr, rs) = (q.round(), r.round(), s.round());
    let (dq, dr, ds) = ((rq - q).abs(), (rr - r).abs(), (rs - s).abs());
    if dq > dr && dq > ds {
        rq = -rr - rs;
    } else if dr > ds {
        rr = -rq - rs;
    }
    Hex::new(rq as i32, rr as i32)
}

/// Converts a screen point (top-left origin, y down) of a `width` x `height` screen into Bevy 2D
/// world coordinates (centre origin, y up), for a camera at the origin with scale 1.
pub fn screen_to_world(x: f32, y: f32, width: f32, height: f32) -> (f32, f32) {
    (x - width / 2.0, height / 2.0 - y)
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::Game;
    use brassblight_sprites::sprites::in_hex_mask;

    fn all_hexes(radius: i32) -> Vec<Hex> {
        let mut out = Vec::new();
        for q in -radius..=radius {
            for r in (-radius).max(-q - radius)..=radius.min(-q + radius) {
                out.push(Hex::new(q, r));
            }
        }
        out
    }

    #[test]
    fn hex_to_pixel() {
        let l = Layout { scale: 3, origin: (100, 200) };
        assert_eq!(l.hex_top_left(Hex::new(0, 0)), (100, 200));
        // One step in q: 16 map pixels to the right.
        assert_eq!(l.hex_top_left(Hex::new(1, 0)), (100 + 48, 200));
        // One step in r: half a hex to the right and 12 map pixels down.
        assert_eq!(l.hex_top_left(Hex::new(0, 1)), (100 + 24, 200 + 36));
        assert_eq!(l.hex_top_left(Hex::new(-1, 1)), (100 - 24, 200 + 36));
        assert_eq!(l.hex_center(Hex::new(0, 0)), (124, 224));
        assert_eq!(l.sprite_size(), 48);
        // The same columns as the text map: x grows with 2q + r.
        for h in all_hexes(6) {
            let (x, _) = l.hex_top_left(h);
            assert_eq!(x - 100, 8 * 3 * (2 * h.q + h.r), "{h}");
        }
    }

    #[test]
    fn hex_to_pixel_and_back() {
        // The whole game map (radius 12, 469 hexes).
        assert_eq!(all_hexes(Game::MAP_RADIUS).len(), 469);
        for scale in [1, 2, 3, 5] {
            let l = Layout { scale, origin: (317, 45) };
            for h in all_hexes(Game::MAP_RADIUS) {
                let (cx, cy) = l.hex_center(h);
                assert_eq!(l.pixel_to_hex(cx as f32, cy as f32), h, "scale {scale}, centre of {h}");
                // Every pixel of the hex mask maps back to the hex: picking matches the drawing.
                let (tx, ty) = l.hex_top_left(h);
                for py in 0..TILE {
                    for px in 0..TILE {
                        if !in_hex_mask(px as usize, py as usize) {
                            continue;
                        }
                        let x = (tx + px * scale) as f32 + scale as f32 / 2.0;
                        let y = (ty + py * scale) as f32 + scale as f32 / 2.0;
                        assert_eq!(l.pixel_to_hex(x, y), h, "scale {scale}, pixel ({px}, {py}) of {h}");
                    }
                }
            }
        }
    }

    #[test]
    fn neighbours_touch_without_overlap() {
        // Pixels of the mask of a hex and of each neighbour never share a screen pixel.
        let l = Layout { scale: 1, origin: (0, 0) };
        let pixels = |h: Hex| {
            let (tx, ty) = l.hex_top_left(h);
            let mut v = Vec::new();
            for py in 0..TILE {
                for px in 0..TILE {
                    if in_hex_mask(px as usize, py as usize) {
                        v.push((tx + px, ty + py));
                    }
                }
            }
            v
        };
        let centre = pixels(Hex::new(0, 0));
        for n in Hex::new(0, 0).neighbors() {
            let other = pixels(n);
            assert!(centre.iter().all(|p| !other.contains(p)), "{n}");
        }
    }

    #[test]
    fn fit_picks_the_largest_integer_scale() {
        // Radius 6: 208 x 160 map pixels.
        assert_eq!(map_pixel_size(6), (208, 160));
        let l = Layout::fit(6, 16, 16, 632, 768);
        assert_eq!(l.scale, 3);
        // Centred: 4 pixels of room left and right, 144 above and below.
        let (left, top) = l.hex_top_left(Hex::new(-6, 0));
        assert_eq!(left, 16 + 4);
        let (_, top_row) = l.hex_top_left(Hex::new(0, -6));
        assert_eq!(top_row, 16 + 144);
        assert_eq!(top, 16 + 144 + 6 * 12 * 3);
        // Too small an area still gives scale 1.
        assert_eq!(Layout::fit(6, 0, 0, 10, 10).scale, 1);
    }

    #[test]
    fn fit_scale_for_the_game_map() {
        // Radius 12: 400 x 304 map pixels.
        assert_eq!(map_pixel_size(Game::MAP_RADIUS), (400, 304));
        // The map area of the 1600 x 900 screen: scale 2 (800 x 608 screen pixels).
        let (_, _, w, h) = crate::map_area();
        assert_eq!(fit_scale(Game::MAP_RADIUS, w, h), 2);
        let (mw, mh) = map_pixel_size(Game::MAP_RADIUS);
        assert!(mw * 2 <= w && mh * 2 <= h);
        // Scale 3 would not fit.
        assert!(mw * 3 > w || mh * 3 > h);
        // Exactly at the limit, and one pixel short of it.
        assert_eq!(fit_scale(12, 800, 608), 2);
        assert_eq!(fit_scale(12, 799, 608), 1);
        assert_eq!(fit_scale(12, 800, 607), 1);
        assert_eq!(fit_scale(12, 10, 10), 1);
        assert_eq!(fit_scale(6, 632, 768), 3);
    }

    #[test]
    fn world_coordinates() {
        assert_eq!(screen_to_world(0.0, 0.0, 1280.0, 800.0), (-640.0, 400.0));
        assert_eq!(screen_to_world(640.0, 400.0, 1280.0, 800.0), (0.0, 0.0));
        assert_eq!(screen_to_world(1280.0, 800.0, 1280.0, 800.0), (640.0, -400.0));
    }
}
