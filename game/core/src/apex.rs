//! The apex monster of the expedition. The squad must destroy it to win. Its name and its values come from
//! the planet (`mission::ApexKind`); the rules here are the same for each apex.
//!
//! At the start it roams: on each of its turns it moves 1 hex toward a waypoint, at least
//! `ROAM_MIN_DISTANCE` hexes from (0, 0). It starts to hunt when a squad unit is within
//! `Game::ALERT_RANGE` of it or when it takes damage. Then it uses the normal enemy AI (`ai`) until
//! the game ends. Its carapace takes damage off each squad hit; the mutation level of the attacker
//! ignores a part of it.
//!
//! This module has the constants, the spawn, the roaming path and the carapace. `Game` applies them.

use crate::hex::Hex;
use crate::map::HexMap;
use crate::rng::Rng;
use crate::vision::{self, SENSE_RANGE};
use bevy_ecs::prelude::Component;
use serde::Serialize;
use std::cmp::Reverse;
use std::collections::BTreeSet;

pub const APEX_ID: u32 = 10;
/// The glyph on the map, in the text mode and in the render mode.
pub const APEX_GLYPH: char = 'A';
/// The AP of each apex.
pub const APEX_AP: u32 = 3;
/// The least damage of a squad hit on the apex.
pub const MIN_APEX_HIT: u32 = 1;
/// The apex spawns at a distance in this range from (0, 0).
pub const SPAWN_MIN_DISTANCE: i32 = 9;
pub const SPAWN_MAX_DISTANCE: i32 = 11;
/// A roaming apex never enters a hex that is nearer to (0, 0) than this. Waypoints are at a distance
/// from this to `WAYPOINT_MAX_DISTANCE`.
pub const ROAM_MIN_DISTANCE: i32 = 6;
pub const WAYPOINT_MAX_DISTANCE: i32 = 11;
/// Mixed into the seed of the apex rng (the text "apex" in ASCII).
const APEX_SEED: u64 = 0x6170_6578;

const ORIGIN: Hex = Hex::new(0, 0);

/// Marks the apex unit.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Apex {
    /// Where the roaming apex walks to. `None` before its first turn.
    pub waypoint: Option<Hex>,
}

/// What the apex does now.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApexState {
    Roaming,
    Hunting,
    Dead,
}

impl ApexState {
    pub fn name(self) -> &'static str {
        match self {
            ApexState::Roaming => "roaming",
            ApexState::Hunting => "hunting",
            ApexState::Dead => "dead",
        }
    }
}

/// The apex sign (the APEX SIGN line): direction and distance band of the living apex out of sight,
/// from the nearest squad unit. It holds the position only with the ship upgrade seismograph.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ApexSign {
    /// Id of the nearest squad unit.
    pub unit: u32,
    /// `E`, `NE`, `NW`, `W`, `SW` or `SE` (see `vision::direction`).
    pub direction: &'static str,
    /// `1-3`, `4-6`, `7-9`, `10-12` or `13+` (see `band`).
    pub band: &'static str,
    /// True when the apex is at most `VISION_RANGE` hexes from `unit`: then rock or ridge hides it. Not in the
    /// JSON when it is false.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub blocked: bool,
    /// The hex of the apex. `None` (and not in the JSON) without `ShipUpgrade::Seismograph`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pos: Option<Hex>,
}

/// The random generator of the apex: its spawn and its waypoints. It comes from the seed, but it is
/// separate from the other generators, so the apex never changes maps, spawns, decks, offers or
/// attack rolls.
pub fn apex_rng(seed: u64) -> Rng {
    Rng::new(seed ^ APEX_SEED)
}

/// The damage of a squad hit of `amount` on an apex with this `carapace` by a unit with mutation level
/// `level`: each level ignores 1 point of the carapace. At least `MIN_APEX_HIT`.
pub fn hit_damage(amount: u32, carapace: u32, level: u32) -> u32 {
    amount.saturating_sub(carapace.saturating_sub(level)).max(MIN_APEX_HIT)
}

