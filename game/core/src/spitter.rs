//! Spitters: ranged common enemies, nearer to the landing zone than the Blightlings. A Spitter has fewer HP
//! than a Blightling, but it attacks from `SPITTER_RANGE` hexes away. All other rules are the same: it starts
//! dormant, uses the same AI (`ai`) and gives the same bio material and mutation.
//!
//! This module has the constants and the placement. `Game` spawns the units.

use crate::game::Game;
use crate::hex::Hex;
use crate::map::HexMap;
use crate::rng::Rng;
use std::collections::BTreeSet;

/// The Spitters `(id, name, map glyph, speed)`, the same on each planet.
pub const SPITTERS: [(u32, &str, char, u32); 2] = [(11, "Spitter s", 's', 4), (12, "Spitter t", 't', 3)];
pub const SPITTER_HP: u32 = 8;
pub const SPITTER_DAMAGE: u32 = 3;
pub const SPITTER_RANGE: u32 = 3;
pub const SPITTER_AP: u32 = 3;
/// A Spitter starts at most this far from (0, 0), when the map has such a hex.
pub const SPITTER_MAX_DISTANCE: i32 = 7;
/// A Spitter always starts at least this far from each start hex of the squad, so it is out of sight.
pub const SPITTER_MIN_SQUAD_DISTANCE: i32 = 6;
/// Mixed into the seed of the Spitter rng (the text "spitter" in ASCII).
const SPITTER_SEED: u64 = 0x73_7069_7474_6572;

/// The map glyph of the Spitter with this id. `None` for all other units.
pub fn glyph(id: u32) -> Option<char> {
    SPITTERS.iter().find(|s| s.0 == id).map(|s| s.2)
}

/// The random generator of the Spitters. It comes from the seed, but it is separate from the other generators,
/// so Spitters never change maps, other spawns, wrecks, caches, pods, decks, offers or attack rolls.
pub fn spitter_rng(seed: u64) -> Rng {
    Rng::new(seed ^ SPITTER_SEED)
}

/// The start hexes of the Spitters, in the order of `SPITTERS`. Each hex is passable, reachable from (0, 0), not
/// in `occupied`, `SPITTER_MIN_SQUAD_DISTANCE` or more hexes from each start hex of the squad, at most
/// `SPITTER_MAX_DISTANCE` hexes from (0, 0), and it keeps `Game::ENEMY_SPACING` to `enemies` and to the other
/// Spitters. Without such a hex the spacing is ignored, then also the upper bound. The minimum distance always
/// holds: a map without such a hex has fewer Spitters. One `rng` value for each hex.
pub fn place(map: &HexMap, occupied: &BTreeSet<Hex>, enemies: &[Hex], rng: &mut Rng) -> Vec<Hex> {
    let origin = Hex::new(0, 0);
    // BTreeMap keys are in `Hex` order, so the choice is deterministic.
    let mut free: Vec<Hex> = map
        .bfs(origin, |h| map.is_passable(h))
        .into_keys()
        .filter(|h| !occupied.contains(h) && !enemies.contains(h))
        .filter(|h| Game::SQUAD_START.iter().all(|s| s.distance(*h) >= SPITTER_MIN_SQUAD_DISTANCE))
        .collect();
    let mut others = enemies.to_vec();
    let mut picks = Vec::new();
    for _ in SPITTERS {
        let near: Vec<Hex> = free.iter().copied().filter(|h| h.distance(origin) <= SPITTER_MAX_DISTANCE).collect();
        let spaced: Vec<Hex> =
            near.iter().copied().filter(|h| others.iter().all(|o| o.distance(*h) >= Game::ENEMY_SPACING)).collect();
        let Some(list) = [spaced, near, free.clone()].into_iter().find(|list| !list.is_empty()) else {
            break;
        };
        let pick = list[rng.below(list.len() as u32) as usize];
        free.retain(|h| *h != pick);
        others.push(pick);
        picks.push(pick);
    }
    picks
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;

    const ORIGIN: Hex = Hex::new(0, 0);

    /// A map with plain hexes where `open` is true, and rock on all others.
    fn map_with(open: impl Fn(Hex) -> bool) -> HexMap {
        let mut map = HexMap::generate(12, crate::Planet::Rustmoor.terrain(), &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, if open(h) { Terrain::Plain } else { Terrain::Rock });
        }
        map
    }

    fn far_from_squad(h: Hex) -> bool {
        Game::SQUAD_START.iter().all(|s| s.distance(h) >= SPITTER_MIN_SQUAD_DISTANCE)
    }

    #[test]
    fn the_spacing_goes_first_and_then_the_upper_bound() {
        let none = BTreeSet::new();
        // An open map: all rules hold.
        let map = map_with(|_| true);
        let enemies = [Hex::new(-8, 0), Hex::new(0, 8)];
        for seed in 0..100 {
            let spots = place(&map, &none, &enemies, &mut spitter_rng(seed));
            assert_eq!(spots, place(&map, &none, &enemies, &mut spitter_rng(seed)));
            assert_eq!(spots.len(), 2);
            assert!(spots.iter().all(|h| far_from_squad(*h) && h.distance(ORIGIN) <= SPITTER_MAX_DISTANCE));
            assert!(spots[0].distance(spots[1]) >= Game::ENEMY_SPACING);
            assert!(spots.iter().all(|h| enemies.iter().all(|e| e.distance(*h) >= Game::ENEMY_SPACING)));
        }
        // Only a corridor to the west: (-6, 0) and (-7, 0) are in the bounds, so the spacing goes.
        let map = map_with(|h| h.r == 0 && h.q <= 1);
        let mut spots = place(&map, &none, &[Hex::new(-8, 0)], &mut spitter_rng(1));
        spots.sort();
        assert_eq!(spots, [Hex::new(-7, 0), Hex::new(-6, 0)]);
        // Both are taken: a farther hex, never a nearer one.
        let taken = BTreeSet::from([Hex::new(-7, 0), Hex::new(-6, 0)]);
        for seed in 0..20 {
            let spots = place(&map, &taken, &[], &mut spitter_rng(seed));
            assert!(spots.len() == 2 && spots[0] != spots[1], "{spots:?}");
            assert!(spots.iter().all(|h| h.q <= -8), "{spots:?}");
        }
        // No hex with the minimum distance: no Spitter.
        let map = map_with(|h| h.distance(ORIGIN) <= 5);
        assert!(place(&map, &none, &[], &mut spitter_rng(1)).is_empty());
    }
}
