//! The black market of the ship (design 3.1): mech models and pilots with traits. This module has the
//! stock of the market and its costs. The `campaign` sells them, and `Game` applies the values.
//!
//! A `Model` sets the start stats and the deck of a mech. The place in the squad sets only the unit id
//! and the start hex. A `Trait` belongs to a pilot and adds to upgrades and mutation bonuses.

use crate::cards::{ADA_DECK, BRASK_DECK, COG_DECK, Card};
use crate::game::{REPAIR_HP, Stats};
use crate::gear::Materials;
use bevy_ecs::prelude::Component;
use serde::Serialize;
use std::fmt;

/// `Trait::Gunner`: hit chance bonus on attack, jab and harpoon.
pub const GUNNER_HIT: i32 = 5;
/// `Trait::Veteran`: more max HP.
pub const VETERAN_HP: u32 = 2;
/// `Trait::Mechanic`: the most HP that one `repair` of this pilot gives (instead of `REPAIR_HP`).
pub const MECHANIC_REPAIR_HP: u32 = 6;

/// A mech model.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Model {
    Strider,
    Bulwark,
    Tinker,
    Rampart,
    Ripper,
}

impl Model {
    pub const ALL: [Model; 5] = [Model::Strider, Model::Bulwark, Model::Tinker, Model::Rampart, Model::Ripper];
    /// The models of the start squad and of the recruits, for the places 1, 2 and 3.
    pub const START: [Model; 3] = [Model::Strider, Model::Bulwark, Model::Tinker];

    pub fn key(self) -> &'static str {
        match self {
            Model::Strider => "strider",
            Model::Bulwark => "bulwark",
            Model::Tinker => "tinker",
            Model::Rampart => "rampart",
            Model::Ripper => "ripper",
        }
    }

    pub fn from_key(key: &str) -> Option<Model> {
        Self::ALL.into_iter().find(|m| m.key() == key)
    }

    /// The start stats without upgrades and without a trait.
    pub fn stats(self) -> Stats {
        let (max_hp, damage, range, speed) = match self {
            Model::Strider => (10, 3, 4, 5),
            Model::Bulwark => (10, 3, 1, 3),
            Model::Tinker => (10, 3, 1, 4),
            Model::Rampart => (15, 3, 1, 2),
            Model::Ripper => (10, 4, 1, 4),
        };
        Stats { speed, max_ap: 3, max_hp, damage, range }
    }

    /// The start deck.
    pub fn deck(self) -> [Card; 6] {
        match self {
            Model::Strider => ADA_DECK,
            Model::Bulwark | Model::Rampart => BRASK_DECK,
            Model::Tinker | Model::Ripper => COG_DECK,
        }
    }

    pub fn cost(self) -> Materials {
        match self {
            Model::Strider | Model::Bulwark | Model::Tinker => Materials::new(3, 0, 0),
            Model::Rampart => Materials::new(6, 0, 0),
            Model::Ripper => Materials::new(8, 1, 0),
        }
    }

    /// `max HP 15, damage 3, range 1, speed 2, deck: aim x1, brace x3, jab x2`.
    pub fn describe(self) -> String {
        let s = self.stats();
        format!(
            "max HP {}, damage {}, range {}, speed {}, deck: {}",
            s.max_hp,
            s.damage,
            s.range,
            s.speed,
            deck_text(&self.deck())
        )
    }

    /// `strider, bulwark, tinker, rampart, ripper`.
    pub fn all_keys() -> String {
        Self::ALL.map(Model::key).join(", ")
    }
}

impl fmt::Display for Model {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// `aim x3, brace x1, jab x2`: the kinds of card in a deck with their number, in the order of `Card::ALL`.
pub fn deck_text(deck: &[Card]) -> String {
    let count = |card: Card| deck.iter().filter(|c| **c == card).count();
    let parts: Vec<String> =
        Card::ALL.into_iter().filter(|c| count(*c) > 0).map(|c| format!("{} x{}", c.key(), count(c))).collect();
    parts.join(", ")
}

/// The special skill of a pilot from the market. A turned pilot keeps it.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Trait {
    Gunner,
    Veteran,
    Mechanic,
}

