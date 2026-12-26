//! Personal mutation: the leveling system of a run.
//!
//! The mutation of a squad unit is the shared blight level plus `KILL_MUTATION` for each of its own
//! kills and `POD_MUTATION` for each blight pod that it absorbed (see `pod`). At each value in `MUTATION_LEVELS` the unit reaches a mutation level and gets an offer of
//! `OFFER_SIZE` different bonuses that it does not have. The player picks one with `mutate <key>`, or in the turn of
//! another squad unit with `mutate <key> <unit id>` (0 AP).
//! From `MUTATION_LIMIT` (see `game`) on the unit is unstable, and at `TURN_LIMIT` it turns into an
//! enemy at the start of its turn.
//!
//! This module has the bonuses, the levels and the offer draw. `Game` applies them.

use crate::game::{Action, MUTATION_LIMIT};
use crate::pod::POD_MUTATION;
use crate::rng::Rng;
use bevy_ecs::prelude::Component;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Mutation that a squad unit gains for each enemy it destroys itself.
pub const KILL_MUTATION: u32 = 2;
/// The mutation values at which a unit reaches level 1, 2 and 3. Each level gives one bonus.
pub const MUTATION_LEVELS: [u32; 3] = [3, 6, 9];
/// The number of different bonuses in one offer.
pub const OFFER_SIZE: usize = 3;

/// Thick Hide: more max HP, and the same HP at once.
pub const HIDE_HP: u32 = 4;
/// Brass Claw: more damage of the basic attack.
pub const CLAW_DAMAGE: u32 = 1;
/// Lens Eye: more hit chance of attacks and jabs, in percent.
pub const EYE_HIT: i32 = 10;
/// Scale Plates: less damage from each enemy hit.
pub const PLATES_BLOCK: u32 = 1;
/// The least damage of an enemy hit on a unit with Scale Plates.
pub const MIN_ENEMY_HIT: u32 = 1;
/// Steam Heart: more max AP.
pub const HEART_AP: u32 = 1;
/// Steam Heart: less speed.
pub const HEART_SPEED: u32 = 2;
/// Regrowth: HP at the start of each turn.
pub const REGROW_HP: u32 = 1;

/// A mutation bonus. Each unit can have each bonus one time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bonus {
    Hide,
    Claw,
    Eye,
    Plates,
    Heart,
    Regrow,
}

impl Bonus {
    /// Every bonus, in the order in which offers list them.
    pub const ALL: [Bonus; 6] = [Bonus::Hide, Bonus::Claw, Bonus::Eye, Bonus::Plates, Bonus::Heart, Bonus::Regrow];

    /// The key in `mutate <key>` and in the JSON state.
    pub fn key(self) -> &'static str {
        match self {
            Bonus::Hide => "hide",
            Bonus::Claw => "claw",
            Bonus::Eye => "eye",
            Bonus::Plates => "plates",
            Bonus::Heart => "heart",
            Bonus::Regrow => "regrow",
        }
    }

    pub fn from_key(key: &str) -> Option<Bonus> {
        Bonus::ALL.into_iter().find(|b| b.key() == key)
    }

    pub fn name(self) -> &'static str {
        match self {
            Bonus::Hide => "Thick Hide",
            Bonus::Claw => "Brass Claw",
            Bonus::Eye => "Lens Eye",
            Bonus::Plates => "Scale Plates",
            Bonus::Heart => "Steam Heart",
            Bonus::Regrow => "Regrowth",
        }
    }

    /// What the bonus does, without a period at the end.
    pub fn effect(self) -> String {
        match self {
            Bonus::Hide => format!("+{HIDE_HP} max HP and +{HIDE_HP} HP, at once"),
            Bonus::Claw => format!("+{CLAW_DAMAGE} damage on the basic attack (not on jab)"),
            Bonus::Eye => format!("{EYE_HIT:+} to hit on attack, jab and harpoon"),
            Bonus::Plates => format!("each enemy hit does {PLATES_BLOCK} less damage (minimum {MIN_ENEMY_HIT})"),
            Bonus::Heart => {
                format!(
                    "+{HEART_AP} max AP (UNITS shows it at once; the unit gets the extra AP from its next turn); \
                     -{HEART_SPEED} speed at once (speed sets only the turn order, which changes from the next round)"
                )
            }
            Bonus::Regrow => format!(
                "+{REGROW_HP} HP at the start of each turn, up to max HP; it works only below mutation {MUTATION_LIMIT}"
            ),
        }
    }

    /// `hide = Thick Hide: +4 max HP and +4 HP, at once; claw = ...`, for the rules text.
    pub fn all_rules() -> String {
        Bonus::ALL.map(|b| format!("{b} = {}: {}", b.name(), b.effect())).join("; ")
    }

    /// `hide, claw, eye, plates, heart, regrow`.
    pub fn all_keys() -> String {
        bonus_keys(&Bonus::ALL)
    }
}

