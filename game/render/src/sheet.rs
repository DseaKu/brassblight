//! The sprite sheet for the human review (`--sprites`): each sprite at a large scale with its id and its
//! manifest status. It shows no game state.

use crate::layout::Rect;
use crate::{Frame, MARGIN};
use brassblight_sprites::{ids, manifest, style};

/// The number of sprites in one row of the sheet.
const COLUMNS: i32 = 6;
/// The font size of the texts under a sprite.
pub const SHEET_FONT: f32 = 18.0;
/// The height of one text line under a sprite. Each sprite has two lines.
pub const SHEET_LINE_H: i32 = 22;

/// One sprite of the sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SheetCell {
    pub id: &'static str,
    /// The status in `assets/manifest.toml`.
    pub status: String,
    /// Where the sprite is drawn. The size is a whole multiple of the sprite size.
    pub sprite: Rect,
}

impl SheetCell {
    /// The top-left corner of text line `i` (0 = the id, 1 = the status).
    pub fn text_pos(&self, i: i32) -> (i32, i32) {
        (self.sprite.x, self.sprite.y + self.sprite.h + 2 + SHEET_LINE_H * i)
    }
}

/// All sprites in the order of `sprites::ALL`, at the largest whole-number scale that fits on `frame`.
/// An error when the manifest is not valid or has no entry for a sprite.
pub fn sheet_cells(frame: &Frame) -> Result<Vec<SheetCell>, String> {
    let manifest = manifest()?;
    let ids: Vec<&'static str> = ids().collect();
    let rows = (ids.len() as i32 + COLUMNS - 1) / COLUMNS;
    let (cell_w, cell_h) = ((frame.w - MARGIN) / COLUMNS, (frame.h - MARGIN) / rows.max(1));
    let (w, h) = (style().sprite_width as i32, style().sprite_height as i32);
    let scale = ((cell_w - MARGIN) / w).min((cell_h - MARGIN - 2 * SHEET_LINE_H) / h).max(1);
    ids.into_iter()
        .zip(0..)
        .map(|(id, i)| {
            let entry = manifest.iter().find(|e| e.id == id).ok_or_else(|| format!("manifest.toml has no entry '{id}'"))?;
            let (x, y) = (MARGIN + cell_w * (i % COLUMNS), MARGIN + cell_h * (i / COLUMNS));
            Ok(SheetCell { id, status: entry.status.clone(), sprite: Rect { x, y, w: w * scale, h: h * scale } })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_sprites::sprites;

    #[test]
    fn the_sheet_has_each_sprite_with_its_status() {
        let cells = sheet_cells(&Frame::default()).unwrap();
        let expected: Vec<&str> = sprites::ALL.iter().map(|(id, _)| *id).collect();
        assert_eq!(cells.iter().map(|c| c.id).collect::<Vec<_>>(), expected);
        for entry in manifest().unwrap() {
            let cell = cells.iter().find(|c| c.id == entry.id).unwrap_or_else(|| panic!("{}", entry.id));
            assert_eq!(cell.status, entry.status);
        }
        let cache = cells.iter().find(|c| c.id == crate::view::CACHE_SPRITE).expect("the sprite of the supply cache");
        // Only the human review changes this status.
        assert!(["draft", "approved"].contains(&cache.status.as_str()), "{}", cache.status);
    }

    #[test]
    fn the_sprites_and_texts_are_large_and_separate() {
        let frame = Frame::default();
        let cells = sheet_cells(&frame).unwrap();
        // The sprite with its two text lines.
        let boxes: Vec<Rect> = cells.iter().map(|c| Rect { h: c.text_pos(2).1 - c.sprite.y, ..c.sprite }).collect();
        for (i, (cell, b)) in cells.iter().zip(&boxes).enumerate() {
            assert!(cell.sprite.w % 16 == 0 && cell.sprite.w == cell.sprite.h && cell.sprite.w >= 8 * 16, "{cell:?}");
            assert!(frame.rect().contains(b), "{cell:?}");
            assert!(boxes[..i].iter().all(|other| !b.overlaps(other)), "{cell:?}");
        }
    }
}
