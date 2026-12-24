//! Ripper: a lean mech model from the black market. A thin copper body, a red visor and two very large
//! brass claws with white blades.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "......kkkk......",
        ".....kCCCck.....",
        ".....krrrrk.....",
        ".kkkkkkCckkkkkk.",
        "kBBBkkcCcckkBBBk",
        "kBkbBkkCckkBbkBk",
        "kBkkBkkcckkBkkBk",
        "kBkkBk.kk.kBkkBk",
        "kwkkwk.kk.kwkkwk",
        "kwkkwkkcckkwkkwk",
        "kkkkkkkiikkkkkkk",
        "....kikkkkik....",
        "...kkkk..kkkk...",
        "................",
    ],
};
