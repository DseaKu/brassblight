//! Materials and mech upgrades: the parts of the ship layer that an expedition (`Game`) also needs.
//!
//! The squad collects `Materials` on the planet. The ship (see `campaign`) pays analysis, research and
//! the fitting of upgrades with them. An `Upgrade` belongs to one mech and works in each expedition of
//! this mech. A `SquadMember` is one place of the squad as `Game::with_squad` takes it.

use crate::cards::{CARD_AP, LEAP_DISTANCE};
use crate::market::{Model, Trait};
use bevy_ecs::prelude::Component;
use serde::Serialize;
use std::fmt;

/// Minerals from one mined rock.
pub const MINE_MINERALS: u32 = 1;
/// Minerals from one salvaged wreck.
pub const SALVAGE_MINERALS: u32 = 2;
/// Bio material from one destroyed Blightling or Spitter.
pub const BLIGHTLING_BIO: u32 = 1;

/// `Upgrade::Plating`: more max HP.
pub const PLATING_HP: u32 = 3;
/// `Upgrade::Lens`: hit chance bonus on the attack, jab and harpoon of the mech.
pub const LENS_HIT: i32 = 5;
/// `Upgrade::Piston`: more damage on the basic attack.
pub const PISTON_DAMAGE: u32 = 1;
/// `Upgrade::Piercer`: points of the carapace that the attacks of the mech ignore.
pub const PIERCER_POINTS: u32 = 1;

/// AP cost of the action `escape`, which `Upgrade::Escape` gives.
pub const ESCAPE_AP: u32 = 1;

/// `Upgrade::Springs`: the number of `leap` cards in the deck.
pub const SPRINGS_LEAPS: usize = 2;

/// Equipment slots of each mech. Each upgrade uses one slot.
pub const SLOTS: usize = 2;

/// An amount of the three permanent materials: a stock, a cost or the haul of an expedition.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Materials {
    pub minerals: u32,
    pub bio: u32,
    pub apex_parts: u32,
}

impl Materials {
    pub const fn new(minerals: u32, bio: u32, apex_parts: u32) -> Self {
        Self { minerals, bio, apex_parts }
    }

    pub fn add(&mut self, other: Materials) {
        self.minerals += other.minerals;
        self.bio += other.bio;
        self.apex_parts += other.apex_parts;
    }

    /// Takes `cost` off this stock. Returns false and changes nothing when the stock is too small.
    #[must_use]
    pub fn pay(&mut self, cost: Materials) -> bool {
        let left = (
            self.minerals.checked_sub(cost.minerals),
            self.bio.checked_sub(cost.bio),
            self.apex_parts.checked_sub(cost.apex_parts),
        );
        let (Some(minerals), Some(bio), Some(apex_parts)) = left else {
            return false;
        };
        *self = Self { minerals, bio, apex_parts };
        true
    }

    /// `2 minerals, 1 bio material`: only the parts that are not zero. `nothing` when all are zero.
    pub fn cost_text(&self) -> String {
        let mut parts = Vec::new();
        if self.minerals > 0 {
            parts.push(format!("{} mineral{}", self.minerals, if self.minerals == 1 { "" } else { "s" }));
        }
        if self.bio > 0 {
            parts.push(format!("{} bio material", self.bio));
        }
        if self.apex_parts > 0 {
            parts.push(format!("{} apex part{}", self.apex_parts, if self.apex_parts == 1 { "" } else { "s" }));
        }
        if parts.is_empty() { "nothing".to_string() } else { parts.join(", ") }
    }
}

/// All three amounts: `minerals 4, bio material 2, apex parts 0`.
impl fmt::Display for Materials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "minerals {}, bio material {}, apex parts {}", self.minerals, self.bio, self.apex_parts)
    }
}

/// An upgrade of one mech. The research with the same key unlocks it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Upgrade {
    Plating,
    Lens,
    Piston,
    Piercer,
    /// The escape device. It works one time: after an `escape` the mech comes back without it.
    Escape,
    /// Adds `SPRINGS_LEAPS` cards `leap` to the deck of the unit.
    Springs,
}

impl Upgrade {
    pub const ALL: [Upgrade; 6] =
        [Upgrade::Plating, Upgrade::Lens, Upgrade::Piston, Upgrade::Piercer, Upgrade::Escape, Upgrade::Springs];

