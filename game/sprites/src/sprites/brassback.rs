//! Brassback: the apex of Rustmoor, seen from the side. A high dome of brass plates on a purple beast,
//! a head with a red eye and white teeth to the right, three clawed legs.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "....kkkkkkk.....",
        "...kBBkBBkbk....",
        "..kBbbkbbkbbk...",
        ".kBbbbkbbkbbbkk.",
        ".kbbbckbbkcbbkPk",
        "kkkkkkkkkkkkkrPk",
        "kpPpPppPppPpppPk",
        "kppppppppppkwkwk",
        ".kpppppppppkkkk.",
        ".kpkkkpkkkpk....",
        ".kGk.kGk.kGk....",
        ".kkk.kkk.kkk....",
        "................",
        "................",
    ],
};
