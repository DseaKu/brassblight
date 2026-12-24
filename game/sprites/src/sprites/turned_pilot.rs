//! Turned pilot: a former squad mech, now an enemy. Purple and green alien growth breaks through the
//! brass hull and the teal cockpit glass; one leg is alien flesh, the other one is still iron.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "......kkkk......",
        "..k..kTkGkk.k...",
        "..kkkkGTkrGkkk..",
        "..kpkbkkkkkkbpk.",
        ".kpPkbBbGPbbkPpk",
        ".kPpkbbGpPGbkpPk",
        ".kGkkbcbPpbbkkGk",
        ".kk.kbbrkrbbk.kk",
        "....kbGbbbGbk...",
        "....kkkkkkkkk...",
        "....kpk..kik....",
        "...kPGk..kik....",
        "...kkkk.kkkkk...",
        "................",
    ],
};
