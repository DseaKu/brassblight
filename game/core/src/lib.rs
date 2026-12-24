//! Brassblight game rules and state. No rendering here.

mod ai;
pub mod apex;
pub mod cards;
pub mod game;
pub mod hex;
pub mod map;
pub mod mutation;
pub mod rng;
pub mod vision;
pub mod wreck;

pub use apex::{ApexSign, ApexState};
pub use cards::{Card, Deck};
pub use game::{Action, ActionInfo, BatchWatch, Event, Faction, Game, HitChance, Outcome, SPEED_RULE};
pub use hex::Hex;
pub use map::{HexMap, Terrain};
pub use mutation::Bonus;
pub use rng::Rng;
pub use vision::{Sight, VISION_RANGE};
pub use wreck::Wreck;
