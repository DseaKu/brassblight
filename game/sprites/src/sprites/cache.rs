//! Cache: a closed supply crate of an earlier expedition. An iron box with brass and copper bands, and a
//! teal lamp on the lid. It is upright and symmetric, so that it does not look like a wreck.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "................",
        "......kkkk......",
        "......kTtk......",
        "..kkkkkTtkkkkk..",
        ".kBBBBBBBBBBBBk.",
        ".kbCbbbbbbbbCbk.",
        ".kkkkkkkkkkkkkk.",
        ".kicissBBssicik.",
        ".kiciisbbsiicik.",
        ".kiciiikkiiicik.",
        ".kdcddddddddcdk.",
        ".kkkkkkkkkkkkkk.",
        "................",
        "................",
    ],
};
