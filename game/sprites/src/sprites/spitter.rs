//! Spitter: a tall, upright green alien with one red eye, a thin neck and a brass nozzle that glows with
//! acid. The nozzle points right, away from the map label in the top-left corner. The Blightling is low, wide and purple, so the two never look the same. One sprite for both Spitters.
//! Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        ".....kkkk.......",
        "....kggGGk......",
        "...kggGrGgkkkkk.",
        "..kggggggkcbbBk.",
        "..kmgggggkcbwGk.",
        "...kmggggkcbbBk.",
        "....kmgggkkkkkk.",
        ".....kmGgk......",
        ".....kmGgk......",
        "....kmgGGgk.....",
        "...kmgPGGPgk....",
        "...kmggGGggk....",
        "...kmmggggmk....",
        "...kkgkkkkgkk...",
        "...kkk....kkk...",
    ],
};
