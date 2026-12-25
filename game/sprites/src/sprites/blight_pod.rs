//! Blight pod: a closed purple bulb with a green glow in its slit, on two green roots. It has no eyes and no
//! legs, so that it does not look like a living unit.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "......kkkk......",
        ".....kpPPpk.....",
        "....kpPgGPpk....",
        "...kpPPGgPPpk...",
        "...kpPgGGgPpk...",
        "..kpPPgGGgPPpk..",
        "..kpPPgGGgPPpk..",
        "..kpPPPGGPPPpk..",
        "..kppPPgGPPppk..",
        "...kppPPPPppk...",
        "..kgkppppppkgk..",
        ".kggkkkkkkkkggk.",
        ".kkkk......kkkk.",
        "................",
    ],
};
