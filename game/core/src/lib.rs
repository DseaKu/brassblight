//! Brassblight game rules and state. No rendering here.

mod ai;
pub mod apex;
pub mod cache;
pub mod campaign;
pub mod cards;
pub mod game;
pub mod gear;
pub mod hex;
pub mod map;
pub mod market;
pub mod mission;
pub mod mutation;
pub mod pod;
pub mod report;
pub mod rng;
pub mod trap;
pub mod vision;
pub mod wreck;

pub use apex::{ApexSign, ApexState};
pub use cache::{Cache, CacheContent, Perk};
pub use campaign::{Campaign, CampaignWatch, ExpeditionReport, ShipAction, ShipActionInfo};
pub use cards::{Card, Deck};
pub use game::{Action, ActionInfo, BatchWatch, Event, Faction, Game, GoPreview, HitChance, Outcome, SPEED_RULE};
pub use gear::{Materials, ShipUpgrade, SquadMember, Upgrade};
pub use hex::Hex;
pub use map::{HexMap, Terrain, TerrainMix};
pub use market::{Model, Pilot, Trait};
pub use mission::{ApexKind, Planet};
pub use mutation::Bonus;
pub use pod::Pod;
pub use report::{Fate, UnitReport};
pub use rng::Rng;
pub use trap::Trap;
pub use vision::{Sight, VISION_RANGE};
pub use wreck::Wreck;
