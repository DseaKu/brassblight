//! Hexagon-shaped map of tiles.

use crate::hex::Hex;
use crate::rng::Rng;
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};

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

#[derive(Clone, Debug)]
pub struct HexMap {
    pub radius: i32,
    tiles: BTreeMap<Hex, Terrain>,
}

impl HexMap {
    /// A random map. All hexes with distance <= radius from (0, 0). Exactly one `rng.below(100)`
    /// roll per hex: `< 12` rock, `< 30` scrub, `< 38` ridge, otherwise plain.
    pub fn generate(radius: i32, rng: &mut Rng) -> Self {
        let mut tiles = BTreeMap::new();
        for q in -radius..=radius {
            let r_min = (-radius).max(-q - radius);
            let r_max = radius.min(-q + radius);
            for r in r_min..=r_max {
                let roll = rng.below(100);
                let terrain = if roll < 12 {
                    Terrain::Rock
                } else if roll < 30 {
                    Terrain::Scrub
                } else if roll < 38 {
                    Terrain::Ridge
                } else {
                    Terrain::Plain
                };
                tiles.insert(Hex::new(q, r), terrain);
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

    #[test]
    fn bfs_goes_around_rock_and_stays_on_map() {
        let mut rng = Rng::new(1);
        let mut map = HexMap::generate(2, &mut rng);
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
                let map = HexMap::generate(6, &mut Rng::new(seed));
                map.iter().filter(|(_, t)| *t == Terrain::Ridge).count()
            })
            .sum();
        assert!(ridges > 0);

        // The map knows its high hexes; hexes off the map are not high.
        let mut map = HexMap::generate(2, &mut Rng::new(1));
        map.set(Hex::new(1, 0), Terrain::Ridge);
        map.set(Hex::new(0, 1), Terrain::Plain);
        assert!(map.is_high(Hex::new(1, 0)));
        assert!(map.is_passable(Hex::new(1, 0)));
        assert!(!map.is_high(Hex::new(0, 1)));
        assert!(!map.is_high(Hex::new(9, 9)));
    }
}