/// The note about the carapace after the damage of a squad hit of `amount`, for example
/// ` (carapace 2, mutation level 1 ignores 1: damage -1)`. When the carapace takes off 0 damage, the note says
/// why: `, carapace 1 ignored: Ada has mutation level 1` or `, carapace 1 does not reduce this hit (minimum 1 damage)`.
/// `attacker` is the name of the attacker, `level` its mutation level and `piercer` the points that its piercer upgrade ignores. The number after `carapace` is the carapace of the
/// apex, and the number after `damage` is the damage that it takes off this hit. The other parts show only
/// when they apply: the points that the mutation level ignores, the points that the piercer ignores after
/// that, and the minimum damage. Empty without a carapace.
pub fn carapace_note(attacker: &str, amount: u32, carapace: u32, level: u32, piercer: u32) -> String {
    if carapace == 0 {
        return String::new();
    }
    let by_mutation = level.min(carapace);
    let by_piercer = piercer.min(carapace - by_mutation);
    let left = carapace - by_mutation - by_piercer;
    let off = amount.saturating_sub(hit_damage(amount, carapace, level + piercer));
    if off == 0 {
        let why = match (left, by_mutation, by_piercer) {
            (0, _, 0) => format!("mutation level {level}"),
            (0, 0, _) => "the piercer upgrade".to_string(),
            (0, _, _) => format!("mutation level {level} and the piercer upgrade"),
            // The carapace has points left, but it cannot lower a hit of the minimum damage.
            _ => return format!(", carapace {carapace} does not reduce this hit (minimum {MIN_APEX_HIT} damage)"),
        };
        return format!(", carapace {carapace} ignored: {attacker} has {why}");
    }
    let mut note = format!(" (carapace {carapace}");
    if by_mutation > 0 {
        note += &format!(", mutation level {level} ignores {by_mutation}");
    }
    if by_piercer > 0 {
        note += &format!(", piercer ignores {by_piercer}");
    }
    note += &format!(": damage -{off}");
    if amount.saturating_sub(left) < MIN_APEX_HIT {
        note += &format!(", minimum {MIN_APEX_HIT} damage");
    }
    note + ")"
}

/// The distance band of the apex sign at distance `d`. `None` at distance 0.
pub fn band(d: i32) -> Option<&'static str> {
    if d > SENSE_RANGE { vision::far_band(d) } else { vision::distance_band(d) }
}

/// The spawn hex: passable, reachable from (0, 0), not in `occupied`, at a distance from
/// `SPAWN_MIN_DISTANCE` to `SPAWN_MAX_DISTANCE`. One `rng` value. On a map without such a hex: the
/// farthest free reachable hex, without `rng`.
pub fn spawn_hex(map: &HexMap, occupied: &BTreeSet<Hex>, rng: &mut Rng) -> Hex {
    let free: Vec<Hex> =
        map.bfs(ORIGIN, |h| map.is_passable(h)).into_keys().filter(|h| !occupied.contains(h)).collect();
    let near: Vec<Hex> = free
        .iter()
        .copied()
        .filter(|h| (SPAWN_MIN_DISTANCE..=SPAWN_MAX_DISTANCE).contains(&h.distance(ORIGIN)))
        .collect();
    if near.is_empty() {
        return free.into_iter().min_by_key(|h| (Reverse(h.distance(ORIGIN)), *h)).expect("a free reachable hex");
    }
    near[rng.below(near.len() as u32) as usize]
}

