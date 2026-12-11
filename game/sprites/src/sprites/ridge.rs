//! Ridge: raised high ground, a rocky ochre crest with a lit top and a dark cliff face below
//! (text-mode glyph `^`). It reads as higher than plain and scrub, and warmer than grey rock.
//! Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Tile,
    rows: &[
        ".......kk.......",
        ".....kkHHkk.....",
        "...kkHHHHHHkk...",
        ".kkhHHHBHHHHhkk.",
        "khhHHHHHHHHHHhhk",
        "khhhhHHHHHHhhhhk",
        "khhhhhhhhhhhhhhk",
        "khhhhhhhhhhhhhhk",
        "kdhhhhhhhhhhhhdk",
        "kddhhdhhhhdhhddk",
        "kdddhdhhhhdhdddk",
        "kddddddhhddddddk",
        ".kkddddddddddkk.",
        "...kkddddddkk...",
        ".....kkddkk.....",
        ".......kk.......",
    ],
};
