//! One module per asset. Each holds `pub const SPRITE: Sprite`. Keys: see `assets/style.toml`.
//!
//! Tiles use the pointy-top hex mask (`HEX_ROW_WIDTHS`): rows of 2, 6, 10, 14, then 8 rows of 16,
//! then 14, 10, 6, 2 pixels, centred. On the map the hexes sit 16 pixels apart in a row and 12
//! pixels apart between rows, so the masks tile without gaps or overlaps.

use crate::Sprite;

pub mod ada;
pub mod blight_pod;
pub mod blightling;
pub mod brask;
pub mod brassback;
pub mod cache;
pub mod cog;
pub mod cursor;
pub mod gearhorn;
pub mod highlight;
pub mod plain;
pub mod rampart;
pub mod ridge;
pub mod ripper;
pub mod rock;
pub mod rubble;
pub mod scrub;
pub mod spitter;
pub mod sporemaw;
pub mod tracks;
pub mod trap;
pub mod turned_pilot;
pub mod wreck;

/// Every sprite by manifest id.
pub const ALL: &[(&str, &Sprite)] = &[
    ("plain", &plain::SPRITE),
    ("scrub", &scrub::SPRITE),
    ("rock", &rock::SPRITE),
    ("ridge", &ridge::SPRITE),
    ("rubble", &rubble::SPRITE),
    ("ada", &ada::SPRITE),
    ("brask", &brask::SPRITE),
    ("cog", &cog::SPRITE),
    ("rampart", &rampart::SPRITE),
    ("ripper", &ripper::SPRITE),
    ("turned_pilot", &turned_pilot::SPRITE),
    ("blightling", &blightling::SPRITE),
    ("spitter", &spitter::SPRITE),
    ("brassback", &brassback::SPRITE),
    ("sporemaw", &sporemaw::SPRITE),
    ("gearhorn", &gearhorn::SPRITE),
    ("wreck", &wreck::SPRITE),
    ("cache", &cache::SPRITE),
    ("trap", &trap::SPRITE),
    ("blight_pod", &blight_pod::SPRITE),
    ("tracks", &tracks::SPRITE),
    ("cursor", &cursor::SPRITE),
    ("highlight", &highlight::SPRITE),
];

/// Width in pixels of each row of the 16x16 pointy-top hex mask, centred in the row.
pub const HEX_ROW_WIDTHS: [usize; 16] = [2, 6, 10, 14, 16, 16, 16, 16, 16, 16, 16, 16, 14, 10, 6, 2];

/// True when pixel `(x, y)` of a 16x16 sprite lies inside the hex mask.
pub fn in_hex_mask(x: usize, y: usize) -> bool {
    let Some(width) = HEX_ROW_WIDTHS.get(y) else {
        return false;
    };
    let start = (16 - width) / 2;
    (start..start + width).contains(&x)
}
