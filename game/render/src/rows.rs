//! Lines of text on fixed rows. The renderer draws each row at its own position, and a click finds the
//! row under the mouse with the same numbers, so the drawing and the click areas always agree.

use crate::MARGIN;
use crate::frame::Frame;
use crate::layout::Rect;
use crate::market::market_rows;
use crate::panel::Line;
use crate::session::{Screen, Session};
use crate::ship::{result_rows, ship_rows};

/// The width of one character of the default font of Bevy (Fira Mono), as a part of the font size.
pub const CHAR_W: f32 = 0.6;
/// Space between the border of an area and its text, in points.
const PAD_X: i32 = 10;
const PAD_Y: i32 = 8;

/// The characters and the rows that the screens of the ship need. `TextArea::full` always has space for them.
pub const FULL_COLS: usize = 184;
pub const FULL_ROWS: usize = 53;

/// An area of the screen for rows of text with one font size. All values are in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextArea {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub font_size: f32,
    /// The height of one row.
    pub row_h: i32,
    pad_x: i32,
    pad_y: i32,
}

impl TextArea {
    /// The text of the open panel of an expedition, in `area`.
    pub fn panel(frame: &Frame, area: Rect) -> TextArea {
        let Rect { x, y, w, h } = area;
        let (font_size, row_h) = (13.0 * frame.sf, frame.px(15));
        TextArea { x, y, w, h, font_size, row_h, pad_x: frame.px(PAD_X), pad_y: frame.px(PAD_Y) }
    }

    /// The ship screen and the result screen: the whole window. The text is as large as possible, but `FULL_COLS`
    /// characters and `FULL_ROWS` rows always fit.
    pub fn full(frame: &Frame) -> TextArea {
        let margin = frame.px(MARGIN);
        let (pad_x, pad_y) = (frame.px(PAD_X), frame.px(PAD_Y));
        let (w, h) = (frame.w - 2 * margin, frame.h - 2 * margin);
        let most_h = ((h - 2 * pad_y) / FULL_ROWS as i32).max(1);
        let by_width = (w - 2 * pad_x) as f32 / (FULL_COLS as f32 + 0.5) / CHAR_W;
        let font_size = by_width.min(most_h as f32 / 1.14).max(1.0);
        let row_h = ((font_size * 1.25).round() as i32).clamp(1, most_h);
        TextArea { x: margin, y: margin, w, h, font_size, row_h, pad_x, pad_y }
    }

    /// The number of characters that fit in one row.
    pub fn cols(&self) -> usize {
        ((self.w - 2 * self.pad_x) as f32 / (self.font_size * CHAR_W)) as usize
    }

    /// The number of rows that fit in the area.
    pub fn max_rows(&self) -> usize {
        ((self.h - 2 * self.pad_y) / self.row_h).max(0) as usize
    }

    /// The top-left corner of the text in row `i`.
    pub fn row_pos(&self, i: usize) -> (i32, i32) {
        (self.x + self.pad_x, self.y + self.pad_y + self.row_h * i as i32)
    }

    /// The row under a screen point. `None` outside the area. The row can be empty.
    pub fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        let inside = x >= self.x as f32 && x < (self.x + self.w) as f32;
        let row = ((y - (self.y + self.pad_y) as f32) / self.row_h as f32).floor();
        (inside && row >= 0.0 && row < self.max_rows() as f32).then_some(row as usize)
    }
}

/// The text area and the rows of the ship, the market and the result. `None` in an expedition: `hud` draws it.
pub fn screen_rows(session: &Session) -> Option<(TextArea, Vec<Line>)> {
    let full = TextArea::full(&session.frame);
    let rows = match session.screen() {
        Screen::Ship => ship_rows(session, &full),
        Screen::Market => market_rows(session, &full),
        Screen::Result => result_rows(session, &full),
        Screen::Expedition => return None,
    };
    Some((full, rows))
}

