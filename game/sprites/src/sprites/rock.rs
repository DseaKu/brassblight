//! Rock: an impassable boulder of grey stone with dark cracks (text-mode glyph `#`). Squad units
//! can mine it into rubble. Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Tile,
    rows: &[
        ".......kk.......",
        ".....kkNNkk.....",
        "...kkNNNNnnkk...",
        ".kkNNNNnnnnnnkk.",
        "kNNNNnnnninnnnnk",
        "kNNNnnnnninnnink",
        "kNNnnnnniinnniik",
        "kNnnnnniinnnnnik",
        "knnniiinnnnnnnnk",
        "knnnnninnnnnnink",
        "knnnnninnnnniink",
        "kinnnnnnnnniiiik",
        ".kkiinnnnniiikk.",
        "...kkiiiiiikk...",
        ".....kkiikk.....",
        ".......kk.......",
    ],
};