impl fmt::Display for Bonus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// `hide, claw`, or `none` for an empty list.
pub fn bonus_keys(list: &[Bonus]) -> String {
    if list.is_empty() {
        return "none".to_string();
    }
    list.iter().map(|b| b.key()).collect::<Vec<_>>().join(", ")
}

/// The mutation level at `mutation`: how many of `MUTATION_LEVELS` it has reached (0 to 3).
pub fn level_for(mutation: u32) -> u32 {
    MUTATION_LEVELS.iter().filter(|at| mutation >= **at).count() as u32
}

/// The mutation at which the next level comes. `None` at the highest level.
pub fn next_level_at(mutation: u32) -> Option<u32> {
    MUTATION_LEVELS.into_iter().find(|at| mutation < *at)
}

/// The personal mutation state of a squad unit. A turned pilot keeps it for the bonuses. Other enemies
/// do not have it.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Mutation {
    /// Enemies this unit destroyed itself.
    pub kills: u32,
    /// Blight pods this unit absorbed.
    pub pods: u32,
    /// The highest level the unit has reached (and that the log has shown).
    pub level: u32,
    /// The chosen bonuses, in the order of the choices. One for each used level.
    pub bonuses: Vec<Bonus>,
    /// The bonuses to choose from now. Empty when no choice is open.
    pub offer: Vec<Bonus>,
}

impl Mutation {
    /// The part of the mutation that comes from the kills.
    pub fn from_kills(&self) -> u32 {
        KILL_MUTATION * self.kills
    }

    /// The part of the mutation that comes from the absorbed pods.
    pub fn from_pods(&self) -> u32 {
        POD_MUTATION * self.pods
    }

    /// The part of the mutation that does not come from the blight.
    pub fn own(&self) -> u32 {
        self.from_kills() + self.from_pods()
    }

    pub fn has(&self, bonus: Bonus) -> bool {
        self.bonuses.contains(&bonus)
    }

    /// Draws the next offer when the unit has an unused level and no open offer: `OFFER_SIZE`
    /// different bonuses that the unit does not have, in the order of `Bonus::ALL`. Returns true
    /// when there is a new offer. Uses `rng` only then.
    pub fn draw_offer(&mut self, rng: &mut Rng) -> bool {
        if !self.offer.is_empty() || self.bonuses.len() as u32 >= self.level {
            return false;
        }
        let mut free: Vec<Bonus> = Bonus::ALL.into_iter().filter(|b| !self.has(*b)).collect();
        rng.shuffle(&mut free);
        free.truncate(OFFER_SIZE);
        free.sort_by_key(|b| Bonus::ALL.iter().position(|x| x == b));
        self.offer = free;
        !self.offer.is_empty()
    }

    /// `mutate hide, mutate claw, mutate eye`: the actions of the open offer. With the unit id `target`:
    /// `mutate hide 2, mutate claw 2, mutate eye 2`, which is valid in the turn of each squad unit.
    pub fn offer_actions(&self, target: Option<u32>) -> String {
        let actions = self.offer.iter().map(|b| Action::Mutate { bonus: *b, target }.to_string());
        actions.collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_and_levels() {
        for b in Bonus::ALL {
            assert_eq!(Bonus::from_key(b.key()), Some(b));
            assert_eq!(serde_json::to_value(b).unwrap(), b.key());
        }
        assert_eq!(Bonus::from_key("wings"), None);
        let levels: Vec<u32> = (0..=13).map(level_for).collect();
        assert_eq!(levels, [0, 0, 0, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 3]);
        assert_eq!([0, 3, 8, 9].map(next_level_at), [Some(3), Some(6), Some(9), None]);
    }

    #[test]
    fn offers_have_three_different_new_bonuses() {
        for seed in 0..200 {
            let mut rng = Rng::new(seed);
            let mut m = Mutation::default();
            assert!(!m.draw_offer(&mut rng), "no level, no offer");
            m.level = 3;
            for _ in 0..3 {
                assert!(m.draw_offer(&mut rng));
                assert!(!m.draw_offer(&mut rng), "one offer at a time");
                assert_eq!(m.offer.len(), OFFER_SIZE);
                for (i, b) in m.offer.iter().enumerate() {
                    assert!(!m.has(*b) && !m.offer[..i].contains(b), "{m:?}");
                }
                let pick = m.offer[seed as usize % OFFER_SIZE];
                m.bonuses.push(pick);
                m.offer.clear();
            }
            assert!(!m.draw_offer(&mut rng), "every level is used");
        }
    }
}
