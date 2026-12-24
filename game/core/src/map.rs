//! Hexagon-shaped map of tiles.

use crate::hex::Hex;
use crate::rng::Rng;
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Terrain {
    Plain,
    Scrub,
    Rock,
    /// High ground. Passable, but a unit on low ground enters it only with `climb`.
    Ridge,
}

impl Terrain {
    pub fn passable(self) -> bool {
        !matches!(self, Terrain::Rock)
    }

    /// High ground: only `Ridge`.
    pub fn is_high(self) -> bool {
        matches!(self, Terrain::Ridge)
    }

    /// Terrain that blocks line of sight when it lies strictly between a viewer and a hex: rock
    /// and ridge (see `vision`).
    pub fn blocks_sight(self) -> bool {
        matches!(self, Terrain::Rock | Terrain::Ridge)
    }

    /// The glyph of a remembered hex (seen before, not in sight now) in the text map: lowercase
    /// letters that look like no punctuation and differ from the unit glyphs (`a`-`f`, `L`,
    /// `1`-`3`): `p` plain, `s` scrub, `k` rock, `r` ridge.
    pub fn remembered_glyph(self) -> char {
        match self {
            Terrain::Plain => 'p',
            Terrain::Scrub => 's',
            Terrain::Rock => 'k',
            Terrain::Ridge => 'r',
        }
    }

    pub fn glyph(self) -> char {
        match self {
            Terrain::Plain => '.',
            Terrain::Scrub => '"',
            Terrain::Rock => '#',
            Terrain::Ridge => '^',
        }
    }

    /// The lowercase name, the same as the serialized form: `plain`, `scrub`, `rock`, `ridge`.
    pub fn name(self) -> &'static str {
        match self {
            Terrain::Plain => "plain",
            Terrain::Scrub => "scrub",
            Terrain::Rock => "rock",
            Terrain::Ridge => "ridge",
        }
    }
}

/// How much of a map is rock, scrub and ridge, in percent. The rest is plain. Each planet has its own mix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct TerrainMix {
    pub rock: u32,
    pub scrub: u32,
    pub ridge: u32,
}

impl TerrainMix {
    /// The terrain of a roll from 0 to 99: first rock, then scrub, then ridge, otherwise plain.
    fn terrain(self, roll: u32) -> Terrain {
        if roll < self.rock {
            Terrain::Rock
        } else if roll < self.rock + self.scrub {
            Terrain::Scrub
        } else if roll < self.rock + self.scrub + self.ridge {
            Terrain::Ridge
        } else {
            Terrain::Plain
        }
    }
}

/// `rock 12%, scrub 18%, ridge 8%`.
impl fmt::Display for TerrainMix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "rock {}%, scrub {}%, ridge {}%", self.rock, self.scrub, self.ridge)
    }
}

#[derive(Clone, Debug)]
pub struct HexMap {
    pub radius: i32,
    tiles: BTreeMap<Hex, Terrain>,
}

impl HexMap {
    /// A random map. All hexes with distance <= radius from (0, 0). Exactly one `rng.below(100)`
    /// roll per hex; `mix` sets the limits (`TerrainMix::terrain`).
    pub fn generate(radius: i32, mix: TerrainMix, rng: &mut Rng) -> Self {
        let mut tiles = BTreeMap::new();
        for q in -radius..=radius {
            let r_min = (-radius).max(-q - radius);
            let r_max = radius.min(-q + radius);
            for r in r_min..=r_max {
                tiles.insert(Hex::new(q, r), mix.terrain(rng.below(100)));
            }
        }
        Self { radius, tiles }
    }

    pub fn get(&self, h: Hex) -> Option<Terrain> {
        self.tiles.get(&h).copied()
    }

    pub fn set(&mut self, h: Hex, t: Terrain) {
        if let Some(slot) = self.tiles.get_mut(&h) {
            *slot = t;
        }
    }

