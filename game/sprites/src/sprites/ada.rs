//! Ada: squad pilot in a ranged steam mech. Teal glass dome, brass hull, a long steel rifle to the
//! right, two legs. Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        ".....kkkkk......",
        "....kTTwTtk.....",
        "....kTwTTtk.....",
        "..kkkkkkkkkkkkkk",
        "..kbBBbbbbbssssk",
        "..kbBbbccbbkkkkk",
        "..kbbbbccbbk....",
        "..kbbbbbbbbk....",
        "..kkkkkkkkkk....",
        "...kik..kik.....",
        "...kik..kik.....",
        "..kkkkk.kkkkk...",
        "................",
        "................",
    ],
};
