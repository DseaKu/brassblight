//! Cursor: a thin light-brass ring around the hex under the mouse. Marker, drawn over a tile.
//! Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Marker,
    rows: &[
        ".......BB.......",
        ".....BB..BB.....",
        "...BB......BB...",
        ".BB..........BB.",
        "B..............B",
        "B..............B",
        "B..............B",
        "B..............B",
        "B..............B",
        "B..............B",
        "B..............B",
        "B..............B",
        ".BB..........BB.",
        "...BB......BB...",
        ".....BB..BB.....",
        ".......BB.......",
    ],
};
