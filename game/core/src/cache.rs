//! Supply caches: crates of an earlier expedition. The squad knows the hex and the content of each one
//! from the start. A squad unit on a cache can search it one time: an item cache gives
//! this unit `ITEM_USES` uses of a one-use item, and a perk cache gives it a perk. Items and perks are only
//! for this run. Each search also gives the unit `SEARCH_HP` HP, up to its max HP.
//!
//! This module has the constants, the contents, the perks and the placement. `Game` applies the `search`
//! action.

use crate::cards::Card;
use crate::hex::Hex;
use crate::map::HexMap;
use crate::rng::Rng;
use crate::wreck::pick_spaced;
use bevy_ecs::prelude::Component;
use serde::{Serialize, Serializer};
use std::collections::BTreeSet;
use std::fmt;

/// The number of caches of a map.
pub const CACHE_COUNT: usize = 4;
/// Caches are at a distance in this range from (0, 0).
pub const CACHE_MIN_DISTANCE: i32 = 3;
pub const CACHE_MAX_DISTANCE: i32 = 6;
/// Caches are at least this far from each other, when the map has such a hex.
pub const CACHE_SPACING: i32 = 4;
/// The uses of the item that one item cache gives.
pub const ITEM_USES: usize = 3;
/// HP that each `search` also gives to the unit, up to its max HP.
pub const SEARCH_HP: u32 = 4;
/// The glyph on the map in the text mode.
pub const CACHE_GLYPH: char = 'C';
/// Max AP that the perk boiler gives, and the speed that it takes.
pub const BOILER_AP: u32 = 1;
pub const BOILER_SPEED: u32 = 2;
/// Attack range that the perk barrel gives.
pub const BARREL_RANGE: u32 = 1;
/// Mixed into the seed of the cache rng (the text "cache" in ASCII).
const CACHE_SEED: u64 = 0x63_6163_6865;

/// A run reward that changes the stats of one unit until the end of the expedition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Perk {
    Boiler,
    Barrel,
}

impl Perk {
    pub const ALL: [Perk; 2] = [Perk::Boiler, Perk::Barrel];

    pub fn key(self) -> &'static str {
        match self {
            Perk::Boiler => "boiler",
            Perk::Barrel => "barrel",
        }
    }

    pub fn effect(self) -> String {
        match self {
            // `Game::begin_turn` gives the max AP, and `Game::start_round` sorts the units by speed.
            Perk::Boiler => format!(
                "+{BOILER_AP} max AP (UNITS shows it at once; the unit gets the extra AP from its next turn); \
                 -{BOILER_SPEED} speed at once (speed sets only the turn order, which changes from the next round)"
            ),
            Perk::Barrel => format!("+{BARREL_RANGE} attack range"),
        }
    }
}

impl fmt::Display for Perk {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// The perks of a squad unit, in the order it found them. A turned pilot keeps them.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Perks(pub Vec<Perk>);

/// `boiler, barrel` for a list of perks.
pub fn perk_keys(perks: &[Perk]) -> String {
    perks.iter().map(|p| p.key()).collect::<Vec<_>>().join(", ")
}

/// What a cache gives. In the JSON state it is the key of the item or of the perk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheContent {
    /// `ITEM_USES` uses of this one-use item.
    Item(Card),
    Perk(Perk),
}

impl CacheContent {
    pub fn key(self) -> &'static str {
        match self {
            CacheContent::Item(item) => item.key(),
            CacheContent::Perk(perk) => perk.key(),
        }
    }
}

/// `one-use item surge x2` or `perk boiler`.
impl fmt::Display for CacheContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CacheContent::Item(item) => write!(f, "one-use item {item} x{ITEM_USES}"),
            CacheContent::Perk(perk) => write!(f, "perk {perk}"),
        }
    }
}

impl Serialize for CacheContent {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.key())
    }
}

/// One supply cache. All its fields are known to the squad from the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Cache {
    pub pos: Hex,
    pub content: CacheContent,
    /// True after a squad unit searched it. Then it gives nothing.
    pub searched: bool,
}

/// The contents of the caches, the same on each planet.
pub const CONTENTS: [CacheContent; CACHE_COUNT] = [
    CacheContent::Item(Card::Surge),
    CacheContent::Item(Card::Trap),
    CacheContent::Perk(Perk::Boiler),
    CacheContent::Perk(Perk::Barrel),
];

/// The random generator of the caches. It comes from the seed, but it is separate from the other
/// generators, so caches never change maps, spawns, the apex, wrecks, decks, offers or attack rolls.
pub fn cache_rng(seed: u64) -> Rng {
    Rng::new(seed ^ CACHE_SEED)
}

/// The caches of a map, sorted by hex, with the hex rules of `wreck::pick_spaced`. `occupied` has the
/// hexes of the wrecks and of the units.
pub fn place(map: &HexMap, occupied: &BTreeSet<Hex>, rng: &mut Rng) -> Vec<Cache> {
    let mut contents = CONTENTS;
    rng.shuffle(&mut contents);
    let picks = pick_spaced(map, occupied, contents.len(), CACHE_MIN_DISTANCE..=CACHE_MAX_DISTANCE, CACHE_SPACING, rng);
    let mut caches: Vec<Cache> =
        picks.into_iter().zip(contents).map(|(pos, content)| Cache { pos, content, searched: false }).collect();
    caches.sort_by_key(|c| c.pos);
    caches
}
