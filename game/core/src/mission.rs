//! Mission selection (design 3.1): the planets, their terrain, their apex monsters and the pay for a
//! VICTORY. The player selects a planet on the ship (`campaign`); `Game` reads the values of its planet.
//!
//! All apex monsters use the same rules (`apex`) and the same enemy AI. Only the values differ. The six
//! Blightlings and the two Spitters are the same on each planet.

use crate::gear::Materials;
use crate::map::TerrainMix;
use serde::Serialize;
use std::fmt;

/// The values of one apex monster. All of them have `apex::APEX_AP` AP.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct ApexKind {
    pub name: &'static str,
    pub hp: u32,
    pub damage: u32,
    pub speed: u32,
    pub range: u32,
    /// Each squad hit does this much less damage (see `apex::hit_damage`). 0 = no carapace.
    pub carapace: u32,
    /// The apex parts that the squad gets when it destroys this apex.
    pub parts: u32,
}

/// `slice17_tuning_table` has the measurements for the HP, the damage and the carapace.
pub const BRASSBACK: ApexKind = ApexKind { name: "Brassback", hp: 28, damage: 6, speed: 4, range: 1, carapace: 1, parts: 2 };
/// No carapace, but it attacks from 2 hexes away. `slice15_measurements` checks the HP and the damage.
pub const SPOREMAW: ApexKind = ApexKind { name: "Sporemaw", hp: 34, damage: 4, speed: 3, range: 2, carapace: 0, parts: 2 };
/// The hard apex. `slice15_measurements` checks the HP and the damage.
pub const GEARHORN: ApexKind = ApexKind { name: "Gearhorn", hp: 34, damage: 7, speed: 5, range: 1, carapace: 3, parts: 3 };

impl ApexKind {
    /// `HP 28, damage 6, speed 4, range 1, carapace 1`.
    pub fn describe(&self) -> String {
        format!(
            "HP {}, damage {}, speed {}, range {}, carapace {}",
            self.hp, self.damage, self.speed, self.range, self.carapace
        )
    }
}

/// How difficult a planet is. An easy planet is open from the start of a campaign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    Easy,
    Hard,
}

impl Level {
    pub fn name(self) -> &'static str {
        match self {
            Level::Easy => "easy",
            Level::Hard => "hard",
        }
    }
}

/// A planet that the player can select for an expedition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Planet {
    #[default]
    Rustmoor,
    Fumefen,
    Ironreach,
}

impl Planet {
    pub const ALL: [Planet; 3] = [Planet::Rustmoor, Planet::Fumefen, Planet::Ironreach];

    pub fn key(self) -> &'static str {
        match self {
            Planet::Rustmoor => "rustmoor",
            Planet::Fumefen => "fumefen",
            Planet::Ironreach => "ironreach",
        }
    }

    pub fn from_key(key: &str) -> Option<Planet> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    /// `rustmoor, fumefen, ironreach`.
    pub fn all_keys() -> String {
        Self::ALL.map(Planet::key).join(", ")
    }

    pub fn name(self) -> &'static str {
        match self {
            Planet::Rustmoor => "Rustmoor",
            Planet::Fumefen => "Fume Fen",
            Planet::Ironreach => "Iron Reach",
        }
    }

    pub fn level(self) -> Level {
        match self {
            Planet::Rustmoor | Planet::Fumefen => Level::Easy,
            Planet::Ironreach => Level::Hard,
        }
    }

    /// The names of the easy planets: `Rustmoor or Fume Fen`.
    pub fn easy_names() -> String {
        let easy: Vec<&str> = Self::ALL.into_iter().filter(|p| p.level() == Level::Easy).map(Planet::name).collect();
        easy.join(" or ")
    }

    /// The parts of rock, scrub and ridge on the map.
    pub fn terrain(self) -> TerrainMix {
        match self {
            Planet::Rustmoor => TerrainMix { rock: 12, scrub: 18, ridge: 8 },
            Planet::Fumefen => TerrainMix { rock: 8, scrub: 35, ridge: 5 },
            Planet::Ironreach => TerrainMix { rock: 15, scrub: 10, ridge: 18 },
        }
    }

    pub fn apex(self) -> ApexKind {
        match self {
            Planet::Rustmoor => BRASSBACK,
            Planet::Fumefen => SPOREMAW,
            Planet::Ironreach => GEARHORN,
        }
    }

    /// What the alliance pays for a VICTORY on this planet.
    pub fn pay(self) -> Materials {
        match self {
            Planet::Rustmoor | Planet::Fumefen => Materials::new(3, 0, 0),
            Planet::Ironreach => Materials::new(8, 3, 0),
        }
    }

    /// `2 apex parts + pay 3 minerals`: what a VICTORY gives, without the other materials of the squad.
    pub fn rewards_text(self) -> String {
        let parts = Materials::new(0, 0, self.apex().parts);
        format!("{} + pay {}", parts.cost_text(), self.pay().cost_text())
    }
}

/// The key.
impl fmt::Display for Planet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_names_and_levels() {
        for p in Planet::ALL {
            assert_eq!(Planet::from_key(p.key()), Some(p));
            assert_eq!(serde_json::to_value(p).unwrap(), p.key());
        }
        assert_eq!(Planet::from_key("Rustmoor"), None);
        assert_eq!(Planet::all_keys(), "rustmoor, fumefen, ironreach");
        assert_eq!(Planet::easy_names(), "Rustmoor or Fume Fen");
        assert_eq!(Planet::default(), Planet::Rustmoor);
        assert_eq!(Planet::ALL.map(Planet::level), [Level::Easy, Level::Easy, Level::Hard]);
    }

    #[test]
    fn terrain_and_rewards_are_the_table() {
        let mixes = Planet::ALL.map(Planet::terrain).map(|t| (t.rock, t.scrub, t.ridge));
        assert_eq!(mixes, [(12, 18, 8), (8, 35, 5), (15, 10, 18)]);
        assert_eq!(
            Planet::ALL.map(Planet::rewards_text),
            [
                "2 apex parts + pay 3 minerals",
                "2 apex parts + pay 3 minerals",
                "3 apex parts + pay 8 minerals, 3 bio material"
            ]
        );
    }
}
