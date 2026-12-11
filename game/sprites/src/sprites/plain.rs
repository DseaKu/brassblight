//! Plain: open ground of the alien planet (text-mode glyph `.`). Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Tile,
    rows: &[
        ".......kk.......",
        ".....kkeekk.....",
        "...kkeeEeeekk...",
        ".kkeeeeeeEeeekk.",
        "keeEeeeeeeeeeEek",
        "keeeeeEeeeeeeeek",
        "keeeeeeeeeeEeeek",
        "keEeeeeeeeeeeeek",
        "keeeeeeeEeeeeeek",
        "keeeeeeeeeeeEeek",
        "keeeEeeeeeeeeeek",
        "keeeeeeeeEeeeeek",
        ".kkeeeeeeeeeekk.",
        "...kkeeeEeekk...",
        ".....kkeekk.....",
        ".......kk.......",
    ],
};
