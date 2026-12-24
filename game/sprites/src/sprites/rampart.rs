//! Rampart: a very heavy mech model from the black market. Thick brass plates over the full width, a
//! small teal window, plate arms and wide steel feet.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "....kkkkkkkk....",
        "...kBBkTTkBBk...",
        ".kkkbbkttkbbkkk.",
        "kBBkkkkkkkkkkBBk",
        "kBbkBBBBBBBBkbBk",
        "kbbkbkbbbbkbkbbk",
        "kbckbbbccbbbkcbk",
        "kbckkkkkkkkkkcbk",
        "kkkkBbbbbbbBkkkk",
        "kiikbkbbbbkbkiik",
        "kkkkkkkkkkkkkkkk",
        ".kssik.kk.kissk.",
        "kkkkkkk..kkkkkkk",
        "................",
    ],
};
