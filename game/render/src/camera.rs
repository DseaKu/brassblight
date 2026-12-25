//! The camera of the map: its scale and the place that it looks at. `Camera::layout` gives the places of the hexes
//! for the drawing and for the mouse, so both always agree.
//!
//! The camera has a fixed list of scale steps. The first step shows the full map between the bars and the columns of
//! the HUD. The scale is always a whole number of pixels.

use crate::frame::Frame;
use crate::layout::{COL_STEP, Layout, ROW_STEP, TILE, map_pixel_size};
use brassblight_core::{Game, Hex};

/// The scale of each step, as a multiple of the scale that shows the full map.
const FACTORS: [f32; 6] = [1.0, 4.0 / 3.0, 5.0 / 3.0, 2.0, 2.5, 3.0];
/// The number of scale steps.
pub const STEPS: usize = FACTORS.len();
/// The step at the start of the program.
const START_STEP: usize = 2;
/// How far the border of a large map can move into the space between the HUD parts, in points. The arrows at the
/// window edge then hide no hex.
const MARGIN: i32 = 40;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    /// The scale step: 0 shows the full map.
    step: usize,
    /// The place of the map in the middle of the window: map pixels from the centre of hex (0, 0).
    center: (f32, f32),
}

impl Default for Camera {
    fn default() -> Camera {
        Camera { step: START_STEP, center: (0.0, 0.0) }
    }
}

/// The largest scale that shows the full map between the bars and the columns.
fn full_scale(frame: &Frame) -> i32 {
    frame.map_layout().scale
}

/// The scale of a step.
fn scale_of(frame: &Frame, step: usize) -> i32 {
    ((full_scale(frame) as f32 * FACTORS[step.min(STEPS - 1)]).round() as i32).max(1)
}

/// The limits of the start of the map on one axis, for a space from `start` with the length `space`: a small map is in
/// the middle, and a large map always fills the space (without the margin).
fn limits(start: i32, space: i32, map: i32, margin: i32) -> (i32, i32) {
    if map <= space {
        let middle = start + (space - map) / 2;
        (middle, middle)
    } else {
        (start + space - map - margin, start + margin)
    }
}

impl Camera {
    pub fn scale(&self, frame: &Frame) -> i32 {
        scale_of(frame, self.step)
    }

    /// The middle of the space between the bars, in pixels.
    fn anchor(frame: &Frame) -> (f32, f32) {
        let m = frame.middle();
        ((m.x * 2 + m.w) as f32 / 2.0, (m.y * 2 + m.h) as f32 / 2.0)
    }

    /// The places of the hexes on the screen.
    pub fn layout(&self, frame: &Frame) -> Layout {
        let (scale, (ax, ay)) = (self.scale(frame), Camera::anchor(frame));
        let place = |anchor: f32, center: f32| (anchor - (center + (TILE / 2) as f32) * scale as f32).round() as i32;
        Layout { scale, origin: (place(ax, self.center.0), place(ay, self.center.1)), sf: frame.sf }
    }

    /// Puts the point `(mx, my)` of the map (map pixels from the centre of hex (0, 0)) at the point `(x, y)` of the
    /// window.
    fn put(&mut self, frame: &Frame, (mx, my): (f32, f32), (x, y): (f32, f32)) {
        let (scale, (ax, ay)) = (self.scale(frame) as f32, Camera::anchor(frame));
        self.center = (mx + (ax - x) / scale, my + (ay - y) / scale);
    }

    /// Moves the camera back into its limits. An open panel gives more space, so that the player can see the hexes
    /// behind it. The map does not move when the panel opens.
    pub fn clamp(&mut self, frame: &Frame, panel_open: bool) {
        let layout = self.layout(frame);
        let (w, h) = map_pixel_size(Game::MAP_RADIUS);
        let (w, h) = (w * layout.scale, h * layout.scale);
        let (closed, margin) = (frame.clear_area(false), frame.px(MARGIN));
        let (mut low, mut high) = limits(closed.x, closed.w, w, margin);
        if panel_open {
            let open = frame.clear_area(true);
            let (open_low, open_high) = limits(open.x, open.w, w, margin);
            (low, high) = (low.min(open_low), high.max(open_high));
        }
        let (top, bottom) = limits(closed.y, closed.h, h, margin);
        let map = layout.bounds(Game::MAP_RADIUS);
        let (x, y) = (map.x.clamp(low, high), map.y.clamp(top, bottom));
        // Only a real correction changes the exact position, so that a slow drag loses nothing.
        let (ax, ay) = Camera::anchor(frame);
        let center = |anchor: f32, start: i32, step: i32| {
            (anchor - start as f32) / layout.scale as f32 - (step * Game::MAP_RADIUS + TILE / 2) as f32
        };
        if x != map.x {
            self.center.0 = center(ax, x, COL_STEP);
        }
        if y != map.y {
            self.center.1 = center(ay, y, ROW_STEP);
        }
    }

