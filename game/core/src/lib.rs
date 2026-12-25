//! Brassblight game rules and state. No rendering here.

mod ai;
pub mod cards;
pub mod game;
pub mod hex;
pub mod map;
pub mod rng;
pub mod vision;

pub use cards::{Card, Deck};
pub use game::{
    Action, ActionInfo, BatchWatch, BlightWarning, Event, FAR_SIGN_RULE, Faction, FarSign, Game, HitChance, Outcome,
    SPEED_RULE,
};
pub use hex::Hex;
pub use map::{HexMap, Terrain};
pub use rng::Rng;
pub use vision::{Sight, VISION_RANGE};
