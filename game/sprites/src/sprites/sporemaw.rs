//! Sporemaw: the apex of Fume Fen. A soft green alien body without plates, two eyes, purple spore pods
//! on top and a wide red mouth with teeth.

use crate::{Kind, Sprite};

pub const SPRITE: Sprite = Sprite {
    width: 16,
    height: 16,
    kind: Kind::Unit,
    rows: &[
        "................",
        "................",
        "......kkkk......",
        "....kkGGGGkk....",
        "...kGGPGGPGGk...",
        "..kGggggggggGk..",
        ".kGgwkggggwkgGk.",
        "kGggggggggggggGk",
        "kgkkkkkkkkkkkkgk",
        "kgkwrwrrrrwrwkgk",
        "kgkrrrrPPrrrrkgk",
        "kgkwrwrrrrwrwkgk",
        "kggkkkkkkkkkkggk",
        ".kkggggggggggkk.",
        "...kkkkkkkkkk...",
        "................",
    ],
};
