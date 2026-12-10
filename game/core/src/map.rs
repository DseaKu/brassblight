//! Hexagon-shaped map of tiles.

use crate::hex::Hex;
use crate::rng::Rng;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Terrain {
    Plain,
    Scrub,
    Rock,
}

impl Terrain {
    pub fn passable(self) -> bool {
        !matches!(self, Terrain::Rock)
    }

    pub fn glyph(self) -> char {
        match self {
            Terrain::Plain => '.',
            Terrain::Scrub => '"',
            Terrain::Rock => '#',
        }
    }
}

#[derive(Clone, Debug)]
pub struct HexMap {
    pub radius: i32,
    tiles: BTreeMap<Hex, Terrain>,
}

impl HexMap {
    /// A random map. All hexes with distance <= radius from (0, 0).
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

    pub fn iter(&self) -> impl Iterator<Item = (Hex, Terrain)> + '_ {
        self.tiles.iter().map(|(h, t)| (*h, *t))
    }
}
