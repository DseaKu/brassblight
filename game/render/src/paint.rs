//! The HUD, the menus and the tooltips as a list of simple shapes. The renderer draws them without a decision, so
//! tests can check the places and the texts without a window.

use crate::frame::Frame;
use crate::layout::Rect;
use crate::panel::Style;
use crate::rows::{CHAR_W, wrap};

/// The font sizes of the HUD, in points.
pub const SMALL: f32 = 11.0;
pub const NORMAL: f32 = 12.0;
pub const LARGE: f32 = 13.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// A solid rectangle: the palette key and the opacity.
    Fill(char, f32),
    /// A sprite with this id.
    Sprite(&'static str),
    /// One row of text from the top-left corner of the rectangle: the font size in pixels and the palette key.
    Text { text: String, size: f32, key: char },
    /// An arrow in the middle of the rectangle: its direction in radians (0 = right, clockwise) and the palette key.
    Arrow(f32, char),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Paint {
    pub rect: Rect,
    pub shape: Shape,
}

/// The palette key of a text style.
pub fn style_key(style: Style) -> char {
    match style {
        Style::Title | Style::Accent | Style::Warning => 'B',
        Style::Heading | Style::Squad => 'T',
        Style::Normal => 'w',
        Style::Dim => 's',
        Style::Good => 'G',
        Style::Bad | Style::Damage => 'C',
        Style::Enemy => 'P',
    }
}

/// Collects shapes. Each shape is above the shapes before it. Sizes are in points, places in pixels.
pub struct Canvas {
    pub frame: Frame,
    pub paints: Vec<Paint>,
}

impl Canvas {
    pub fn new(frame: Frame) -> Canvas {
        Canvas { frame, paints: Vec::new() }
    }

    pub fn fill(&mut self, rect: Rect, key: char, alpha: f32) {
        self.paints.push(Paint { rect, shape: Shape::Fill(key, alpha) });
    }

    pub fn sprite(&mut self, rect: Rect, id: &'static str) {
        self.paints.push(Paint { rect, shape: Shape::Sprite(id) });
    }

    pub fn arrow(&mut self, rect: Rect, angle: f32, key: char) {
        self.paints.push(Paint { rect, shape: Shape::Arrow(angle, key) });
    }

    /// Four lines around the inside of `rect`, `width` points wide.
    pub fn border(&mut self, rect: Rect, key: char, width: i32) {
        let t = self.frame.px(width).max(1);
        let Rect { x, y, w, h } = rect;
        for r in [
            Rect { x, y, w, h: t },
            Rect { x, y: y + h - t, w, h: t },
            Rect { x, y, w: t, h },
            Rect { x: x + w - t, y, w: t, h },
        ] {
            self.fill(r, key, 1.0);
        }
    }

    /// A dark box with a border.
    pub fn boxed(&mut self, rect: Rect, border: char) {
        self.fill(rect, 'k', 0.94);
        self.border(rect, border, 1);
    }

    /// The height of one row of text, in pixels.
    pub fn row_h(&self, size: f32) -> i32 {
        row_h(&self.frame, size)
    }

    /// The width of `text`, in pixels.
    pub fn text_w(&self, text: &str, size: f32) -> i32 {
        (text.chars().count() as f32 * size * self.frame.sf * CHAR_W).ceil() as i32
    }

    /// One row of text with its top-left corner at `(x, y)`.
    pub fn text(&mut self, x: i32, y: i32, size: f32, key: char, text: impl Into<String>) {
        let text = text.into();
        let rect = Rect { x, y, w: self.text_w(&text, size), h: self.row_h(size) };
        self.paints.push(Paint { rect, shape: Shape::Text { text, size: size * self.frame.sf, key } });
    }

    /// One row of text in the middle of `rect` from left to right, with its top at `y`.
    pub fn centered(&mut self, rect: Rect, y: i32, size: f32, key: char, text: &str) {
        self.text(rect.x + (rect.w - self.text_w(text, size)) / 2, y, size, key, text);
    }

    /// The rows of `rows` below each other. Each row has its palette key.
    pub fn rows(&mut self, x: i32, y: i32, size: f32, rows: Vec<(String, char)>) {
        let h = self.row_h(size);
        for (i, (text, key)) in rows.into_iter().enumerate() {
            self.text(x, y + h * i as i32, size, key, text);
        }
    }
}

/// The height of one row of text with the font size `size` (points), in pixels.
pub fn row_h(frame: &Frame, size: f32) -> i32 {
    (size * frame.sf * 1.2).ceil() as i32
}

/// The characters of the font size `size` (points) that fit in `w` pixels.
pub fn cols(frame: &Frame, w: i32, size: f32) -> usize {
    ((w as f32 / (size * frame.sf * CHAR_W)) as usize).max(4)
}

/// Wraps texts to `w` pixels.
pub fn wrapped(frame: &Frame, w: i32, size: f32, lines: &[(String, char)]) -> Vec<(String, char)> {
    let cols = cols(frame, w, size);
    lines.iter().flat_map(|(text, key)| wrap(text, cols).into_iter().map(|row| (row, *key))).collect()
}

/// The first place for a box of `size` next to `anchor` (below, above, right, left) that is completely in `area`.
/// Without such a place, the box is at the bottom of the area.
pub fn place_near(anchor: Rect, size: (i32, i32), gap: i32, area: Rect) -> Rect {
    let (w, h) = size;
    let (mid_x, mid_y) = (anchor.x + (anchor.w - w) / 2, anchor.y + (anchor.h - h) / 2);
    let below = Rect { x: mid_x, y: anchor.y + anchor.h + gap, w, h };
    let above = Rect { y: anchor.y - gap - h, ..below };
    let right = Rect { x: anchor.x + anchor.w + gap, y: mid_y, w, h };
    let left = Rect { x: anchor.x - gap - w, ..right };
    [below, above, right, left]
        .into_iter()
        .map(|r| r.moved_into(&area))
        .find(|r| area.contains(r) && !r.overlaps(&anchor))
        .unwrap_or_else(|| Rect { y: area.y + area.h - h, ..below }.moved_into(&area))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_box_near_an_anchor_stays_in_the_area_and_does_not_hide_the_anchor() {
        let area = Rect { x: 0, y: 0, w: 1000, h: 600 };
        for (x, y) in [(0, 0), (960, 0), (0, 560), (960, 560), (500, 300)] {
            let anchor = Rect { x, y, w: 40, h: 40 };
            let r = place_near(anchor, (300, 200), 8, area);
            assert!(area.contains(&r) && !r.overlaps(&anchor), "{anchor:?}: {r:?}");
        }
    }

    #[test]
    fn a_wrapped_text_fits_in_its_width() {
        for sf in [1.0, 2.0] {
            let frame = Frame::new(1920, 1080, sf);
            let text = "The first enemy that completes a move to this hex takes 6 damage.".to_string();
            let mut canvas = Canvas::new(frame);
            let rows = wrapped(&frame, 200, NORMAL, &[(text, 'w')]);
            assert!(rows.len() > 1);
            canvas.rows(0, 0, NORMAL, rows);
            assert!(canvas.paints.iter().all(|p| p.rect.w <= 200), "{:?}", canvas.paints);
        }
    }
}
