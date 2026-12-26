//! Tracks: two dark footprints of the apex and a steam-white arrow head in the direction of the step. The sprite
//! points to the east (right); the renderer turns it, so its shapes are large and simple. Marker, drawn over a tile
//! and under all objects.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Marker,
    rows: &[
        "................",
        "................",
        "................",
        "................",
        "....kk..kk......",
        "...kkkk.kwkk....",
        "...kkkk.kwwwkk..",
        "....kk..kwwwwwk.",
        "..kk....kwwwwwk.",
        ".kkkk...kwwwkk..",
        ".kkkk...kwkk....",
        "..kk....kk......",
        "................",
        "................",
        "................",
        "................",
    ],
};
