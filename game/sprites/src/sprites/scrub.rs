//! Scrub: ground with tufts of alien moss that give cover (text-mode glyph `"`). Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Tile,
    rows: &[
        ".......kk.......",
        ".....kkeekk.....",
        "...kkeeegeekk...",
        ".kkegemgeeeeekk.",
        "kemgmeeeeegeeeek",
        "keemeeeeemgmeeek",
        "keeeeeeeeemeeeek",
        "keeegeeeeeeeeeek",
        "keemgmeeeeeegeek",
        "keeemeeeegemgmek",
        "keeeeeeeemgmemek",
        "keeeeeeeeemeeeek",
        ".kkeegeeeeeeekk.",
        "...kkemgmeekk...",
        ".....kkeekk.....",
        ".......kk.......",
    ],
};
