//! Brask: squad pilot in a heavy melee steam mech. Copper cab, broad brass hull, copper arms with big
//! fists, short legs. Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "......kkkk......",
        ".....kCwCck.....",
        ".....kCCcck.....",
        ".kkkkkkkkkkkkkk.",
        ".kcCbBbbbbbbCck.",
        ".kcCbbbiibbbCck.",
        ".kcCbbbiibbbCck.",
        ".kcCbbbbbbbbCck.",
        "kCCkkkkkkkkkkCCk",
        "kCck.kikkik.kcCk",
        "kkkk.kikkik.kkkk",
        ".....kikkik.....",
        "....kkkkkkkk....",
        "................",
    ],
};
