//! Wreck: a crashed squad mech of an earlier expedition. Broken brass plates and dark scrap on the
//! ground, a piece of teal glass and one bent steel leg that points up. No living pilot.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "..........kkk...",
        ".........kssk...",
        "........kskk....",
        "...kkkk.ksk.....",
        "..kBbbbkksskkk..",
        ".kBbbcbbkCcbBbk.",
        ".kbbkiikTtkbbbk.",
        "kkbkddddkkdkbbkk",
        "kddddkkkkkkdddkk",
        ".kkkkkk..kkkkkk.",
        "................",
        "................",
    ],
};
