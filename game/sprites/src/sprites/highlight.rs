//! Highlight: a 2-pixel steam-white ring around a hex. The renderer tints it (active unit, legal
//! moves, attack targets, enemy steps). Marker, drawn over a tile. Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Marker,
    rows: &[
        ".......ww.......",
        ".....wwwwww.....",
        "...wwww..wwww...",
        ".www........www.",
        "ww............ww",
        "ww............ww",
        "ww............ww",
        "ww............ww",
        "ww............ww",
        "ww............ww",
        "ww............ww",
        "ww............ww",
        ".www........www.",
        "...wwww..wwww...",
        ".....wwwwww.....",
        ".......ww.......",
    ],
};
