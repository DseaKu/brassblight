//! Cog: squad pilot in a small round engineer steam mech. Gear teeth on top, brass shell, one teal
//! lens, steel belly, two track wheels. Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "....k.k.k.k.....",
        "....kkkkkkkk....",
        "...kbBbbbbbbk...",
        "..kbBbtTTtbbbk..",
        "..kbbtTwTtbbbk..",
        "..kbbbtTtbbbbk..",
        "..kbbbbbbbbbbk..",
        "..kssssssssssk..",
        "...kssiissssk...",
        "....kkkkkkkk....",
        "...kiikkkkiik...",
        "...kkkk..kkkk...",
        "................",
        "................",
    ],
};
