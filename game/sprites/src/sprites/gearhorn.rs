//! Gearhorn: the apex of Iron Reach, seen from the front. A tall horn of brass gears, a very thick
//! steel and iron carapace on the shoulders, red eyes in a purple face, brass claws.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        ".....kkkkkk.....",
        "....kBkBBkBk....",
        "....kkBwwBkk....",
        "....kBBwwBBk....",
        ".kkkkkBkkBkkkkk.",
        "kssskikBBkiksssk",
        "ksiiskkbbkksiisk",
        "ksiiikrkkrkiiisk",
        "kiiiikppppkiiiik",
        "kkiikkpwwpkkiikk",
        ".kkkkkkppkkkkkk.",
        ".kBk.kBkkBk.kBk.",
        ".kkk.kkkkkk.kkk.",
        "................",
    ],
};
