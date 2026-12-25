//! The results of one squad unit in an expedition (design 6): how and when it left the game, the damage it
//! took, its mutation, its kills and its absorbed pods.

use serde::Serialize;
use std::fmt;

/// How a squad unit left the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Fate {
    /// It extracted at the landing zone.
    Extracted,
    /// It left the map with the escape device.
    Escaped,
    /// It was destroyed as a squad unit.
    Dead,
    /// It mutated completely. A later destruction of the turned pilot does not change this.
    Turned,
}

impl Fate {
    /// True when the pilot and the mech come back to the ship.
    pub fn is_back(self) -> bool {
        matches!(self, Fate::Extracted | Fate::Escaped)
    }
}

impl fmt::Display for Fate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Fate::Extracted => "extracted",
            Fate::Escaped => "escaped",
            Fate::Dead => "dead",
            Fate::Turned => "turned",
        })
    }
}

/// The values of a squad unit when it left the game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UnitReport {
    pub id: u32,
    pub name: String,
    pub fate: Fate,
    /// The round in which the unit left the game.
    pub round: u32,
    /// All HP that hits took off the unit. Healing does not lower it.
    pub damage_taken: u32,
    pub mutation: u32,
    /// 0 to 3.
    pub mutation_level: u32,
    /// Enemies that the unit destroyed itself.
    pub kills: u32,
    /// Blight pods that the unit absorbed.
    pub pods: u32,
}

/// `Cog [3]: escaped in round 9 | damage taken 12 | mutation 5 (level 1) | kills 1 | pods 0`.
impl fmt::Display for UnitReport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}]: {} in round {} | damage taken {} | mutation {} (level {}) | kills {} | pods {}",
            self.name,
            self.id,
            self.fate,
            self.round,
            self.damage_taken,
            self.mutation,
            self.mutation_level,
            self.kills,
            self.pods
        )
    }
}
