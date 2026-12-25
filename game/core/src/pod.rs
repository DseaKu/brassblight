//! Blight pods: alien growths full of blight. The squad knows the hex of each one from the start. A squad
//! unit on a full pod can absorb it one time: the unit gets `POD_MUTATION` mutation for this expedition, and
//! the squad gets `POD_BIO` bio material. So a pod gives a mutation level early, but it takes rounds from the
//! unit. A pod does not block movement, and enemies ignore it.
//!
//! This module has the constants and the placement. `Game` applies the `absorb` action.

use crate::hex::Hex;
use crate::map::HexMap;
use crate::rng::Rng;
use crate::wreck::pick_spaced;
use serde::Serialize;
use std::collections::BTreeSet;

/// The number of pods of a map.
pub const POD_COUNT: usize = 3;
/// Pods are at a distance in this range from (0, 0).
pub const POD_MIN_DISTANCE: i32 = 3;
pub const POD_MAX_DISTANCE: i32 = 7;
/// Pods are at least this far from each other, when the map has such a hex.
pub const POD_SPACING: i32 = 3;
/// Mutation that one pod gives to the unit that absorbs it.
pub const POD_MUTATION: u32 = 3;
/// Bio material that one pod gives to the squad.
pub const POD_BIO: u32 = 1;
/// The glyph on the map in the text mode.
pub const POD_GLYPH: char = '*';
/// Mixed into the seed of the pod rng (the text "pod" in ASCII).
const POD_SEED: u64 = 0x70_6f64;

/// One blight pod. All its fields are known to the squad from the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Pod {
    pub pos: Hex,
    /// True after a squad unit absorbed it. Then it is empty and gives nothing.
    pub absorbed: bool,
}

/// The random generator of the pods. It comes from the seed, but it is separate from the other generators,
/// so pods never change maps, spawns, the apex, wrecks, caches, decks, offers or attack rolls.
pub fn pod_rng(seed: u64) -> Rng {
    Rng::new(seed ^ POD_SEED)
}

/// The pods of a map, sorted by hex, with the hex rules of `wreck::pick_spaced`. `occupied` has the hexes of
/// the wrecks, of the caches and of the units.
pub fn place(map: &HexMap, occupied: &BTreeSet<Hex>, rng: &mut Rng) -> Vec<Pod> {
    let picks = pick_spaced(map, occupied, POD_COUNT, POD_MIN_DISTANCE..=POD_MAX_DISTANCE, POD_SPACING, rng);
    let mut pods: Vec<Pod> = picks.into_iter().map(|pos| Pod { pos, absorbed: false }).collect();
    pods.sort_by_key(|p| p.pos);
    pods
}