    pub fn is_passable(&self, h: Hex) -> bool {
        self.get(h).is_some_and(Terrain::passable)
    }

    /// True when `h` is a map hex with high ground (a ridge).
    pub fn is_high(&self, h: Hex) -> bool {
        self.get(h).is_some_and(Terrain::is_high)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Hex, Terrain)> + '_ {
        self.tiles.iter().map(|(h, t)| (*h, *t))
    }

    /// Number of hexes of a hexagon-shaped map of `radius`: `3R(R + 1) + 1`.
    pub fn hex_count(radius: i32) -> usize {
        (3 * radius * (radius + 1) + 1) as usize
    }

    /// The connectivity pass after generation: every passable hex that cannot be reached from
    /// `start` over passable hexes becomes rock, so the passable area is one connected region.
    /// Uses no randomness. `start` must be passable. Returns the number of hexes turned to rock.
    pub fn keep_reachable(&mut self, start: Hex) -> usize {
        let reached = self.bfs(start, |h| self.is_passable(h));
        let islands: Vec<Hex> = self.iter().filter(|(h, t)| t.passable() && !reached.contains_key(h)).map(|(h, _)| h).collect();
        for h in &islands {
            self.set(*h, Terrain::Rock);
        }
        islands.len()
    }

    /// Breadth-first search from `start`. It steps only onto map hexes for which `open` is true;
    /// `start` itself is always included. For each reached hex it returns the number of steps and
    /// the hex it was first reached from (`start` maps to `(0, start)`). Neighbors are visited in
    /// `DIRECTIONS` order, so the result is deterministic.
    pub fn bfs(&self, start: Hex, open: impl Fn(Hex) -> bool) -> BTreeMap<Hex, (u32, Hex)> {
        let mut reached = BTreeMap::new();
        reached.insert(start, (0, start));
        let mut queue = VecDeque::from([start]);
        while let Some(h) = queue.pop_front() {
            let steps = reached[&h].0;
            for n in h.neighbors() {
                if !reached.contains_key(&n) && self.tiles.contains_key(&n) && open(n) {
                    reached.insert(n, (steps + 1, h));
                    queue.push_back(n);
                }
            }
        }
        reached
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mission::Planet;

    const MIX: TerrainMix = TerrainMix { rock: 12, scrub: 18, ridge: 8 };

    /// The limits of each planet, checked at the borders of the rolls.
    #[test]
    fn a_roll_gives_the_terrain_of_the_planet() {
        assert_eq!(Planet::Rustmoor.terrain(), MIX);
        let count = |mix: TerrainMix, t: Terrain| (0..100).filter(|roll| mix.terrain(*roll) == t).count() as u32;
        for mix in Planet::ALL.map(Planet::terrain) {
            let counts = [Terrain::Rock, Terrain::Scrub, Terrain::Ridge].map(|t| count(mix, t));
            assert_eq!(counts, [mix.rock, mix.scrub, mix.ridge]);
        }
        let rolls = [0, 11, 12, 29, 30, 37, 38, 99].map(|roll| MIX.terrain(roll).glyph());
        assert_eq!(rolls, ['#', '#', '"', '"', '^', '^', '.', '.']);
    }

    #[test]
    fn bfs_goes_around_rock_and_stays_on_map() {
        let mut rng = Rng::new(1);
        let mut map = HexMap::generate(2, MIX, &mut rng);
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        // Rock on the direct way from (0, 0) to (2, 0).
        map.set(Hex::new(1, 0), Terrain::Rock);
        map.set(Hex::new(1, -1), Terrain::Rock);
        let reached = map.bfs(Hex::new(0, 0), |h| map.is_passable(h));
        assert_eq!(reached[&Hex::new(0, 0)], (0, Hex::new(0, 0)));
        assert!(!reached.contains_key(&Hex::new(1, 0)));
        assert!(reached.keys().all(|h| map.get(*h).is_some()));
        // Shortest way around: (0, 0) -> (0, 1) -> (1, 1) -> (2, 0).
        assert_eq!(reached[&Hex::new(2, 0)], (3, Hex::new(1, 1)));
    }

    #[test]
    fn keep_reachable_turns_islands_to_rock() {
        let mut map = HexMap::generate(3, MIX, &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        // A ring of rock at distance 2 cuts off the outer ring (distance 3).
        for (h, _) in map.clone().iter() {
            if h.distance(Hex::new(0, 0)) == 2 {
                map.set(h, Terrain::Rock);
            }
        }
        map.set(Hex::new(-3, 1), Terrain::Ridge);
        let outer = map.iter().filter(|(h, _)| h.distance(Hex::new(0, 0)) == 3).count();
        assert_eq!(map.keep_reachable(Hex::new(0, 0)), outer);
        // Everything outside the ring is rock now (the ridge too); the inside is untouched.
        for (h, t) in map.iter() {
            let expected = if h.distance(Hex::new(0, 0)) >= 2 { Terrain::Rock } else { Terrain::Plain };
            assert_eq!(t, expected, "{h}");
        }
        // A second pass changes nothing.
        assert_eq!(map.keep_reachable(Hex::new(0, 0)), 0);
        assert_eq!(HexMap::hex_count(3), map.iter().count());
        assert_eq!(HexMap::hex_count(12), 469);
    }

    #[test]
    fn sight_blockers_and_fog_glyphs() {
        assert!(Terrain::Rock.blocks_sight() && Terrain::Ridge.blocks_sight());
        assert!(!Terrain::Plain.blocks_sight() && !Terrain::Scrub.blocks_sight());
        let all = [Terrain::Plain, Terrain::Scrub, Terrain::Rock, Terrain::Ridge];
        // Remembered glyphs differ from each other, from every full glyph and from the unit and
        // landing-zone glyphs, and are not punctuation.
        for a in all {
            let g = a.remembered_glyph();
            assert!(all.iter().all(|b| b.glyph() != g), "{a:?}");
            assert_eq!(all.iter().filter(|b| b.remembered_glyph() == g).count(), 1);
            assert!(!('a'..='f').contains(&g) && g != 'L' && !('1'..='3').contains(&g), "{a:?}: {g}");
            assert!(g.is_ascii_lowercase(), "{a:?}: {g}");
        }
        assert_eq!(all.map(Terrain::remembered_glyph), ['p', 's', 'k', 'r']);
    }

    #[test]
    fn ridge_terrain() {
        let ridge = Terrain::Ridge;
        assert_eq!(ridge.glyph(), '^');
        assert!(ridge.passable());
        assert!(ridge.is_high());
        assert_eq!(ridge.name(), "ridge");
        assert_eq!(serde_json::to_value(ridge).unwrap(), serde_json::json!("ridge"));
        // Only ridges are high ground; names match the serialized form.
        for t in [Terrain::Plain, Terrain::Scrub, Terrain::Rock] {
            assert!(!t.is_high(), "{t:?}");
            assert_eq!(serde_json::to_value(t).unwrap(), serde_json::json!(t.name()));
        }

        // Some of the seeds 1-5 generate ridges.
        let ridges: usize = (1..=5)
            .map(|seed| {
                let map = HexMap::generate(6, MIX, &mut Rng::new(seed));
                map.iter().filter(|(_, t)| *t == Terrain::Ridge).count()
            })
            .sum();
        assert!(ridges > 0);

        // The map knows its high hexes; hexes off the map are not high.
        let mut map = HexMap::generate(2, MIX, &mut Rng::new(1));
        map.set(Hex::new(1, 0), Terrain::Ridge);
        map.set(Hex::new(0, 1), Terrain::Plain);
        assert!(map.is_high(Hex::new(1, 0)));
        assert!(map.is_passable(Hex::new(1, 0)));
        assert!(!map.is_high(Hex::new(0, 1)));
        assert!(!map.is_high(Hex::new(9, 9)));
    }
}
