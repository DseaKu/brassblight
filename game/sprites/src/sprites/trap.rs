//! Trap: a steam trap of the squad. Two open steel jaws with sharp teeth on a flat brass pressure plate, and a
//! teal steam valve in the centre. It is low and wide, so that it does not look like a unit or a cache.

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
        "..k..k....k..k..",
        ".kwkkwk..kwkkwk.",
        ".kswkswkkwskwsk.",
        "..kssisTTsissk..",
        ".kkiiskttksiikk.",
        "kbBBBBBkkBBBBBbk",
        "kbCbbbbCCbbbbCbk",
        "kddddddddddddddk",
        ".kkkkkkkkkkkkkk.",
        "................",
        "................",
        "................",
    ],
};
