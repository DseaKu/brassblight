//! Wrecks: crashed mechs of an earlier expedition. The squad knows the crash sites from the start.
//! A squad unit on a wreck can salvage it one time: it discards its hand and takes `SALVAGE_CARDS`
//! cards of the wreck content, which stay in its deck for the run.
//!
//! This module has the constants and the placement. `Game` applies the `salvage` action.

use crate::cards::Card;
use crate::hex::Hex;
use crate::map::HexMap;
use crate::rng::Rng;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

/// The content of the wrecks of a map: one wreck for each entry.
pub const WRECK_CONTENTS: [Card; 3] = [Card::Harpoon, Card::Harpoon, Card::Patch];
/// Wrecks are at a distance in this range from (0, 0).
pub const WRECK_MIN_DISTANCE: i32 = 5;
pub const WRECK_MAX_DISTANCE: i32 = 8;
/// Wrecks are at least this far from each other, when the map has such a hex.
pub const WRECK_SPACING: i32 = 6;
/// The number of cards that one wreck gives.
pub const SALVAGE_CARDS: usize = 2;
/// The glyph on the map, in the text mode and in the render mode.
pub const WRECK_GLYPH: char = 'W';
/// Mixed into the seed of the wreck rng (the text "wreck" in ASCII).
const WRECK_SEED: u64 = 0x77_7265_636b;

const ORIGIN: Hex = Hex::new(0, 0);

/// One wreck. All its fields are known to the squad from the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct Wreck {
    pub pos: Hex,
    /// The card that the wreck gives `SALVAGE_CARDS` times.
    pub content: Card,
    /// True after a squad unit salvaged it. Then it gives nothing.
    pub salvaged: bool,
}

/// The random generator of the wrecks. It comes from the seed, but it is separate from the other
/// generators, so wrecks never change maps, spawns, the apex, decks, offers or attack rolls.
pub fn wreck_rng(seed: u64) -> Rng {
    Rng::new(seed ^ WRECK_SEED)
}

/// True when `count` more hexes from `free` can join `picks` with `spacing` between all of them.
fn can_add(picks: &[Hex], free: &[Hex], count: usize, spacing: i32) -> bool {
    if count == 0 {
        return true;
    }
    free.iter().enumerate().any(|(i, h)| {
        picks.iter().all(|p| p.distance(*h) >= spacing) && {
            let mut more = picks.to_vec();
            more.push(*h);
            can_add(&more, &free[i + 1..], count - 1, spacing)
        }
    })
}

/// The wrecks of a map, sorted by hex, with the hex rules of `pick_spaced`.
pub fn place(map: &HexMap, occupied: &BTreeSet<Hex>, rng: &mut Rng) -> Vec<Wreck> {
    let mut contents = WRECK_CONTENTS;
    rng.shuffle(&mut contents);
    let picks = pick_spaced(map, occupied, contents.len(), WRECK_MIN_DISTANCE..=WRECK_MAX_DISTANCE, WRECK_SPACING, rng);
    let mut wrecks: Vec<Wreck> =
        picks.into_iter().zip(contents).map(|(pos, content)| Wreck { pos, content, salvaged: false }).collect();
    wrecks.sort_by_key(|w| w.pos);
    wrecks
}

/// `count` hexes for wrecks or supply caches, in the order of the picks. Each hex is passable, not a ridge,
/// not in `occupied`, connected to (0, 0) by a path without rock and ridges, and at a distance in `distances`
/// from (0, 0). `rng` selects each hex from all hexes that keep `spacing` and leave room for the others.
/// Without such a hex, the spacing is ignored for this pick; without a free hex in the distance range, it
/// is the farthest free hex.
pub(crate) fn pick_spaced(
    map: &HexMap,
    occupied: &BTreeSet<Hex>,
    count: usize,
    distances: RangeInclusive<i32>,
    spacing: i32,
    rng: &mut Rng,
) -> Vec<Hex> {
    // BTreeMap keys are in `Hex` order, so the choice is deterministic.
    let mut free: Vec<Hex> = map
        .bfs(ORIGIN, |h| map.is_passable(h) && !map.is_high(h))
        .into_keys()
        .filter(|h| !occupied.contains(h) && *h != ORIGIN)
        .collect();
    let mut picks: Vec<Hex> = Vec::new();
    for left in (0..count).rev() {
        let near: Vec<Hex> = free.iter().copied().filter(|h| distances.contains(&h.distance(ORIGIN))).collect();
        let spaced: Vec<Hex> =
            near.iter().copied().filter(|h| picks.iter().all(|p| p.distance(*h) >= spacing)).collect();
        let roomy: Vec<Hex> = spaced
            .iter()
            .copied()
            .filter(|h| {
                let mut with = picks.clone();
                with.push(*h);
                can_add(&with, &spaced, left, spacing)
            })
            .collect();
        let pick = match [roomy, spaced, near].into_iter().find(|list| !list.is_empty()) {
            Some(list) => list[rng.below(list.len() as u32) as usize],
            None => match free.iter().min_by_key(|h| (Reverse(h.distance(ORIGIN)), **h)) {
                Some(h) => *h,
                None => break,
            },
        };
        free.retain(|h| *h != pick);
        picks.push(pick);
    }
    picks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;

    fn plain_map(radius: i32) -> HexMap {
        let mut map = HexMap::generate(radius, crate::Planet::Rustmoor.terrain(), &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        map
    }

    #[test]
    fn spacing_is_ignored_only_without_a_spaced_hex() {
        for seed in 0..50 {
            let wrecks = place(&plain_map(12), &BTreeSet::new(), &mut Rng::new(seed));
            assert_eq!(wrecks.len(), 3);
            for (i, a) in wrecks.iter().enumerate() {
                assert!(wrecks[..i].iter().all(|b| a.pos.distance(b.pos) >= WRECK_SPACING), "{wrecks:?}");
            }
        }
        // Only a short corridor of plain hexes: three different hexes in the distance range.
        let mut map = plain_map(12);
        for (h, _) in map.clone().iter() {
            if h.r != 0 || h.q < 0 {
                map.set(h, Terrain::Rock);
            }
        }
        let wrecks = place(&map, &BTreeSet::new(), &mut Rng::new(1));
        assert_eq!(wrecks.len(), 3);
        assert!(wrecks.iter().all(|w| w.pos.r == 0 && (5..=8).contains(&w.pos.q)), "{wrecks:?}");
        assert!(wrecks.windows(2).all(|w| w[0].pos != w[1].pos));
    }

    #[test]
    fn a_small_map_uses_the_farthest_hexes() {
        let wrecks = place(&plain_map(3), &BTreeSet::new(), &mut Rng::new(1));
        assert_eq!(wrecks.len(), 3);
        assert!(wrecks.iter().all(|w| w.pos.distance(ORIGIN) == 3), "{wrecks:?}");
    }
}