    pub fn key(self) -> &'static str {
        match self {
            Upgrade::Plating => "plating",
            Upgrade::Lens => "lens",
            Upgrade::Piston => "piston",
            Upgrade::Piercer => "piercer",
            Upgrade::Escape => "escape",
            Upgrade::Springs => "springs",
        }
    }

    pub fn from_key(key: &str) -> Option<Upgrade> {
        Self::ALL.into_iter().find(|u| u.key() == key)
    }

    /// The effect on the mech, without a full stop.
    pub fn effect(self) -> String {
        match self {
            Upgrade::Plating => format!("{PLATING_HP:+} max HP"),
            Upgrade::Lens => format!("{LENS_HIT:+} to hit on attack, jab and harpoon"),
            Upgrade::Piston => format!("{PISTON_DAMAGE:+} damage on the basic attack"),
            Upgrade::Piercer => {
                format!("attacks and jabs of this mech ignore {PIERCER_POINTS} carapace point of the apex")
            }
            // Short, so that the line of each mech on the ship screen of the render mode fits in one row.
            Upgrade::Escape => format!("the action 'escape' ({ESCAPE_AP} AP, one use: leave from any hex, no materials)"),
            Upgrade::Springs => format!(
                "{SPRINGS_LEAPS} cards 'leap' in the deck ('play leap <q> <r>', {CARD_AP} AP: jump exactly {LEAP_DISTANCE} hexes)"
            ),
        }
    }
}

impl fmt::Display for Upgrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// `plating, lens`, or `none` for an empty list.
pub fn upgrade_keys(list: &[Upgrade]) -> String {
    if list.is_empty() { "none".to_string() } else { list.iter().map(|u| u.key()).collect::<Vec<_>>().join(", ") }
}

/// An upgrade of the ship. The research with the same key gives it. It works at once and in each later
/// expedition: it needs no `fit` and no slot, and the squad cannot lose it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShipUpgrade {
    /// The apex sign also gives the exact hex of the apex (`Game::apex_sign`).
    Seismograph,
}

impl ShipUpgrade {
    pub const ALL: [ShipUpgrade; 1] = [ShipUpgrade::Seismograph];

    pub fn key(self) -> &'static str {
        match self {
            ShipUpgrade::Seismograph => "seismograph",
        }
    }

    pub fn from_key(key: &str) -> Option<ShipUpgrade> {
        Self::ALL.into_iter().find(|u| u.key() == key)
    }

    /// The effect, without a full stop.
    pub fn effect(self) -> &'static str {
        match self {
            ShipUpgrade::Seismograph => "the APEX SIGN line also gives the exact hex of the apex, and 'go' accepts this hex",
        }
    }
}

impl fmt::Display for ShipUpgrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// `seismograph`, or `none` for an empty list.
pub fn ship_upgrade_keys(list: &[ShipUpgrade]) -> String {
    if list.is_empty() { "none".to_string() } else { list.iter().map(|u| u.key()).collect::<Vec<_>>().join(", ") }
}

/// The upgrades of the mech of a squad unit. A turned pilot keeps them.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Upgrades(pub Vec<Upgrade>);

/// One pilot with the mech, for one of the three places of the squad. The model sets the start stats
/// and the deck. The place sets only the id and the start hex.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquadMember {
    pub name: String,
    pub model: Model,
    /// The trait of a pilot from the market. `None` for the first squad and the recruits.
    pub skill: Option<Trait>,
    /// At most `SLOTS` different upgrades.
    pub upgrades: Vec<Upgrade>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pay_takes_the_cost_or_nothing() {
        let mut stock = Materials::new(2, 1, 0);
        assert!(!stock.pay(Materials::new(1, 2, 0)));
        assert_eq!(stock, Materials::new(2, 1, 0));
        assert!(stock.pay(Materials::new(2, 1, 0)));
        assert_eq!(stock, Materials::default());
    }

    #[test]
    fn texts_and_keys() {
        assert_eq!(Materials::new(1, 2, 0).cost_text(), "1 mineral, 2 bio material");
        assert_eq!(Materials::new(2, 0, 1).cost_text(), "2 minerals, 1 apex part");
        assert_eq!(Materials::default().cost_text(), "nothing");
        assert_eq!(Materials::new(4, 2, 0).to_string(), "minerals 4, bio material 2, apex parts 0");
        for u in Upgrade::ALL {
            assert_eq!(Upgrade::from_key(u.key()), Some(u));
        }
        for u in ShipUpgrade::ALL {
            assert_eq!((ShipUpgrade::from_key(u.key()), Upgrade::from_key(u.key())), (Some(u), None));
        }
        assert_eq!(ship_upgrade_keys(&[]), "none");
        assert_eq!(ship_upgrade_keys(&ShipUpgrade::ALL), "seismograph");
        assert_eq!(upgrade_keys(&[]), "none");
        assert_eq!(upgrade_keys(&[Upgrade::Plating, Upgrade::Lens]), "plating, lens");
    }
}