/// One roaming turn from `here`: `(waypoint, next hex)`. The path is a shortest one over passable
/// free hexes at distance `ROAM_MIN_DISTANCE` or more from (0, 0). `waypoint` stays when the apex is
/// not there yet and a path exists. Otherwise `rng` selects a new one from all waypoint hexes that
/// have a path. `None` when there is no such hex (the apex is walled in): then it waits.
pub fn roam_step(
    map: &HexMap,
    here: Hex,
    occupied: &BTreeSet<Hex>,
    waypoint: Option<Hex>,
    rng: &mut Rng,
) -> Option<(Hex, Hex)> {
    let open = |h: Hex| map.is_passable(h) && !occupied.contains(&h) && h.distance(ORIGIN) >= ROAM_MIN_DISTANCE;
    let reached = map.bfs(here, open);
    let goal = match waypoint.filter(|w| *w != here && reached.contains_key(w)) {
        Some(w) => w,
        None => {
            // BTreeMap keys are in `Hex` order, so the choice is deterministic.
            let goals: Vec<Hex> =
                reached.keys().copied().filter(|h| *h != here && h.distance(ORIGIN) <= WAYPOINT_MAX_DISTANCE).collect();
            if goals.is_empty() {
                return None;
            }
            goals[rng.below(goals.len() as u32) as usize]
        }
    };
    // Walk back from the waypoint to the hex right after `here`.
    let mut step = goal;
    while reached[&step].1 != here {
        step = reached[&step].1;
    }
    Some((goal, step))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Terrain;
    use crate::mission::Planet;

    #[test]
    fn hit_damage_by_level() {
        // Attack damage 3, then 4 (Brass Claw), then a jab (1).
        assert_eq!([0, 1, 2, 3].map(|level| hit_damage(3, 2, level)), [1, 2, 3, 3]);
        assert_eq!([0, 1, 2, 3].map(|level| hit_damage(4, 2, level)), [2, 3, 4, 4]);
        assert_eq!([0, 1, 2, 3].map(|level| hit_damage(1, 2, level)), [1; 4]);
        // Without a carapace, and with a carapace of 3.
        assert_eq!([0, 1].map(|level| hit_damage(3, 0, level)), [3, 3]);
        assert_eq!([0, 1, 2, 3].map(|level| hit_damage(3, 3, level)), [1, 1, 2, 3]);
    }

    #[test]
    fn carapace_note_names_each_part_that_applies() {
        // (amount, carapace, mutation level, piercer points, note)
        let cases = [
            (3, 2, 0, 0, " (carapace 2: damage -2)"),
            (1, 2, 0, 0, ", carapace 2 does not reduce this hit (minimum 1 damage)"),
            (3, 1, 1, 0, ", carapace 1 ignored: Ada has mutation level 1"),
            (3, 1, 2, 0, ", carapace 1 ignored: Ada has mutation level 2"),
            (3, 2, 1, 0, " (carapace 2, mutation level 1 ignores 1: damage -1)"),
            (3, 2, 2, 0, ", carapace 2 ignored: Ada has mutation level 2"),
            // With a level above the carapace, the piercer has nothing left to ignore.
            (3, 2, 3, 1, ", carapace 2 ignored: Ada has mutation level 3"),
            (3, 1, 0, 1, ", carapace 1 ignored: Ada has the piercer upgrade"),
            (3, 3, 2, 1, ", carapace 3 ignored: Ada has mutation level 2 and the piercer upgrade"),
            (3, 2, 0, 1, " (carapace 2, piercer ignores 1: damage -1)"),
            (3, 3, 1, 1, " (carapace 3, mutation level 1 ignores 1, piercer ignores 1: damage -1)"),
            // The minimum can apply when the carapace takes damage off, and with ignored points.
            (3, 3, 0, 0, " (carapace 3: damage -2, minimum 1 damage)"),
            (1, 2, 1, 0, ", carapace 2 does not reduce this hit (minimum 1 damage)"),
            // A jab with no carapace point left: the minimum does not apply.
            (1, 2, 2, 0, ", carapace 2 ignored: Ada has mutation level 2"),
            (3, 0, 2, 1, ""),
        ];
        for (amount, carapace, level, piercer, note) in cases {
            assert_eq!(carapace_note("Ada", amount, carapace, level, piercer), note, "{amount} {carapace} {level} {piercer}");
        }
    }

    #[test]
    fn bands() {
        assert_eq!(band(0), None);
        let expected = [(1, "1-3"), (3, "1-3"), (4, "4-6"), (6, "4-6"), (7, "7-9"), (10, "10-12"), (12, "10-12"), (13, "13+")];
        for (d, text) in expected {
            assert_eq!(band(d), Some(text), "{d}");
        }
    }

    #[test]
    fn roam_step_keeps_a_waypoint_until_it_arrives_or_is_cut_off() {
        let mut map = HexMap::generate(12, Planet::Rustmoor.terrain(), &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        let here = Hex::new(9, 0);
        let goal = Hex::new(9, -3);
        let none = BTreeSet::new();
        let mut rng = Rng::new(3);
        let (w, step) = roam_step(&map, here, &none, Some(goal), &mut rng).unwrap();
        assert_eq!((w, here.distance(step), step.distance(goal)), (goal, 1, 2));
        // The waypoint was kept: no random value was used.
        assert_eq!(rng.clone().next_u64(), Rng::new(3).next_u64());
        // It arrived, or a unit stands on the waypoint: a new one.
        for (at, taken) in [(goal, none.clone()), (here, BTreeSet::from([goal]))] {
            let (w, step) = roam_step(&map, at, &taken, Some(goal), &mut rng).unwrap();
            assert_ne!(w, goal);
            assert!((ROAM_MIN_DISTANCE..=WAYPOINT_MAX_DISTANCE).contains(&w.distance(ORIGIN)), "{w}");
            assert_eq!(at.distance(step), 1);
        }
        // Walled in: it waits.
        let wall: BTreeSet<Hex> = here.neighbors().into_iter().collect();
        assert_eq!(roam_step(&map, here, &wall, Some(goal), &mut rng), None);
    }

    #[test]
    fn spawn_falls_back_to_the_farthest_hex() {
        let mut map = HexMap::generate(4, Planet::Rustmoor.terrain(), &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        assert_eq!(spawn_hex(&map, &BTreeSet::new(), &mut Rng::new(1)).distance(ORIGIN), 4);
    }
}
