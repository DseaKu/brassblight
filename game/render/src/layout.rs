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

/// The font size of a threat label, in points.
pub const LABEL_FONT: f32 = 12.0;
/// The height of the box of a threat label, in points.
pub const LABEL_H: i32 = 16;
/// The width of one character of a threat label (Fira Mono: 0.6 of the font size), rounded up, in points.
const LABEL_CHAR_W: i32 = 8;
/// The free space between a threat label and a mark of a unit, in screen pixels.
const LABEL_GAP: i32 = 1;
/// How far a threat label can move away from its line on each axis, in map pixels. This area is larger
/// than all marks and labels of a full map together, so a free place always exists.
const LABEL_REACH: i32 = 48;
/// The number of places on each side of the middle that a threat label tries on each axis.
const LABEL_STEPS: i32 = 96;

/// A rectangle in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    /// True when the two rectangles share at least one pixel.
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.x < other.x + other.w && other.x < self.x + self.w && self.y < other.y + other.h && other.y < self.y + self.h
    }

    /// The rectangle with `by` more pixels on each side.
    pub fn grown(&self, by: i32) -> Rect {
        Rect { x: self.x - by, y: self.y - by, w: self.w + 2 * by, h: self.h + 2 * by }
    }

    /// True for a point in the rectangle.
    pub fn has(&self, x: f32, y: f32) -> bool {
        x >= self.x as f32 && x < (self.x + self.w) as f32 && y >= self.y as f32 && y < (self.y + self.h) as f32
    }

    /// True when `other` is completely in this rectangle.
    pub fn contains(&self, other: &Rect) -> bool {
        other.x >= self.x
            && other.y >= self.y
            && other.x + other.w <= self.x + self.w
            && other.y + other.h <= self.y + self.h
    }

    /// The rectangle moved into `area`. When it is larger than the area, its top-left corner is in the area.
    pub fn moved_into(&self, area: &Rect) -> Rect {
        let x = self.x.min(area.x + area.w - self.w).max(area.x);
        let y = self.y.min(area.y + area.h - self.h).max(area.y);
        Rect { x, y, ..*self }
    }
}

/// The size in map pixels (scale 1) of a hexagon-shaped map of `radius`: `(32R + 16, 24R + 16)`.
pub fn map_pixel_size(radius: i32) -> (i32, i32) {
    (2 * COL_STEP * radius + TILE, 2 * ROW_STEP * radius + TILE)
}

