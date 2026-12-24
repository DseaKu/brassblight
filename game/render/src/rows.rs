//! Lines of text on fixed rows. The renderer draws each row at its own position, and a click finds the
//! row under the mouse with the same numbers, so the drawing and the click areas always agree.

use crate::market::market_rows;
use crate::panel::{Line, panel_rows};
use crate::session::{Screen, Session};
use crate::ship::{result_rows, ship_rows};
use crate::{MARGIN, SCREEN_H, SCREEN_W, panel_area};

/// The width of one character of the default font of Bevy (Fira Mono), as a part of the font size.
const CHAR_W: f32 = 0.6;
/// Space between the border of an area and its text, in pixels.
const PAD_X: i32 = 10;
const PAD_Y: i32 = 8;

/// An area of the screen for rows of text with one font size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextArea {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub font_size: f32,
    /// The height of one row.
    pub row_h: i32,
}

impl TextArea {
    /// The side panel of an expedition.
    pub fn panel() -> TextArea {
        let (x, y, w, h) = panel_area();
        TextArea { x, y, w, h, font_size: 13.0, row_h: 15 }
    }

    /// The ship screen and the result screen: the whole window.
    pub fn full() -> TextArea {
        let (w, h) = (SCREEN_W - 2 * MARGIN, SCREEN_H - 2 * MARGIN);
        TextArea { x: MARGIN, y: MARGIN, w, h, font_size: 14.0, row_h: 17 }
    }

    /// The number of characters that fit in one row.
    pub fn cols(&self) -> usize {
        ((self.w - 2 * PAD_X) as f32 / (self.font_size * CHAR_W)) as usize
    }

    /// The number of rows that fit in the area.
    pub fn max_rows(&self) -> usize {
        ((self.h - 2 * PAD_Y) / self.row_h) as usize
    }

    /// The top-left corner of the text in row `i`.
    pub fn row_pos(&self, i: usize) -> (i32, i32) {
        (self.x + PAD_X, self.y + PAD_Y + self.row_h * i as i32)
    }

    /// The row under a screen point. `None` outside the area. The row can be empty.
    pub fn row_at(&self, x: f32, y: f32) -> Option<usize> {
        let inside = x >= self.x as f32 && x < (self.x + self.w) as f32;
        let row = ((y - (self.y + PAD_Y) as f32) / self.row_h as f32).floor();
        (inside && row >= 0.0 && row < self.max_rows() as f32).then_some(row as usize)
    }
}

/// The text area of the current screen and its rows.
pub fn screen_rows(session: &Session) -> (TextArea, Vec<Line>) {
    let (panel, full) = (TextArea::panel(), TextArea::full());
    match session.screen() {
        Screen::Ship => (full, ship_rows(session, &full)),
        Screen::Market => (full, market_rows(session, &full)),
        Screen::Result => (full, result_rows(session, &full)),
        Screen::Expedition => (panel, panel_rows(session, &panel)),
    }
}

/// Splits `text` at spaces into rows of at most `cols` characters. The rows after the first one start
/// with two spaces. A word that is longer than a row is cut.
fn wrap(text: &str, cols: usize) -> Vec<String> {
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
        for area in [TextArea::panel(), TextArea::full()] {
            for i in 0..area.max_rows() {
                let (x, y) = area.row_pos(i);
                assert_eq!(area.row_at(x as f32, y as f32), Some(i));
                assert_eq!(area.row_at(x as f32, (y + area.row_h - 1) as f32), Some(i));
                assert!(y + area.row_h <= area.y + area.h);
            }
            assert_eq!(area.row_at(area.x as f32 - 1.0, 100.0), None);
            assert_eq!(area.row_at(area.x as f32 + 1.0, 0.0), None);
        }
        assert_eq!(TextArea::panel().cols(), 74);
    }
}