/// Splits `text` at spaces into rows of at most `cols` characters. The rows after the first one start
/// with two spaces. A word that is longer than a row is cut.
pub fn wrap(text: &str, cols: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest: Vec<char> = text.trim_end().chars().collect();
    while rest.len() > cols {
        let indent = rest.iter().take_while(|c| **c == ' ').count();
        let cut = (indent + 1..=cols).rev().find(|i| rest[*i] == ' ').unwrap_or(cols);
        let tail: String = rest[cut..].iter().collect();
        out.push(rest[..cut].iter().collect::<String>().trim_end().to_string());
        rest = format!("  {}", tail.trim_start()).chars().collect();
    }
    out.push(rest.into_iter().collect());
    out
}

/// Wraps the lines. Each row keeps the style and the click of its line.
pub fn wrap_lines(lines: &[Line], cols: usize) -> Vec<Line> {
    lines.iter().flat_map(|l| wrap(&l.text, cols).into_iter().map(|text| Line { text, ..l.clone() })).collect()
}

/// Cuts `rows` to at most `max` rows: first the last rows without the mark `Line::keep`, and only then the
/// last rows with it. The last row then says how many rows are missing.
pub fn cut_rows(rows: &mut Vec<Line>, max: usize) {
    if rows.len() > max && max > 0 {
        let hidden = rows.len() - (max - 1);
        for _ in 0..hidden {
            match rows.iter().rposition(|r| !r.keep) {
                Some(i) => drop(rows.remove(i)),
                None => drop(rows.pop()),
            }
        }
        rows.push(Line::new(format!("... {hidden} more rows do not fit here."), crate::panel::Style::Bad));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::Style;

    #[test]
    fn wrap_keeps_the_words_and_the_width() {
        assert_eq!(wrap("a  b", 10), ["a  b"]);
        assert_eq!(wrap("one two three four", 9), ["one two", "  three", "  four"]);
        assert_eq!(wrap("abcdefghij", 6), ["abcdef", "  ghij"]);
        assert_eq!(wrap("", 6), [""]);
    }

    #[test]
    fn cut_rows_says_how_many_rows_are_missing() {
        let mut rows = vec![Line::new("x", Style::Normal); 5];
        cut_rows(&mut rows, 5);
        assert_eq!(rows.len(), 5);
        cut_rows(&mut rows, 3);
        assert_eq!((rows.len(), rows[2].text.as_str()), (3, "... 3 more rows do not fit here."));
    }

    #[test]
    fn cut_rows_removes_the_rows_without_the_keep_mark_first() {
        let row = |text: &str, keep: bool| Line { keep, ..Line::new(text, Style::Normal) };
        let mut rows = vec![row("a", false), row("K", true), row("b", false), row("L", true), row("c", false)];
        cut_rows(&mut rows, 4);
        let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(texts, ["a", "K", "L", "... 2 more rows do not fit here."]);
        let mut rows = vec![row("K", true); 4];
        cut_rows(&mut rows, 2);
        assert_eq!((rows.len(), rows[1].text.as_str()), (2, "... 3 more rows do not fit here."));
    }

    #[test]
    fn rows_and_points_agree() {
        for (w, h, sf) in [(1280, 720, 1.0), (1920, 1080, 1.0), (3024, 1800, 2.0), (2000, 720, 1.0), (1280, 1500, 1.0)] {
            let frame = Frame::new(w, h, sf);
            check_area(TextArea::panel(&frame, frame.right_column(true)));
            let full = TextArea::full(&frame);
            assert!(full.cols() >= FULL_COLS && full.max_rows() >= FULL_ROWS, "{full:?}");
            assert!(full.row_h as f32 >= full.font_size * 1.1, "{full:?}");
            check_area(full);
        }
        let frame = Frame::default();
        assert_eq!(TextArea::panel(&frame, frame.right_column(true)).cols(), 74);
        // The text of the ship is larger than before (14 pixels in a window of 1600 x 900).
        assert!(TextArea::full(&frame).font_size > 16.0);
    }

    fn check_area(area: TextArea) {
        {
            for i in 0..area.max_rows() {
                let (x, y) = area.row_pos(i);
                assert_eq!(area.row_at(x as f32, y as f32), Some(i));
                assert_eq!(area.row_at(x as f32, (y + area.row_h - 1) as f32), Some(i));
                assert!(y + area.row_h <= area.y + area.h);
            }
            assert_eq!(area.row_at(area.x as f32 - 1.0, 100.0), None);
            assert_eq!(area.row_at(area.x as f32 + 1.0, 0.0), None);
        }
    }
}