impl Trait {
    pub fn key(self) -> &'static str {
        match self {
            Trait::Gunner => "gunner",
            Trait::Veteran => "veteran",
            Trait::Mechanic => "mechanic",
        }
    }

    /// The effect, without a full stop.
    pub fn effect(self) -> String {
        match self {
            Trait::Gunner => format!("{GUNNER_HIT:+} to hit on attack, jab and harpoon"),
            Trait::Veteran => format!("{VETERAN_HP:+} max HP"),
            Trait::Mechanic => {
                format!("'repair' restores up to {MECHANIC_REPAIR_HP} HP (other pilots: {REPAIR_HP} HP)")
            }
        }
    }
}

impl fmt::Display for Trait {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// `gunner`, or `none` for a pilot without a trait.
pub fn trait_key(t: Option<Trait>) -> &'static str {
    t.map_or("none", Trait::key)
}

/// A pilot that the player can hire one time in a campaign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Pilot {
    Agna,
    Corvin,
    Sabeth,
}

impl Pilot {
    pub const ALL: [Pilot; 3] = [Pilot::Agna, Pilot::Corvin, Pilot::Sabeth];

    pub fn key(self) -> &'static str {
        match self {
            Pilot::Agna => "agna",
            Pilot::Corvin => "corvin",
            Pilot::Sabeth => "sabeth",
        }
    }

    pub fn from_key(key: &str) -> Option<Pilot> {
        Self::ALL.into_iter().find(|p| p.key() == key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Pilot::Agna => "Agna",
            Pilot::Corvin => "Corvin",
            Pilot::Sabeth => "Sabeth",
        }
    }

    /// The trait of this pilot.
    pub fn skill(self) -> Trait {
        match self {
            Pilot::Agna => Trait::Gunner,
            Pilot::Corvin => Trait::Veteran,
            Pilot::Sabeth => Trait::Mechanic,
        }
    }

    pub fn cost(self) -> Materials {
        Materials::new(3, 0, 0)
    }

    /// `agna, corvin, sabeth`.
    pub fn all_keys() -> String {
        Self::ALL.map(Pilot::key).join(", ")
    }
}

impl fmt::Display for Pilot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_models_are_the_table() {
        let m = Materials::new;
        // (key, max HP, damage, range, speed, deck, cost)
        let table = [
            ("strider", 10, 3, 4, 5, ADA_DECK, m(3, 0, 0)),
            ("bulwark", 10, 3, 1, 3, BRASK_DECK, m(3, 0, 0)),
            ("tinker", 10, 3, 1, 4, COG_DECK, m(3, 0, 0)),
            ("rampart", 15, 3, 1, 2, BRASK_DECK, m(6, 0, 0)),
            ("ripper", 10, 4, 1, 4, COG_DECK, m(8, 1, 0)),
        ];
        assert_eq!(table.len(), Model::ALL.len());
        for (model, (key, max_hp, damage, range, speed, deck, cost)) in Model::ALL.into_iter().zip(table) {
            assert_eq!((model.key(), Model::from_key(key)), (key, Some(model)));
            assert_eq!(model.stats(), Stats { speed, max_ap: 3, max_hp, damage, range }, "{key}");
            assert_eq!((model.deck(), model.cost()), (deck, cost), "{key}");
            assert_eq!(serde_json::to_value(model).unwrap(), key);
        }
        assert_eq!(Model::from_key("tank"), None);
        assert_eq!(Model::Rampart.describe(), "max HP 15, damage 3, range 1, speed 2, deck: aim x1, brace x3, jab x2");
    }

    #[test]
    fn the_pilots_are_the_table() {
        let table = [("agna", "Agna", "gunner"), ("corvin", "Corvin", "veteran"), ("sabeth", "Sabeth", "mechanic")];
        for (pilot, (key, name, skill)) in Pilot::ALL.into_iter().zip(table) {
            assert_eq!((pilot.key(), pilot.name(), pilot.skill().key()), (key, name, skill));
            assert_eq!((Pilot::from_key(key), pilot.cost()), (Some(pilot), Materials::new(3, 0, 0)));
            assert_eq!(serde_json::to_value(pilot.skill()).unwrap(), skill);
        }
        assert_eq!((GUNNER_HIT, VETERAN_HP, MECHANIC_REPAIR_HP), (5, 2, 6));
        assert_eq!((trait_key(None), trait_key(Some(Trait::Gunner))), ("none", "gunner"));
    }
}
