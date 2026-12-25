//! Brassblight render mode: a Bevy window (or an offscreen image for screenshots) that draws the
//! same game state as the text mode. All rules come from `brassblight-core`; this crate only reads
//! the state (`Game::snapshot`, events, legal actions) and turns the mouse and keys into `Action`s.
//!
//! The parts without Bevy live here as plain functions with tests: the places on the screen (`frame`), the
//! camera of the map (`camera`), the hex-to-pixel maths (`layout`), the simple shapes of the HUD (`paint`), the HUD of an expedition (`hud`), the
//! radial menu (`radial`), the log (`log_view`), the input mapping (`input`), the session that applies input to the
//! campaign (`session`), the text of the details panel (`panel`), the places on the ship (`areas`), the ship screen
//! and the result view (`ship`), the market (`market`), the playback of the last action (`anim`), the help screen
//! (`help`), the tips of the first expedition (`tips`), the text rows of the panels (`rows`), the view of the JSON
//! state (`view`) and the sprite sheet for the human review (`sheet`). The Bevy app is in `main.rs`.

pub mod anim;
pub mod areas;
pub mod camera;
pub mod frame;
pub mod help;
pub mod hud;
pub mod input;
pub mod layout;
pub mod log_view;
pub mod market;
pub mod paint;
pub mod panel;
pub mod radial;
pub mod rows;
pub mod session;
pub mod sheet;
pub mod ship;
pub mod tips;
pub mod view;

pub use frame::Frame;

/// Gap around the sprites of the sheet, in points.
pub const MARGIN: i32 = 16;