/// Where the map is drawn on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Integer pixel scale (1 map pixel = `scale` x `scale` screen pixels).
    pub scale: i32,
    /// Screen pixel of the top-left corner of the sprite of hex (0, 0).
    pub origin: (i32, i32),
    /// The pixels of one point, for the size of the threat labels.
    pub sf: f32,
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
        Layout { scale, origin: (left + COL_STEP * radius * scale, top + ROW_STEP * radius * scale), sf: 1.0 }
    }

    /// The rectangle around a map of `radius`.
    pub fn bounds(&self, radius: i32) -> Rect {
        let (w, h) = map_pixel_size(radius);
        let (x, y) = (self.origin.0 - COL_STEP * radius * self.scale, self.origin.1 - ROW_STEP * radius * self.scale);
        Rect { x, y, w: w * self.scale, h: h * self.scale }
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

    /// The full sprite of a unit on `h`.
    pub fn sprite_box(&self, h: Hex) -> Rect {
        let ((x, y), size) = (self.hex_top_left(h), self.sprite_size());
        Rect { x, y, w: size, h: size }
    }

    /// The HP bar of a unit on `h`, at the top of the sprite.
    pub fn hp_bar(&self, h: Hex) -> Rect {
        let ((x, y), s) = (self.hex_top_left(h), self.scale);
        Rect { x: x + 2 * s, y, w: 12 * s, h: 2 * s }
    }

    /// The glyph of a unit on `h`: top-left corner under the HP bar. The unit sprites leave it free.
    pub fn glyph_box(&self, h: Hex) -> Rect {
        let ((x, y), s) = (self.hex_top_left(h), self.scale);
        Rect { x, y: y + 2 * s, w: 4 * s, h: 4 * s }
    }

    /// The mark of an open mutation offer of a unit on `h`: top-right corner under the HP bar.
    pub fn offer_mark(&self, h: Hex) -> Rect {
        let ((x, y), s) = (self.hex_top_left(h), self.scale);
        Rect { x: x + 10 * s, y: y + 2 * s, w: 7 * s, h: 7 * s }
    }

    /// The boxes of the threat labels, in the order of `labels`. Each label has the hexes at the two ends
    /// of its threat line and the number of its characters. `units` has the hex of each drawn unit, and
    /// `true` for a unit with an offer mark.
    ///
    /// A label takes the free place that is nearest to the middle of its line. A free place covers no sprite
    /// of a unit, no HP bar, no glyph, no offer mark and no label before it. When no such place is in reach,
    /// the label can cover a part of a sprite, but still no mark and no label.
    pub fn threat_labels(&self, labels: &[(Hex, Hex, usize)], units: &[(Hex, bool)]) -> Vec<Rect> {
        let mut taken: Vec<Rect> = Vec::new();
        for (hex, offer) in units {
            taken.extend([self.hp_bar(*hex), self.glyph_box(*hex)].map(|r| r.grown(LABEL_GAP)));
            if *offer {
                taken.push(self.offer_mark(*hex).grown(LABEL_GAP));
            }
        }
        let sprites: Vec<Rect> = units.iter().map(|(hex, _)| self.sprite_box(*hex)).collect();
        // At a large scale the places are more than 1 pixel apart, so that their number stays the same.
        let step = (LABEL_REACH * self.scale / LABEL_STEPS).max(1);
        let reach = -LABEL_STEPS..=LABEL_STEPS;
        let mut offsets: Vec<(i32, i32)> =
            reach.clone().flat_map(|dy| reach.clone().map(move |dx| (dx * step, dy * step))).collect();
        let (char_w, label_h) = ((LABEL_CHAR_W as f32 * self.sf).ceil() as i32, (LABEL_H as f32 * self.sf).ceil() as i32);
        // Equal distances: the lower place first, then the right one.
        offsets.sort_by_key(|(dx, dy)| (dx * dx + dy * dy, -dy, -dx));
        labels
            .iter()
            .map(|(from, to, chars)| {
                let ((ax, ay), (bx, by)) = (self.hex_center(*from), self.hex_center(*to));
                let w = *chars as i32 * char_w + 4;
                let middle = Rect { x: (ax + bx - w) / 2, y: (ay + by - label_h) / 2, w, h: label_h };
                let free = |r: &Rect| !taken.iter().any(|t| t.overlaps(r));
                let mut places = offsets.iter().map(|(dx, dy)| Rect { x: middle.x + dx, y: middle.y + dy, ..middle });
                let place = places
                    .clone()
                    .find(|r| free(r) && !sprites.iter().any(|s| s.overlaps(r)))
                    .or_else(|| places.find(free))
                    .unwrap_or(middle);
                taken.push(place);
                place
            })
            .collect()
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
        let l = Layout { scale: 3, origin: (100, 200), sf: 1.0 };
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
            let l = Layout { scale, origin: (317, 45), sf: 1.0 };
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
        let l = Layout { scale: 1, origin: (0, 0), sf: 1.0 };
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
        // Exactly at the limit, and one pixel short of it.
        assert_eq!(fit_scale(12, 800, 608), 2);
        assert_eq!(fit_scale(12, 799, 608), 1);
        assert_eq!(fit_scale(12, 800, 607), 1);
        assert_eq!(fit_scale(12, 10, 10), 1);
        assert_eq!(fit_scale(6, 632, 768), 3);
    }

    /// Checks that the labels cover no mark of a unit and no other label.
    fn assert_labels_are_free(l: &Layout, labels: &[Rect], units: &[(Hex, bool)]) {
        for (i, label) in labels.iter().enumerate() {
            for (hex, offer) in units {
                assert!(!label.overlaps(&l.hp_bar(*hex)), "HP bar on {hex}: {label:?}");
                assert!(!label.overlaps(&l.glyph_box(*hex)), "glyph on {hex}: {label:?}");
                assert!(!offer || !label.overlaps(&l.offer_mark(*hex)), "offer mark on {hex}: {label:?}");
            }
            assert!(labels[..i].iter().all(|other| !label.overlaps(other)), "{labels:?}");
        }
    }

    #[test]
    fn rects_overlap_only_with_a_shared_pixel() {
        let r = Rect { x: 10, y: 10, w: 5, h: 5 };
        assert!(r.overlaps(&r) && r.overlaps(&Rect { x: 14, y: 14, w: 9, h: 9 }));
        assert!(!r.overlaps(&Rect { x: 15, ..r }) && !r.overlaps(&Rect { y: 5, ..r }));
    }

    /// The map in the smallest window, in the default screenshot and on a screen with 2 pixels for each point.
    fn layouts() -> [Layout; 3] {
        [(1280, 720, 1.0), (1920, 1080, 1.0), (3024, 1800, 2.0)].map(|(w, h, sf)| crate::Frame::new(w, h, sf).map_layout())
    }

    #[test]
    fn threat_labels_cover_no_mark_of_adjacent_units() {
        layouts().iter().for_each(check_labels_of_adjacent_units);
    }

    fn check_labels_of_adjacent_units(l: &Layout) {
        let target = Hex::new(0, 0);
        for enemy in target.neighbors() {
            // The two units alone, then with a unit with an offer on each other hex around the target.
            let pair = vec![(target, true), (enemy, false)];
            let mut full = pair.clone();
            full.extend(target.neighbors().into_iter().filter(|h| *h != enemy).map(|h| (h, true)));
            for units in [pair, full] {
                let labels = l.threat_labels(&[(enemy, target, 3)], &units);
                assert_eq!(labels.len(), 1);
                assert_labels_are_free(l, &labels, &units);
            }
        }
        // Without a unit in the way the label is on the middle of its line.
        let (a, b) = (Hex::new(-3, 0), Hex::new(3, 0));
        let label = l.threat_labels(&[(a, b, 3)], &[(a, false), (b, true)])[0];
        assert_eq!((label.x + label.w / 2, label.y + label.h / 2), l.hex_center(target));
    }

    #[test]
    fn threat_labels_cover_no_sprite_when_a_free_place_exists() {
        // The scale and the size of a label in the smallest window.
        let l = layouts()[0];
        let target = Hex::new(0, 0);
        let around = target.neighbors();
        // One enemy, then all six around the target.
        for count in [1, 2, 6] {
            let mut units: Vec<(Hex, bool)> = around[..count].iter().map(|h| (*h, false)).collect();
            units.push((target, true));
            let lines: Vec<(Hex, Hex, usize)> = around[..count].iter().map(|h| (*h, target, 3)).collect();
            let labels = l.threat_labels(&lines, &units);
            assert_labels_are_free(&l, &labels, &units);
            for (hex, _) in &units {
                assert!(labels.iter().all(|r| !r.overlaps(&l.sprite_box(*hex))), "{count} enemies, {hex}: {labels:?}");
            }
        }
        // Units on all hexes in reach without (0, 0), and a label that is longer than this hole: no place
        // without a sprite exists. The present rule stays: the label covers no mark.
        let units: Vec<(Hex, bool)> = all_hexes(9).into_iter().filter(|h| *h != target).map(|h| (h, false)).collect();
        let labels = l.threat_labels(&[(Hex::new(1, 0), Hex::new(-1, 0), 5)], &units);
        assert_labels_are_free(&l, &labels, &units);
        assert!(units.iter().any(|(h, _)| labels[0].overlaps(&l.sprite_box(*h))), "{labels:?}");
    }

    #[test]
    fn two_enemies_with_the_same_target_have_separate_labels() {
        layouts().iter().for_each(check_two_labels);
    }

    fn check_two_labels(l: &Layout) {
        let target = Hex::new(0, 0);
        let around = target.neighbors();
        for (i, a) in around.iter().enumerate() {
            for b in &around[i + 1..] {
                let units = [(target, true), (*a, false), (*b, false)];
                let labels = l.threat_labels(&[(*a, target, 3), (*b, target, 3)], &units);
                assert_eq!(labels.len(), 2);
                assert_labels_are_free(l, &labels, &units);
            }
        }
        // The same line two times, and six enemies around one target.
        let same = [(around[0], target, 3); 2];
        assert_labels_are_free(l, &l.threat_labels(&same, &[(target, true)]), &[(target, true)]);
        let mut units: Vec<(Hex, bool)> = around.iter().map(|h| (*h, false)).collect();
        units.push((target, true));
        let lines: Vec<(Hex, Hex, usize)> = around.iter().map(|h| (*h, target, 3)).collect();
        assert_labels_are_free(l, &l.threat_labels(&lines, &units), &units);
    }

    #[test]
    fn world_coordinates() {
        assert_eq!(screen_to_world(0.0, 0.0, 1280.0, 800.0), (-640.0, 400.0));
        assert_eq!(screen_to_world(640.0, 400.0, 1280.0, 800.0), (0.0, 0.0));
        assert_eq!(screen_to_world(1280.0, 800.0, 1280.0, 800.0), (640.0, -400.0));
    }
}
