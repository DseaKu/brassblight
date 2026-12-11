//! Blightling: a small alien enemy creature, purple and green alien flesh with scraps of brass,
//! two feelers, glowing eyes and short tentacles. One sprite for all Blightlings. Placeholder.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "................",
        ".....k....k.....",
        ".....k....k.....",
        "....kkkkkkkk....",
        "...kpPPppPppk...",
        "..kppGkppGkppk..",
        ".kgpppkrrkpppgk.",
        ".kgGppppppppGgk.",
        ".kggpbBppbBpggk.",
        "..kgggppppgggk..",
        "..kkgkkgkkgkk...",
        "....k..k..k.....",
        "................",
        "................",
    ],
};
