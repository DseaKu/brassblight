//! The visible effects of the last action, in their order: `Game::act` fills the list, also during the steps of a
//! `go` and during the enemy turns. The render mode plays them as animations.
//!
//! Cues are only for display. They change no rule, no event, no snapshot and no randomness. A cue tells only what the
//! squad sees at this moment, with the visibility rule of the log (`Game::log_step`): a hex out of sight is `None`, and
//! an effect that is completely out of sight makes no cue.

use crate::hex::Hex;
use crate::report::Fate;

/// A unit in a cue, with its values directly after the effect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CueUnit {
    pub id: u32,
    pub name: String,
    pub hp: u32,
    pub max_hp: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cue {
    /// A unit goes from one hex to another one. A flank makes two steps, a leap one step over 2 hexes.
    Step { unit: CueUnit, from: Option<Hex>, to: Option<Hex> },
    /// An attack, jab or harpoon. `from` is the hex of the attacker, and `at` the hex of the target.
    Attack {
        attacker: u32,
        from: Option<Hex>,
        target: CueUnit,
        at: Hex,
        /// The damage of the event. `None` for a miss.
        damage: Option<u32>,
    },
    /// The trap on `at` snaps and hits the unit on `hex`.
    Trap { at: Option<Hex>, unit: CueUnit, hex: Option<Hex>, damage: u32 },
    /// A unit leaves the map from `at`: `Dead` (also for an enemy), `Extracted` or `Escaped`.
    Leave { unit: u32, at: Hex, fate: Fate },
    /// A pilot turns into an enemy. The name is the new name.
    Turn { unit: CueUnit, at: Hex },
    /// An enemy comes into sight without a step of its own, because the squad sees more now.
    Seen { unit: CueUnit, at: Hex },
    /// An enemy goes out of sight without a step of its own, because the squad sees less now.
    Lost { unit: u32 },
}

impl Cue {
    /// All hexes that the cue names.
    pub fn hexes(&self) -> Vec<Hex> {
        match self {
            Cue::Step { from, to, .. } => [*from, *to].into_iter().flatten().collect(),
            Cue::Attack { from, at, .. } => from.iter().copied().chain([*at]).collect(),
            Cue::Trap { at, hex, .. } => [*at, *hex].into_iter().flatten().collect(),
            Cue::Leave { at, .. } | Cue::Turn { at, .. } | Cue::Seen { at, .. } => vec![*at],
            Cue::Lost { .. } => Vec::new(),
        }
    }
}