    /// Puts `hex` in the middle of the space between the HUD parts, as far as the limits allow it.
    pub fn center_on(&mut self, hex: Hex, frame: &Frame, panel_open: bool) {
        let area = frame.clear_area(panel_open);
        let point = (COL_STEP * hex.q + COL_STEP / 2 * hex.r, ROW_STEP * hex.r);
        let middle = ((area.x * 2 + area.w) as f32 / 2.0, (area.y * 2 + area.h) as f32 / 2.0);
        self.put(frame, (point.0 as f32, point.1 as f32), middle);
        self.clamp(frame, panel_open);
    }

    /// The map follows the mouse by `(dx, dy)` pixels.
    pub fn drag(&mut self, dx: f32, dy: f32, frame: &Frame, panel_open: bool) {
        let scale = self.scale(frame) as f32;
        self.center = (self.center.0 - dx / scale, self.center.1 - dy / scale);
        self.clamp(frame, panel_open);
    }

    /// Changes the scale by `steps` steps; more than 0 is larger. The place of the map at the point `at` (pixels) stays
    /// there, as far as the limits allow it. Steps with the same scale count as one step.
    pub fn zoom(&mut self, steps: i32, at: (f32, f32), frame: &Frame, panel_open: bool) {
        let old = self.layout(frame);
        let place = |v: f32, origin: i32| (v - origin as f32) / old.scale as f32 - (TILE / 2) as f32;
        let point = (place(at.0, old.origin.0), place(at.1, old.origin.1));
        for _ in 0..steps.unsigned_abs() {
            let before = self.scale(frame);
            while self.scale(frame) == before {
                let next = if steps > 0 { self.step + 1 } else { self.step.wrapping_sub(1) };
                if next >= STEPS {
                    break;
                }
                self.step = next;
            }
        }
        self.put(frame, point, at);
        self.clamp(frame, panel_open);
    }

