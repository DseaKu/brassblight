//! Rubble: a mined rock, broken into loose stones on the ground. Passable, and it gives cover like
//! scrub (the game treats it as scrub). Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Tile,
    rows: &[
        ".......kk.......",
        ".....kkeekk.....",
        "...kkeNneeekk...",
        ".kkeeNnneeNnekk.",
        "keeennneeeNnneek",
        "keNneeeeeeenneek",
        "keennemeeNneeeek",
        "keeeeeeeennnemek",
        "keNnneeeeeeeeeek",
        "keennneeNneeNnek",
        "keeeeeeennneeeek",
        "kemeeNneeeeeemek",
        ".kkeeennneeeekk.",
        "...kkeNneeekk...",
        ".....kkeekk.....",
        ".......kk.......",
    ],
};