    /// The smallest scale: the full map.
    pub fn show_all(&mut self, frame: &Frame, panel_open: bool) {
        self.step = 0;
        self.clamp(frame, panel_open);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sizes of the acceptance criteria, also with the other scale factor.
    fn frames() -> [Frame; 5] {
        [(1280, 720, 1.0), (1920, 1080, 1.0), (3024, 1800, 1.0), (3024, 1800, 2.0), (2560, 1440, 2.0)]
            .map(|(w, h, sf)| Frame::new(w, h, sf))
    }

    fn at_step(frame: &Frame, step: usize) -> Camera {
        let mut c = Camera { step, ..Camera::default() };
        c.clamp(frame, false);
        c
    }

    fn some_hexes() -> [Hex; 9] {
        [(0, 0), (12, 0), (-12, 0), (0, -12), (0, 12), (12, -12), (-12, 12), (5, -9), (-7, 3)].map(|(q, r)| Hex::new(q, r))
    }

    #[test]
    fn the_start_scale_is_1_5_to_2_times_the_full_map() {
        for (frame, full, start) in [(frames()[0], 2, 3), (frames()[1], 3, 5), (frames()[3], 5, 8)] {
            assert_eq!((full_scale(&frame), Camera::default().scale(&frame)), (full, start), "{frame:?}");
        }
        for frame in frames() {
            let part = Camera::default().scale(&frame) as f32 / full_scale(&frame) as f32;
            assert!((1.5..=2.0).contains(&part), "{frame:?}: {part}");
        }
    }

    #[test]
    fn the_smallest_scale_shows_the_full_map_between_the_bars() {
        for frame in frames() {
            // Also after a drag and at a hex at the border.
            let mut c = Camera::default();
            c.center_on(Hex::new(12, 0), &frame, false);
            c.zoom(-20, (100.0, 100.0), &frame, false);
            c.drag(500.0, -700.0, &frame, false);
            let map = c.layout(&frame).bounds(Game::MAP_RADIUS);
            assert!(frame.middle().contains(&map) && frame.clear_area(false).contains(&map), "{frame:?}: {map:?}");
            let mut all = Camera::default();
            all.show_all(&frame, false);
            assert_eq!(all.layout(&frame), c.layout(&frame));
        }
    }

    #[test]
    fn the_camera_stays_inside_its_limits() {
        for frame in frames() {
            for step in 0..STEPS {
                for panel in [false, true] {
                    for (dx, dy) in [(1e5, 0.0), (-1e5, 0.0), (0.0, 1e5), (0.0, -1e5), (-1e5, 1e5), (1e5, -1e5)] {
                        let mut c = at_step(&frame, step);
                        c.drag(dx, dy, &frame, panel);
                        let map = c.layout(&frame).bounds(Game::MAP_RADIUS);
                        let area = frame.clear_area(panel);
                        let margin = frame.px(MARGIN);
                        // A map that is larger than the space fills it, without the margin.
                        if map.w > area.w && dx < 0.0 {
                            assert!((map.x + map.w - (area.x + area.w)).abs() <= margin, "{frame:?} {step}: {map:?}");
                        }
                        if map.h > area.h {
                            assert!(map.y <= area.y + margin && map.y + map.h >= area.y + area.h - margin, "{frame:?} {step}: {map:?}");
                        }
                        // A part of the map is always in the space.
                        assert!(map.overlaps(&frame.clear_area(false)), "{frame:?} {step} {panel}: {map:?}");
                        // The limits are stable: a second correction moves nothing.
                        let before = c.layout(&frame);
                        c.clamp(&frame, panel);
                        assert_eq!(c.layout(&frame), before);
                    }
                }
            }
        }
    }

    #[test]
    fn each_hex_can_come_into_the_free_space() {
        for frame in frames() {
            for step in 0..STEPS {
                for panel in [false, true] {
                    for hex in some_hexes() {
                        let mut c = at_step(&frame, step);
                        c.center_on(hex, &frame, panel);
                        let (hex_box, area) = (c.layout(&frame).sprite_box(hex), frame.clear_area(panel));
                        assert!(area.contains(&hex_box), "{frame:?} {step} {panel} {hex}: {hex_box:?} {area:?}");
                    }
                }
            }
        }
        // A hex far from the border is exactly in the middle.
        let frame = frames()[1];
        let mut c = Camera::default();
        c.center_on(Hex::new(2, -1), &frame, false);
        let ((x, y), area) = (c.layout(&frame).hex_center(Hex::new(2, -1)), frame.clear_area(false));
        assert!((x - area.x - area.w / 2).abs() <= 1 && (y - area.y - area.h / 2).abs() <= 1);
    }

    #[test]
    fn a_point_gives_the_correct_hex_for_each_scale_and_a_moved_camera() {
        for frame in frames() {
            for step in 0..STEPS {
                for (dx, dy) in [(0.0, 0.0), (133.4, -71.9), (-900.0, 400.0)] {
                    let mut c = at_step(&frame, step);
                    c.drag(dx, dy, &frame, false);
                    let l = c.layout(&frame);
                    for hex in some_hexes() {
                        let (x, y) = l.hex_center(hex);
                        // The mouse gives points.
                        let (x, y) = frame.to_pixels(x as f32 / frame.sf, y as f32 / frame.sf);
                        assert_eq!(l.pixel_to_hex(x, y), hex, "{frame:?} {step}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_wheel_changes_the_scale_and_keeps_the_place_under_the_mouse() {
        for frame in frames() {
            let mut c = Camera::default();
            let hex = Hex::new(1, -1);
            let (x, y) = c.layout(&frame).hex_center(hex);
            let at = (x as f32, y as f32);
            let mut scales = vec![c.scale(&frame)];
            for _ in 0..STEPS {
                c.zoom(1, at, &frame, false);
                scales.push(c.scale(&frame));
                assert_eq!(c.layout(&frame).pixel_to_hex(at.0, at.1), hex, "{frame:?} {scales:?}");
            }
            // Each step is larger, up to the largest scale.
            let most = *scales.last().unwrap();
            assert!(scales.windows(2).all(|s| s[1] > s[0] || s[0] == most), "{scales:?}");
            assert_eq!(most, 3 * full_scale(&frame));
        }
    }

    #[test]
    fn many_short_moves_are_the_same_as_one_long_move() {
        let frame = frames()[1];
        let (mut slow, mut fast) = (Camera::default(), Camera::default());
        for _ in 0..100 {
            slow.drag(1.0, -0.5, &frame, false);
        }
        fast.drag(100.0, -50.0, &frame, false);
        let (a, b) = (slow.layout(&frame).origin, fast.layout(&frame).origin);
        assert!((a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1, "{a:?} {b:?}");
    }
}
