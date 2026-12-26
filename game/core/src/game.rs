//! Game state and rules: one large hex map with fog of war (see `vision`), the squad against six
//! Blightlings and two Spitters (see `spitter`) that start dormant, speed order, AP, move, climb onto ridges (high ground), mine an
//! adjacent rock into scrub (squad only, +1 squad mineral), flank (squad only: dash exactly 2 hexes
//! onto a free hex next to an enemy that another squad unit already stands next to), attack within
//! the attacker's range with a hit chance (cover, flanking, height, distance, aim, brace), cards
//! (see `cards`), personal mutation with bonuses to choose (see `mutation`), complete mutation (a
//! pilot with too much mutation becomes an enemy, see `TURN_LIMIT`), end turn, death,
//! extraction at the landing zone, the apex monster that the squad must destroy (see `apex`), its tracks (see
//! `track`), wrecks
//! that the squad can salvage for strong cards (see `wreck`), supply caches that the squad can search for
//! one-use items and perks (see `cache`), blight pods that give mutation to the unit that absorbs them (see
//! `pod`), steam traps that stop enemies (see `trap`), leaps over one hex
//! (`Action::Leap`), the field repair of a unit (`REPAIR_HP`), the escape device (`Game::escape`), the
//! results of each squad unit (see `report`), and the outcome (victory, retreat or defeat). Enemy turns run
//! automatically (see `ai`).

use crate::ai;
use crate::apex::{self, APEX_GLYPH, APEX_ID, Apex, ApexSign, ApexState};
use crate::cache::{self, CACHE_GLYPH, Cache, CacheContent, Perk, Perks, perk_keys};
use crate::cards::{
    self, AIM_BONUS, BRACE_MODIFIER, Card, DECK_CYCLE_TEXT, DISCARD_RANGE, Deck, HAND_SIZE, HARPOON_DAMAGE,
    HARPOON_RANGE, ItemUses, JAB_DAMAGE, LEAP_DISTANCE, PATCH_HP, SURGE_AP, TRAP_DAMAGE, card_keys, item_text,
};
use crate::cue::{Cue, CueUnit};
use crate::gear::{self, LENS_HIT, Materials, ShipUpgrade, SquadMember, Upgrade, Upgrades, upgrade_keys};
use crate::hex::Hex;
use crate::map::{HexMap, Terrain};
use crate::market::{GUNNER_HIT, MECHANIC_REPAIR_HP, Model, Trait, VETERAN_HP, trait_key};
use crate::mission::Planet;
use crate::mutation::{self, Bonus, KILL_MUTATION, MUTATION_LEVELS, Mutation, bonus_keys};
use crate::pod::{self, POD_BIO, POD_GLYPH, POD_MUTATION, Pod};
use crate::report::{Fate, UnitReport};
use crate::rng::Rng;
use crate::spitter::{self, SPITTER_AP, SPITTER_DAMAGE, SPITTER_HP, SPITTER_RANGE, SPITTERS};
use crate::track::{self, TRACK_COLD_ROUNDS, TRACK_GLYPH, TRACKS_SHOWN, Track, Tracks};
use crate::trap::{TRAP_GLYPH, Trap};
use crate::vision::{self, Fog, SENSE_RANGE, Sight, VISION_RANGE};
use crate::wreck::{self, SALVAGE_CARDS, WRECK_GLYPH, Wreck};
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::BTreeSet;
#[cfg(test)]
use std::collections::VecDeque;
use std::fmt;

/// Hit chance of every attack before modifiers, in percent.
pub const BASE_HIT: i32 = 75;
/// Modifier when the target stands on scrub.
pub const COVER_SCRUB: i32 = -25;
/// Modifier when at least one other living unit of the attacker's faction is adjacent to the target.
pub const FLANK_BONUS: i32 = 10;
/// `+HEIGHT_BONUS` when the attacker stands on a ridge and the target does not;
/// `-HEIGHT_BONUS` when the target stands on a ridge and the attacker does not.
pub const HEIGHT_BONUS: i32 = 15;
/// Modifier for each hex of distance beyond the first: `DISTANCE_PENALTY * (d - 1)` at hex
/// distance `d`, so 0 for an adjacent target.
pub const DISTANCE_PENALTY: i32 = -10;
/// Lowest possible hit chance, in percent.
pub const MIN_HIT: i32 = 5;
/// Highest possible hit chance, in percent.
pub const MAX_HIT: i32 = 95;
/// The exact hex distance of a flank dash.
pub const FLANK_DISTANCE: i32 = 2;

/// Clamps a raw hit chance (base plus modifiers) to `MIN_HIT..=MAX_HIT`.
pub fn clamp_hit(raw: i32) -> u32 {
    raw.clamp(MIN_HIT, MAX_HIT) as u32
}

/// The distance modifier of an attack at hex distance `d`: `DISTANCE_PENALTY * (d - 1)`, so 0
/// when adjacent.
pub fn distance_modifier(d: i32) -> i32 {
    DISTANCE_PENALTY * (d - 1).max(0)
}

/// True when a target at hex distance `d` is within `range`, that is `1 <= d <= range`.
/// Terrain and units in between do not block an attack, but a squad unit can only attack an enemy
/// in sight (fog of war, see `vision`).
pub(crate) fn in_reach(d: i32, range: u32) -> bool {
    (1..=range as i32).contains(&d)
}

/// The hit chance of one attack and its parts. An attack hits when a roll in 0..=99 is
/// lower than `chance`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct HitChance {
    /// Final chance in percent, clamped to `MIN_HIT..=MAX_HIT`.
    pub chance: u32,
    pub base: i32,
    /// `COVER_SCRUB` when the target stands on scrub, else 0.
    pub cover: i32,
    /// `FLANK_BONUS` when the target is flanked, else 0.
    pub flank: i32,
    /// `HEIGHT_BONUS` when only the attacker stands on a ridge, `-HEIGHT_BONUS` when only the
    /// target does, else 0.
    pub height: i32,
    /// `DISTANCE_PENALTY * (d - 1)` at hex distance `d` between attacker and target (0 when adjacent).
    pub distance: i32,
    /// `AIM_BONUS` when the attacker is aimed, else 0.
    pub aim: i32,
    /// `BRACE_MODIFIER` when the target is braced, else 0.
    pub brace: i32,
    /// `mutation::EYE_HIT` when the attacker has Lens Eye, else 0.
    pub mutation: i32,
    /// `gear::LENS_HIT` when the mech of the attacker has the lens upgrade, else 0.
    pub lens: i32,
    /// `market::GUNNER_HIT` when the pilot of the attacker has the trait gunner, else 0.
    pub gunner: i32,
}

impl HitChance {
    /// Sums the parts and clamps the result to `MIN_HIT..=MAX_HIT`. The mutation, lens and gunner parts
    /// are 0 (see `with_mutation`, `with_lens` and `with_gunner`).
    pub fn new(base: i32, cover: i32, flank: i32, height: i32, distance: i32, aim: i32, brace: i32) -> Self {
        Self {
            chance: clamp_hit(base + cover + flank + height + distance + aim + brace),
            base,
            cover,
            flank,
            height,
            distance,
            aim,
            brace,
            mutation: 0,
            lens: 0,
            gunner: 0,
        }
    }

    /// The same hit chance with the mutation part set to `mutation`, summed and clamped again.
    pub fn with_mutation(self, mutation: i32) -> Self {
        Self { mutation, ..self }.summed()
    }

    /// The same hit chance with the lens part set to `lens`, summed and clamped again.
    pub fn with_lens(self, lens: i32) -> Self {
        Self { lens, ..self }.summed()
    }

    /// The same hit chance with the gunner part set to `gunner`, summed and clamped again.
    pub fn with_gunner(self, gunner: i32) -> Self {
        Self { gunner, ..self }.summed()
    }

    fn summed(self) -> Self {
        let raw = self.base
            + self.cover
            + self.flank
            + self.height
            + self.distance
            + self.aim
            + self.brace
            + self.mutation
            + self.lens
            + self.gunner;
        Self { chance: clamp_hit(raw), ..self }
    }

    /// For example `55% to hit (base 75, cover -25)`. Lists only modifiers that are not zero, in
    /// the order base, cover, flank, height, distance, aim, brace, mutation, lens, gunner.
    pub fn describe(&self) -> String {
        let mut parts = vec![format!("base {}", self.base)];
        let modifiers = [
            ("cover", self.cover),
            ("flank", self.flank),
            ("height", self.height),
            ("distance", self.distance),
            ("aim", self.aim),
            ("brace", self.brace),
            ("mutation", self.mutation),
            ("lens", self.lens),
            ("gunner", self.gunner),
        ];
        for (name, value) in modifiers {
            if value != 0 {
                parts.push(format!("{name} {value:+}"));
            }
        }
        format!("{}% to hit ({})", self.chance, parts.join(", "))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Faction {
    Squad,
    Enemy,
}

/// How the game ended. The game ends when no squad unit is left on the map (each one is extracted,
/// escaped or destroyed, or it turned into an enemy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// The apex is dead and at least one squad unit extracted.
    Victory,
    /// At least one squad unit extracted or escaped, but the apex is alive or no unit extracted. Not a win.
    Retreat,
    /// All squad units are dead or turned.
    Defeat,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Outcome::Victory => "victory",
            Outcome::Retreat => "retreat",
            Outcome::Defeat => "defeat",
        })
    }
}

/// Marks an enemy that has not noticed the squad yet. A dormant Blightling or Spitter does nothing on its turn;
/// the apex roams while it has this marker (`Game::is_roaming`).
/// It wakes (the marker is removed, and it hunts for the rest of the game) when a squad unit is
/// within `Game::ALERT_RANGE` of it, or when it is damaged.
#[derive(Component, Clone, Copy, Debug)]
pub struct Dormant;

/// Marks a turned pilot: a former squad unit whose mutation was `TURN_LIMIT` or more at the start of
/// its turn (`Game::turn_pilot`). It is an awake enemy without cards. It keeps its `Mutation` component
/// only for the bonuses.
#[derive(Component, Clone, Copy, Debug)]
pub struct Turned;

#[derive(Component, Clone, Debug)]
pub struct Unit {
    pub id: u32,
    pub name: String,
    pub faction: Faction,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Pos(pub Hex);

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stats {
    pub speed: u32,
    pub max_ap: u32,
    pub max_hp: u32,
    /// Damage of the basic attack.
    pub damage: u32,
    /// The farthest hex distance of the basic attack.
    pub range: u32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Vitals {
    pub hp: u32,
    pub ap: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    /// Step to an adjacent hex. Onto a ridge only from another ridge.
    Move { to: Hex },
    /// Step from low ground onto an adjacent free ridge.
    Climb { to: Hex },
    /// Break an adjacent rock into scrub.
    Mine { at: Hex },
    /// Squad only: dash exactly `FLANK_DISTANCE` hexes, through a free hex, onto a free hex next
    /// to an enemy that another squad unit already stands next to.
    Flank { to: Hex },
    /// Attack an enemy at hex distance `1..=range` of the attacker.
    Attack { target: u32 },
    /// Play a card from the hand, or a one-use item. Jab, Harpoon and Patch take a `target` (a unit id).
    Play { card: Card, target: Option<u32> },
    /// Play the one-use item trap: place a steam trap on an adjacent free hex without a trap.
    PlaceTrap { at: Hex },
    /// Play the card leap: jump to a free seen hex at distance `LEAP_DISTANCE` that is passable and not a ridge.
    /// The hex between does not matter.
    Leap { to: Hex },
    /// Squad only, on a wreck that is not salvaged: discard the hand and take the cards of the wreck.
    Salvage,
    /// Squad only, on a supply cache that is not searched: take its one-use items or its perk.
    Search,
    /// Squad only, on a full blight pod: the unit gets `POD_MUTATION` mutation and the squad `POD_BIO` bio material.
    Absorb,
    /// Squad only: the unit restores up to `REPAIR_HP` HP to itself. Not at full HP, and not with an
    /// awake enemy in sight within `DISCARD_RANGE` of it.
    Repair,
    /// Squad only: choose this bonus from the open mutation offer of the squad unit with the id `target`, or of the
    /// active unit without a target (0 AP). The legal actions have a target only for the units that are not active.
    Mutate { bonus: Bonus, target: Option<u32> },
    /// Squad only, on a landing-zone hex: the unit leaves the map for good (0 AP).
    Extract,
    /// Squad only, with the escape device (`Upgrade::Escape`): the unit leaves the map for good, from any hex.
    Escape,
    EndTurn,
    /// Squad only: repeated `move` along the shortest free path toward a hex, seen or unseen (unseen hexes count as
    /// free, and new ground on the way can change the path), up to the unit's AP (`MOVE_AP`
    /// per step). Never listed in the legal actions; see `Game::act`.
    Go { to: Hex },
    /// Squad only: a short form for the `move` and `end_turn` actions of the whole squad, turn after turn: each unit
    /// walks toward the hex, for up to `MARCH_ROUNDS` rounds or until something happens. Never listed in the legal
    /// actions; see `Game::march`.
    March { to: Hex },
}

impl Action {
    pub const MOVE_AP: u32 = 1;
    pub const CLIMB_AP: u32 = 2;
    pub const MINE_AP: u32 = 1;
    pub const FLANK_AP: u32 = 1;
    pub const ATTACK_AP: u32 = 2;
    pub const SALVAGE_AP: u32 = 1;
    pub const SEARCH_AP: u32 = 1;
    pub const ABSORB_AP: u32 = 1;
    pub const EXTRACT_AP: u32 = 0;
    pub const ESCAPE_AP: u32 = gear::ESCAPE_AP;
    pub const MUTATE_AP: u32 = 0;

    pub fn ap_cost(&self) -> u32 {
        match self {
            Action::Move { .. } => Self::MOVE_AP,
            Action::Climb { .. } => Self::CLIMB_AP,
            Action::Mine { .. } => Self::MINE_AP,
            Action::Flank { .. } => Self::FLANK_AP,
            Action::Attack { .. } => Self::ATTACK_AP,
            Action::Play { card, .. } => card.ap_cost(),
            Action::PlaceTrap { .. } => Card::Trap.ap_cost(),
            Action::Leap { .. } => Card::Leap.ap_cost(),
            Action::Salvage => Self::SALVAGE_AP,
            Action::Search => Self::SEARCH_AP,
            Action::Absorb => Self::ABSORB_AP,
            Action::Repair => REPAIR_AP,
            Action::Mutate { .. } => Self::MUTATE_AP,
            Action::Extract => Self::EXTRACT_AP,
            Action::Escape => Self::ESCAPE_AP,
            Action::EndTurn => 0,
            // Per step; a go takes as many steps as the AP allow, a march the steps of several turns.
            Action::Go { .. } | Action::March { .. } => Self::MOVE_AP,
        }
    }

    /// Text form: `move <q> <r>`, `climb <q> <r>`, `mine <q> <r>`, `flank <q> <r>`, `go <q> <r>`, `march <q> <r>`,
    /// `attack <unit id>`, `play aim`, `play brace`, `play jab <unit id>`, `play harpoon <unit id>`,
    /// `play patch <unit id>`, `play surge`, `play trap <q> <r>`, `play leap <q> <r>`, `salvage`, `search`, `absorb`, `repair`,
    /// `mutate <key>`, `mutate <key> <unit id>`, `extract`, `escape` or `end_turn`.
    /// `play jab` without a target parses; `act` rejects it with a reason.
    pub fn parse(s: &str) -> Result<Action, String> {
        let cleaned = s.replace([',', '(', ')', '[', ']'], " ");
        let parts: Vec<&str> = cleaned.split_whitespace().collect();
        let play_help = "Use 'play aim', 'play brace', 'play surge', 'play trap <q> <r>', \
                         'play leap <q> <r>', 'play jab <unit id>', \
                         'play harpoon <unit id>' or 'play patch <unit id>', e.g. 'play jab 4'.";
        let trap_help = "Use 'play trap <q> <r>' with the absolute coordinates of an adjacent hex, e.g. 'play trap 1 -1'.";
        let leap_help = "Use 'play leap <q> <r>' with the absolute coordinates of a free hex 2 steps away, e.g. \
                         'play leap 2 -1'.";
        let climb_help = "Use 'climb <q> <r>' with the absolute coordinates of an adjacent ridge, e.g. 'climb 1 -1'.";
        let mine_help = "Use 'mine <q> <r>' with the absolute coordinates of an adjacent rock, e.g. 'mine 1 -1'.";
        let flank_help = "Use 'flank <q> <r>' with the absolute coordinates of a free hex 2 steps away next to an \
                          enemy that another squad unit stands next to, e.g. 'flank 2 -1'.";
        let coords = |q: &str, r: &str| -> Result<Hex, String> {
            let q = q.parse().map_err(|_| format!("bad q value: {q}"))?;
            let r = r.parse().map_err(|_| format!("bad r value: {r}"))?;
            Ok(Hex::new(q, r))
        };
        match parts.as_slice() {
            ["end_turn"] => Ok(Action::EndTurn),
            ["extract"] => Ok(Action::Extract),
            ["extract", ..] => Err(format!("'{s}': extract takes no arguments. Use 'extract' on a landing-zone hex (L).")),
            ["escape"] => Ok(Action::Escape),
            ["escape", ..] => Err(format!(
                "'{s}': escape takes no arguments. Use 'escape': the active unit leaves the map with its escape device."
            )),
            ["salvage"] => Ok(Action::Salvage),
            ["salvage", ..] => Err(format!("'{s}': salvage takes no arguments. Use 'salvage' on a wreck ({WRECK_GLYPH}).")),
            ["search"] => Ok(Action::Search),
            ["search", ..] => {
                Err(format!("'{s}': search takes no arguments. Use 'search' on a supply cache ({CACHE_GLYPH})."))
            }
            ["absorb"] => Ok(Action::Absorb),
            ["absorb", ..] => {
                Err(format!("'{s}': absorb takes no arguments. Use 'absorb' on a full blight pod ({POD_GLYPH})."))
            }
            ["repair"] => Ok(Action::Repair),
            ["repair", ..] => {
                Err(format!("'{s}': repair takes no arguments. Use 'repair': the active unit repairs only itself."))
            }
            ["mutate"] => Err(format!("'{s}' needs one bonus key. Valid keys: {}. {MUTATE_HELP}", Bonus::all_keys())),
            ["mutate", key, rest @ ..] => {
                let bonus = Bonus::from_key(key).ok_or_else(|| {
                    format!("unknown bonus '{key}'. Valid keys: {}. {MUTATE_HELP}", Bonus::all_keys())
                })?;
                let target = match rest {
                    [] => None,
                    [id] => Some(id.parse().map_err(|_| format!("bad unit id: {id}. {MUTATE_HELP}"))?),
                    _ => return Err(format!("'{s}' has too many arguments. {MUTATE_HELP}")),
                };
                Ok(Action::Mutate { bonus, target })
            }
            ["move", q, r] => Ok(Action::Move { to: coords(q, r)? }),
            ["climb", q, r] => Ok(Action::Climb { to: coords(q, r).map_err(|e| format!("{e}. {climb_help}"))? }),
            ["climb", ..] => Err(format!("'{s}' needs two coordinates. {climb_help}")),
            ["mine", q, r] => Ok(Action::Mine { at: coords(q, r).map_err(|e| format!("{e}. {mine_help}"))? }),
            ["mine", ..] => Err(format!("'{s}' needs two coordinates. {mine_help}")),
            ["flank", q, r] => Ok(Action::Flank { to: coords(q, r).map_err(|e| format!("{e}. {flank_help}"))? }),
            ["flank", ..] => Err(format!("'{s}' needs two coordinates. {flank_help}")),
            ["go", q, r] => Ok(Action::Go { to: coords(q, r).map_err(|e| format!("{e}. {GO_HELP}"))? }),
            ["go", ..] => Err(format!("'{s}' needs two coordinates. {GO_HELP}")),
            ["march", q, r] => Ok(Action::March { to: coords(q, r).map_err(|e| format!("{e}. {MARCH_HELP}"))? }),
            ["march", ..] => Err(format!("'{s}' needs two coordinates. {MARCH_HELP}")),
            ["attack", id] => {
                let target = id
                    .parse()
                    .map_err(|_| format!("bad unit id: {id}. Use 'attack <unit id>', e.g. 'attack 4'."))?;
                Ok(Action::Attack { target })
            }
            ["play", "trap", q, r] => {
                Ok(Action::PlaceTrap { at: coords(q, r).map_err(|e| format!("{e}. {trap_help}"))? })
            }
            ["play", "trap", ..] => Err(format!("'{s}' needs two coordinates. {trap_help}")),
            ["play", "leap", q, r] => Ok(Action::Leap { to: coords(q, r).map_err(|e| format!("{e}. {leap_help}"))? }),
            ["play", "leap", ..] => Err(format!("'{s}' needs two coordinates. {leap_help}")),
            ["play", key, rest @ ..] => {
                let card = Card::from_key(key).ok_or_else(|| {
                    format!("unknown card '{key}'. Valid cards: {}. {play_help}", Card::all_keys())
                })?;
                match (card.needs_target(), rest) {
                    (_, []) => Ok(Action::Play { card, target: None }),
                    (true, [id]) => {
                        let target = id.parse().map_err(|_| format!("bad unit id: {id}. {play_help}"))?;
                        Ok(Action::Play { card, target: Some(target) })
                    }
                    (true, _) => Err(format!("'{s}' has too many arguments. {play_help}")),
                    (false, _) => Err(format!("{card} takes no target: use 'play {card}'.")),
                }
            }
            ["play"] => Err(format!("'play' needs a card. Valid cards: {}. {play_help}", Card::all_keys())),
            _ => Err(format!(
                "unknown action '{s}'. Valid verbs: move, climb, mine, flank, go, march, attack, play, salvage, search, absorb, repair, \
                 mutate, extract, escape, end_turn. Use the exact text from the actions tool, e.g. 'move 1 0', 'climb 1 -1', \
                 'mine 1 -1', 'flank 2 -1', 'attack 4', 'play aim', 'play jab 4', 'salvage', 'search', 'absorb', 'repair', \
                 'mutate hide', 'extract', 'escape' or 'end_turn', or 'go 3 -2' to walk toward a known hex, a wreck, a supply \
                 cache or a full pod, or 'march 3 -2' to walk there with the whole squad."
            )),
        }
    }
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Move { to } => write!(f, "move {} {}", to.q, to.r),
            Action::Climb { to } => write!(f, "climb {} {}", to.q, to.r),
            Action::Mine { at } => write!(f, "mine {} {}", at.q, at.r),
            Action::Flank { to } => write!(f, "flank {} {}", to.q, to.r),
            Action::Attack { target } => write!(f, "attack {target}"),
            Action::Play { card, target: Some(t) } => write!(f, "play {card} {t}"),
            Action::Play { card, target: None } => write!(f, "play {card}"),
            Action::PlaceTrap { at } => write!(f, "play {} {} {}", Card::Trap, at.q, at.r),
            Action::Leap { to } => write!(f, "play {} {} {}", Card::Leap, to.q, to.r),
            Action::Salvage => write!(f, "salvage"),
            Action::Search => write!(f, "search"),
            Action::Absorb => write!(f, "absorb"),
            Action::Repair => write!(f, "repair"),
            Action::Mutate { bonus, target: Some(t) } => write!(f, "mutate {bonus} {t}"),
            Action::Mutate { bonus, target: None } => write!(f, "mutate {bonus}"),
            Action::Extract => write!(f, "extract"),
            Action::Escape => write!(f, "escape"),
            Action::EndTurn => write!(f, "end_turn"),
            Action::Go { to } => write!(f, "go {} {}", to.q, to.r),
            Action::March { to } => write!(f, "march {} {}", to.q, to.r),
        }
    }
}

/// What `speed` means, for the rules text, the UNITS header and the MCP instructions. Every unit
/// has 3 AP (`Stats::max_ap`; one more with Steam Heart and one more with the perk boiler) and a move costs
/// 1 AP.
pub const SPEED_RULE: &str = "speed only sets the turn order; every unit has 3 AP (Steam Heart and the perk boiler \
                              each give 1 more) and an enemy moves up to 3 hexes per turn (a turned pilot \
                              with Steam Heart or boiler: 1 more for each)";

/// How `go` works, for the rules text, the parse errors and the MCP instructions.
pub const GO_RULE: &str = "go q r = repeated move toward a hex, seen or unseen, up to your AP";
const GO_HELP: &str = "Use 'go <q> <r>' with the absolute coordinates of a hex of the map, e.g. 'go 3 -2'. The hex can be \
                       unseen, for example in the direction of the APEX SIGN; the walk stops when an enemy comes into sight.";

/// How many rounds one `march` covers: the current round and the next ones. It stops at the first squad turn after them.
pub const MARCH_ROUNDS: u32 = 3;
const MARCH_HELP: &str = "Use 'march <q> <r>' with the absolute coordinates of a hex of the map, e.g. 'march 3 -2'. The whole \
                          squad walks there, for up to 3 rounds; it works only without an enemy in sight.";
const MUTATE_HELP: &str = "Use 'mutate <key>' for the active unit, e.g. 'mutate hide', or 'mutate <key> <unit id>' for another \
                           squad unit, e.g. 'mutate hide 2'.";

/// One sign of hidden enemies (the SIGNS line): the nearest squad unit senses movement in a
/// direction and a distance band. Hidden enemies with the same unit, direction and band share one
/// sign (`count`). It never holds the position, the id or the state of an enemy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Sign {
    /// Id of the squad unit that senses the movement.
    pub unit: u32,
    /// `E`, `NE`, `NW`, `W`, `SW` or `SE` (see `vision::direction`).
    pub direction: &'static str,
    /// `1-3` or `4-6` hexes.
    pub band: &'static str,
    /// The number of hidden enemies behind this sign (at least 1).
    pub count: u32,
}

/// The far sign (the FAR SIGN line): when the squad senses no normal sign, one squad unit senses the
/// nearest hidden enemy. Like `Sign` it never holds the position, the id or the state of the enemy.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct FarSign {
    /// Id of the squad unit that is nearest to the hidden enemy.
    pub unit: u32,
    /// `E`, `NE`, `NW`, `W`, `SW` or `SE` (see `vision::direction`).
    pub direction: &'static str,
    /// One of `vision::FAR_BANDS`.
    pub band: &'static str,
}

/// One BLIGHT WARNING line: a squad unit that turns into an enemy soon, or before the unit can
/// reach the landing zone.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BlightWarning {
    /// Id of the squad unit.
    pub unit: u32,
    /// The mutation of the unit now.
    pub mutation: u32,
    /// The unit turns at the start of its turn in this round (with the kills it has now).
    pub turn_round: u32,
    /// The round in which the unit can reach the nearest landing hex. `null` when `go` knows no
    /// route to one.
    pub arrival_round: Option<u32>,
    /// The number of turns the unit needs for the walk (text only).
    #[serde(skip)]
    turns: u32,
    /// `None` without the escape device. Else true when the unit has a turn for `escape` before it turns
    /// (text only).
    #[serde(skip)]
    escape: Option<bool>,
}

/// What the squad saw before an action of a batch (`Game::batch_watch`), to find out whether the
/// batch must stop (`Game::batch_stop_reason`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchWatch {
    /// Ids of the awake enemies in sight.
    awake_in_sight: Vec<u32>,
    /// Ids of the enemies in sight that do not hunt yet (dormant, or the roaming apex).
    dormant_in_sight: Vec<u32>,
    /// (id, name, HP) of each squad unit on the map, by id.
    squad_hp: Vec<(u32, String, u32)>,
    /// (id, mutation level) of each squad unit on the map, by id.
    squad_levels: Vec<(u32, u32)>,
    /// Kills so far.
    kills: u32,
    /// True when the apex hunts. The squad always knows this (`Game::apex_state`).
    apex_hunting: bool,
}

/// The state before one action of a `march`, to find out whether the march must stop (`Game::march_stops`).
struct MarchWatch {
    batch: BatchWatch,
    /// The HP that each squad unit lost so far (`Game::damage_taken`): a healing in the same action does not hide a loss.
    damage_taken: [u32; 3],
    /// Ids of the squad units that are not unstable.
    stable: Vec<u32>,
    /// The newest known track of the apex (`Tracks::newest_known`).
    newest_track: Option<Track>,
    /// The number of cues so far.
    cues: usize,
}

/// The strength of an attack, jab or harpoon before the target takes something off.
#[derive(Clone, Copy, Debug)]
struct Blow {
    damage: u32,
    /// True when the blow ignores the carapace of the apex (harpoon).
    pierce: bool,
}

impl Blow {
    const JAB: Blow = Blow { damage: JAB_DAMAGE, pierce: false };
    const HARPOON: Blow = Blow { damage: HARPOON_DAMAGE, pierce: true };

    /// The basic attack of a unit with these stats.
    fn attack(stats: Stats) -> Blow {
        Blow { damage: stats.damage, pierce: false }
    }
}

/// What happens to the unplayed hand of a squad unit at the end of its turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HandFate {
    /// No awake enemy in sight is within `DISCARD_RANGE` of the unit (a dormant enemy does not
    /// count): the hand is kept.
    KeepNoEnemy,
    /// An awake enemy in sight is within `DISCARD_RANGE`, but none was at the start of the turn (it
    /// came near or into sight, or woke during the turn, for example after an attack on a dormant
    /// enemy), and fewer than `Action::ATTACK_AP` AP are left: the hand is kept.
    KeepNewSight,
    /// The unplayed hand goes to the discard pile.
    Discard,
}

/// Why a unit cannot use an Aim now (`Game::aim_problem`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AimProblem {
    /// The Aim and the hit after it need `needs` AP. `hit`: the jab or harpoon for this hit, `None` for an attack.
    FewAp { hit: Option<Card>, needs: u32 },
    /// An enemy is in sight, but no hit of the unit reaches one from its hex.
    NoTarget,
    /// No enemy is in sight.
    NoEnemy,
}

impl HandFate {
    /// Why the hand is kept, for the end-of-turn event. Empty for `Discard`.
    fn reason(self) -> String {
        match self {
            HandFate::KeepNoEnemy => format!("no awake enemy in sight within {DISCARD_RANGE} hexes"),
            HandFate::KeepNewSight => {
                format!("no awake enemy in sight was within {DISCARD_RANGE} hexes at the start of the turn")
            }
            HandFate::Discard => String::new(),
        }
    }
}

/// AP cost of the basic action `repair`.
pub const REPAIR_AP: u32 = 2;
/// HP that a `repair` gives to the unit itself, up to its max HP. A mechanic restores
/// `MECHANIC_REPAIR_HP`.
pub const REPAIR_HP: u32 = 4;

/// Squad-wide blight (the mutation clock): it rises by 1 at the start of each round after this one.
pub const MUTATION_PER_ROUND_AFTER: u32 = 5;
/// From this mutation on (blight plus own kills, `Game::mutation`) a squad unit is `unstable`: its
/// Regrowth stops.
pub const MUTATION_LIMIT: u32 = 12;
/// The highest blight level, and the limit of the personal mutation: a squad unit whose mutation is
/// this or more at the start of its own turn turns into an enemy (`Game::turn_pilot`).
pub const TURN_LIMIT: u32 = 15;

/// The blight level in round `round`: 0 up to round `MUTATION_PER_ROUND_AFTER`, then 1 more each
/// round, at most `TURN_LIMIT`.
pub fn blight_for_round(round: u32) -> u32 {
    round.saturating_sub(MUTATION_PER_ROUND_AFTER).min(TURN_LIMIT)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Event {
    pub round: u32,
    pub text: String,
    /// True for an event on the ship. Its round is 0, as for the landing of an expedition.
    #[serde(skip)]
    pub ship: bool,
}

impl Event {
    /// `[ship]` or `[round 3]`, for the text outputs.
    pub fn tag(&self) -> String {
        if self.ship { "[ship]".to_string() } else { format!("[round {}]", self.round) }
    }
}

/// The cost of a `go` (`Game::go_preview`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GoPreview {
    /// The steps of the whole way.
    pub steps: u32,
    /// The AP that the unit uses in this turn: the whole way, or as many steps as its AP allow.
    pub ap_cost: u32,
    /// The way crosses ground that the squad has not seen (or ends on it), so the real way can be longer.
    pub through_unseen: bool,
    /// The warning when the walk ends the turn on the landing zone (`Game::no_extract_warning`).
    pub warning: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActionInfo {
    pub action: String,
    pub ap_cost: u32,
    pub description: String,
    /// Hit chance in percent for attacks, jabs and harpoons. `None` for all other actions.
    pub hit_chance: Option<u32>,
    /// The damage part of `description` for attacks, jabs and harpoons, for example
    /// `2 damage (carapace 1: damage -1)`. `None` for all other actions. For the render mode; not in the
    /// JSON, because the description has it.
    #[serde(skip)]
    pub damage: Option<String>,
    /// The warning in `description`, word for word: the mutation after a kill or an `absorb`, `[wakes ...]`, an Aim
    /// without a later attack, the end of the turn on the landing zone (`Game::no_extract_warning`), the hand that `salvage` discards
    /// (or its new cards that the end of the turn discards), what an `escape` loses, and the AP and cards
    /// that `end_turn` loses.
    /// `None` without a warning. For the render mode, like `damage`.
    #[serde(skip)]
    pub warning: Option<String>,
}

/// The cards of a squad unit as players see them. The draw order stays hidden.
#[derive(Serialize)]
struct CardsView {
    hand: Vec<Card>,
    draw_pile: usize,
    discard_pile: usize,
}

#[derive(Serialize)]
struct UnitView {
    id: u32,
    name: String,
    faction: Faction,
    pos: Hex,
    /// The terrain under the unit (the text map draws the unit over it).
    terrain: Terrain,
    hp: u32,
    max_hp: u32,
    ap: u32,
    max_ap: u32,
    speed: u32,
    damage: u32,
    /// The farthest hex distance of the basic attack (1 = adjacent only).
    range: u32,
    active: bool,
    /// `null` for enemies (they have no deck).
    cards: Option<CardsView>,
    /// The one-use items with the uses left. Empty for enemies.
    items: Vec<ItemUses>,
    /// Squad units: `aimed`, `braced`. Enemies: `dormant`, `roaming` (the apex) or `hunting`; a turned
    /// pilot has `hunting` and `turned`.
    statuses: Vec<&'static str>,
    /// The personal mutation (`Game::mutation`). `null` for enemies, like the next four fields (but a
    /// turned pilot shows its bonuses in `mutations`).
    mutation: Option<u32>,
    /// The rounds until the unit turns into an enemy, counting only the blight (`Game::turns_in`).
    turns_in: Option<u32>,
    /// 0 to 3.
    mutation_level: Option<u32>,
    /// The chosen bonuses, by key.
    mutations: Option<Vec<Bonus>>,
    /// The bonuses the unit can choose from now, by key. Empty when no choice is open.
    mutation_offer: Option<Vec<Bonus>>,
    /// The mech model, by key. `null` for enemies that were never a squad unit, like `upgrades`.
    mech: Option<Model>,
    /// The trait of the pilot, by key. `null` without one.
    #[serde(rename = "trait")]
    skill: Option<Trait>,
    /// The upgrades of the mech, by key. `null` for enemies that were never a squad unit.
    upgrades: Option<Vec<Upgrade>>,
    /// The perks of this run, by key. `null` for enemies that were never a squad unit.
    perks: Option<Vec<Perk>>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

#[derive(Serialize)]
struct TileView {
    q: i32,
    r: i32,
    /// Omitted for unseen tiles. Remembered tiles show the terrain the squad last saw.
    #[serde(skip_serializing_if = "Option::is_none")]
    terrain: Option<Terrain>,
    visibility: Sight,
    /// `true` on landing-zone hexes (omitted otherwise). Always shown, even when unseen.
    #[serde(skip_serializing_if = "is_false")]
    landing: bool,
}

/// One living enemy's attack on its next turn if no unit moves first (the THREATS view).
struct Threat {
    enemy: Entity,
    /// The hex it steps to before the attack (`ai::plan_attack`). `None` when it attacks from
    /// where it stands, or when it cannot attack.
    move_to: Option<Hex>,
    /// The squad unit it will attack (`ai::plan_attack`). `None` when no squad unit is in range of
    /// the enemy's hex or of a hex it could step to first.
    target: Option<Entity>,
    /// Every living squad unit within the enemy's range of the attack hex (`move_to`, else the
    /// enemy's hex), sorted by id, each with the enemy's hit chance on it from that hex now.
    in_range: Vec<(Entity, HitChance)>,
    /// The steam trap that stops the enemy before an attack (`ai::trap_stop`): the hex of its last step and
    /// the hex of the trap. Then the other fields are empty.
    trap: Option<(Hex, Hex)>,
}

/// A squad unit within an enemy's range, as the JSON state shows it.
#[derive(Serialize)]
struct InRangeView {
    unit: u32,
    hit_chance: HitChance,
    /// One hit takes all HP of this unit (`Game::is_lethal`).
    lethal: bool,
}

/// One entry of `threats` in the JSON state.
#[derive(Serialize)]
struct ThreatView {
    enemy: u32,
    /// A dormant enemy does nothing on its next turn: no step, no target.
    dormant: bool,
    /// The roaming apex does not attack on its next turn: no target.
    roaming: bool,
    /// The hex the enemy steps to before it attacks; `null` when it attacks from where it stands
    /// (or cannot attack).
    move_to: Option<Hex>,
    /// `null` when no squad unit is in range.
    target: Option<u32>,
    /// One hit takes all HP of the target. False without a target.
    lethal: bool,
    in_range: Vec<InRangeView>,
    /// The hex of the steam trap that stops the enemy before an attack; `null` without one.
    trap: Option<Hex>,
}

/// `apex` in the JSON state. It never holds the position of an apex out of sight.
#[derive(Serialize)]
struct ApexView {
    name: &'static str,
    state: ApexState,
    /// The apex sign; `null` when the apex is in sight or dead, or when the game is over.
    sign: Option<ApexSign>,
    /// Omitted when the apex is out of sight or dead.
    #[serde(skip_serializing_if = "Option::is_none")]
    hp: Option<u32>,
}

/// `blight` in the JSON state.
#[derive(Serialize)]
struct BlightView {
    level: u32,
    limit: u32,
    /// Rounds until the limit (`Game::blight_rounds_left`); 0 at the limit.
    rounds_left: u32,
}

/// `repair` in the JSON state: the rule values, and whether the active unit can do it now.
#[derive(Serialize)]
struct RepairView {
    ap_cost: u32,
    /// The most HP that one repair of the active unit gives.
    hp: u32,
    /// An awake enemy in sight at this distance or less stops a repair.
    enemy_range: i32,
    /// True when `repair` is a legal action of the active unit now.
    legal: bool,
}

#[derive(Serialize)]
struct Snapshot {
    seed: u64,
    /// The key of the planet.
    planet: Planet,
    round: u32,
    /// `null` while play continues.
    outcome: Option<Outcome>,
    /// `null` when the game is over.
    active_unit: Option<u32>,
    /// Unit ids in turn order; `null` for an enemy out of sight (`unknown enemy` in the text).
    turn_order: Vec<Option<u32>>,
    /// Minerals of this expedition (mining and salvage).
    minerals: u32,
    /// Bio material of this expedition (destroyed Blightlings and Spitters, and absorbed pods).
    bio: u32,
    /// Apex parts of this expedition (the destroyed apex).
    apex_parts: u32,
    /// The squad-wide blight (mutation clock).
    blight: BlightView,
    /// The basic action `repair`.
    repair: RepairView,
    /// Enemies destroyed so far (the apex too).
    kills: u32,
    /// The apex: its death and an extraction are the goal.
    apex: ApexView,
    /// Living enemies (the apex too), in sight or not.
    enemies_remaining: u32,
    /// Living enemies out of sight (not in `units`).
    hidden_enemies: u32,
    /// Ids of the extracted squad units, in the order they left.
    extracted: Vec<u32>,
    /// Ids of the squad units that left with the escape device, in the order they left.
    escaped: Vec<u32>,
    /// Squad units and the enemies in sight. Enemies out of sight are left out.
    units: Vec<UnitView>,
    /// For each enemy in sight, by id: its attack on its next turn if no unit moves first. Empty
    /// when the game is over.
    threats: Vec<ThreatView>,
    /// Signs of hidden enemies (direction and distance band only), in the order of the SIGNS line.
    signs: Vec<Sign>,
    /// The far sign; `null` when there is none (see `Game::far_sign`).
    far_sign: Option<FarSign>,
    /// All known tracks of the apex, the newest first. Empty after the death of the apex.
    tracks: Vec<Track>,
    /// Squad units that turn into enemies soon or before they reach the landing zone, by id.
    blight_warnings: Vec<BlightWarning>,
    /// All wrecks, salvaged or not, sorted by hex. The squad knows them from the start.
    wrecks: Vec<Wreck>,
    /// All supply caches, searched or not, sorted by hex. The squad knows them from the start.
    caches: Vec<Cache>,
    /// All blight pods, full or empty, sorted by hex. The squad knows them from the start.
    pods: Vec<Pod>,
    /// The steam traps on the map, in the order of their placement.
    traps: Vec<Trap>,
    map_radius: i32,
    vision_range: i32,
    alert_range: i32,
    tiles: Vec<TileView>,
}

pub struct Game {
    world: World,
    /// Units on the map in spawn order: squad (ids 1-3), Blightlings (ids 4-9), the apex (id 10), Spitters
    /// (ids 11 and 12). Dead and extracted units are removed.
    units: Vec<Entity>,
    /// Turn order of the current round. Only units on the map.
    order: Vec<Entity>,
    /// Index of the active unit in `order`.
    active: usize,
    /// The number of turns that have started, of all units (`begin_turn`). It tells two turns of the same
    /// unit apart.
    turn: u64,
    round: u32,
    seed: u64,
    /// The planet of this expedition: its terrain and its apex.
    planet: Planet,
    /// The upgrades of the ship.
    ship_upgrades: Vec<ShipUpgrade>,
    /// Seeded randomness: map, enemy spawns, deck shuffles (Ada, Brask, Cog), then attack rolls
    /// and reshuffles of discard piles, in the order they happen.
    rng: Rng,
    /// Seeded randomness of the mutation offers only. It comes from the seed, but it is separate
    /// from `rng`, so offers never change maps, spawns, decks or attack rolls.
    offer_rng: Rng,
    /// Seeded randomness of the apex only (its spawn and waypoints, see `apex::apex_rng`).
    apex_rng: Rng,
    /// False after the death of the apex.
    apex_alive: bool,
    /// The tracks of the apex, and what the squad knows about them.
    tracks: Tracks,
    /// The first round with the apex in sight.
    apex_seen_round: Option<u32>,
    map: HexMap,
    events: Vec<Event>,
    outcome: Option<Outcome>,
    /// The materials that the squad has collected in this expedition. They have no use in the fight;
    /// the squad carries them to the ship when it extracts.
    materials: Materials,
    /// What the squad sees and remembers. Updated after every action and every death.
    fog: Fog,
    /// The landing-zone hexes (`Game::landing_zone`).
    landing: BTreeSet<Hex>,
    /// The wrecks, sorted by hex (`wreck::place` with its own rng).
    wrecks: Vec<Wreck>,
    /// The supply caches, sorted by hex (`cache::place` with its own rng).
    caches: Vec<Cache>,
    /// The blight pods, sorted by hex (`pod::place` with its own rng).
    pods: Vec<Pod>,
    /// The steam traps on the map, in the order of their placement. A trap leaves the list when it snaps.
    traps: Vec<Trap>,
    /// Enemies destroyed so far.
    kills: u32,
    /// Extracted squad units (id, name), in the order they left.
    extracted: Vec<(u32, String)>,
    /// Squad units that left with the escape device (id, name), in the order they left.
    escaped: Vec<(u32, String)>,
    /// The HP that hits took off each squad unit so far (index = id - 1). It stops when the unit turns.
    damage_taken: [u32; 3],
    /// The results of the squad units that left the game, in the order they left.
    unit_reports: Vec<UnitReport>,
    /// Squad-wide blight level (the mutation clock), `blight_for_round(round)`. Raised in
    /// `start_round`; no randomness.
    blight: u32,
    /// True when an awake (not dormant) enemy in sight was within `DISCARD_RANGE` of the active unit
    /// when its turn started (`begin_turn`). At the end of the turn a unit with fewer than
    /// `Action::ATTACK_AP` AP left keeps its unplayed hand when this is false (an awake enemy came
    /// near or into sight, or an enemy in sight woke, during the turn).
    awake_enemy_at_turn_start: bool,
    /// True when the active unit stood outside the landing zone when its turn started
    /// (`begin_turn`). Then a turn that reaches the landing zone does not end at 0 AP (`act`).
    turn_started_off_landing: bool,
    /// The visible effects of the last `act`, only for display (`Game::cues`).
    cues: Vec<Cue>,
    /// Tests only: for each cue, the hexes that the squad saw at its moment.
    #[cfg(test)]
    cue_sight: Vec<BTreeSet<Hex>>,
    /// Tests only: rolls that `roll_percent` returns before it uses `rng`.
    #[cfg(test)]
    forced_rolls: VecDeque<u32>,
}

impl Game {
    pub const MAP_RADIUS: i32 = 12;
    /// Enemies spawn at least this far from (0, 0).
    pub const ENEMY_MIN_DISTANCE: i32 = 8;
    /// Enemies spawn at most this far from (0, 0) (unless the map has too few candidates; see
    /// `pick_enemy_hexes`).
    pub const ENEMY_MAX_DISTANCE: i32 = 10;
    /// Enemies spawn at least this far from each other.
    pub const ENEMY_SPACING: i32 = 3;
    /// A dormant enemy wakes when a squad unit is at most this far away.
    pub const ALERT_RANGE: i32 = 4;
    /// Start hexes of Ada, Brask and Cog.
    pub const SQUAD_START: [Hex; 3] = [Hex::new(0, 0), Hex::new(1, 0), Hex::new(0, 1)];
    pub const SQUAD_DAMAGE: u32 = 3;
    pub const ENEMY_DAMAGE: u32 = 4;
    /// Max HP of every Blightling: four squad attacks (3 damage each) to destroy one.
    pub const ENEMY_MAX_HP: u32 = 12;
    /// Range of the basic attack of a Blightling: adjacent only.
    pub const MELEE_RANGE: u32 = 1;
    /// Jab (a card) reaches adjacent enemies only, whatever the range of the unit.
    pub const JAB_RANGE: u32 = 1;
    /// Squad minerals gained by mining one rock.
    pub const MINERALS_PER_ROCK: u32 = gear::MINE_MINERALS;
    /// The names of the first pilots, for the places 1-3 (`Model::START` has their mechs).
    const FIRST_PILOTS: [&'static str; 3] = ["Ada", "Brask", "Cog"];
    /// Mixed into the seed of `offer_rng` (the text "mutation" in ASCII), so that it does not
    /// repeat the values of `rng`.
    const OFFER_SEED: u64 = 0x6d75_7461_7469_6f6e;
    const FIRST_ENEMY_ID: u32 = 4;
    /// The enemies (name, speed), ids 4-9 in this order.
    const ENEMIES: [(&'static str, u32); 6] = [
        ("Blightling a", 6),
        ("Blightling b", 5),
        ("Blightling c", 4),
        ("Blightling d", 3),
        ("Blightling e", 3),
        ("Blightling f", 2),
    ];

    /// The landing zone: the three squad start hexes and all their neighbours. These hexes are
    /// always plain, and squad units extract from them.
    pub fn landing_zone() -> BTreeSet<Hex> {
        Self::SQUAD_START.iter().flat_map(|h| std::iter::once(*h).chain(h.neighbors())).collect()
    }

    /// The map of a seed on `planet`: `HexMap::generate` (one `rng.below(100)` per hex), then every
    /// landing-zone hex becomes plain, then the connectivity pass (`HexMap::keep_reachable` from
    /// (0, 0)) turns every passable hex that the landing zone cannot reach into rock. Only the
    /// generation uses the rng.
    pub fn generate_map(planet: Planet, rng: &mut Rng) -> HexMap {
        let mut map = HexMap::generate(Self::MAP_RADIUS, planet.terrain(), rng);
        for h in Self::landing_zone() {
            map.set(h, Terrain::Plain);
        }
        map.keep_reachable(Hex::new(0, 0));
        map
    }

    /// The first squad: Ada, Brask and Cog with the start models.
    pub fn basic_squad() -> [SquadMember; 3] {
        [0, 1, 2].map(|seat| Self::basic_member(seat, Self::FIRST_PILOTS[seat]))
    }

    /// A pilot without a trait in the start model of place `seat` (0 to 2, the id is `seat + 1`), without
    /// upgrades.
    pub fn basic_member(seat: usize, name: &str) -> SquadMember {
        SquadMember { name: name.to_string(), model: Model::START[seat], skill: None, upgrades: Vec::new() }
    }

    /// The start stats of this member: the model, the trait and the upgrades.
    pub fn squad_stats(member: &SquadMember) -> Stats {
        let mut stats = member.model.stats();
        match member.skill {
            Some(Trait::Veteran) => stats.max_hp += VETERAN_HP,
            // Checked where they apply: `hit_chance_from`, `repair_max`.
            Some(Trait::Gunner | Trait::Mechanic) | None => {}
        }
        for upgrade in &member.upgrades {
            match upgrade {
                Upgrade::Plating => stats.max_hp += gear::PLATING_HP,
                Upgrade::Piston => stats.damage += gear::PISTON_DAMAGE,
                // Checked where they apply: `hit_chance_from`, `damage_on`, `has_escape`, `squad_deck`.
                Upgrade::Lens | Upgrade::Piercer | Upgrade::Escape | Upgrade::Springs => {}
            }
        }
        stats
    }

    /// The starting deck of this member: the deck of the model, and the leaps of the upgrade springs.
    pub fn squad_deck(member: &SquadMember) -> Vec<Card> {
        let mut deck = member.model.deck().to_vec();
        if member.upgrades.contains(&Upgrade::Springs) {
            deck.extend([Card::Leap; gear::SPRINGS_LEAPS]);
        }
        deck
    }

    /// An expedition of the first squad without upgrades on Rustmoor.
    pub fn new(seed: u64) -> Self {
        Self::with_squad(seed, &Self::basic_squad())
    }

    /// An expedition of this squad on Rustmoor (see `on_planet`).
    pub fn with_squad(seed: u64, squad: &[SquadMember; 3]) -> Self {
        Self::on_planet(seed, Planet::Rustmoor, squad)
    }

    /// An expedition of this squad on `planet`: the member at index i is unit i + 1, with the stats and the
    /// deck of its mech model, and with its trait and upgrades. The squad changes nothing on the map of the
    /// seed. The planet sets the terrain and the apex.
    pub fn on_planet(seed: u64, planet: Planet, squad: &[SquadMember; 3]) -> Self {
        Self::build(seed, planet, squad, true)
    }

    /// `on_planet`. Only tests set `spitters` to false: then no Spitter spawns, and all else is the same.
    fn build(seed: u64, planet: Planet, squad: &[SquadMember; 3], spitters: bool) -> Self {
        let mut rng = Rng::new(seed);
        let map = Self::generate_map(planet, &mut rng);
        let mut world = World::new();
        let mut units = Vec::new();

        for (i, (member, pos)) in squad.iter().zip(Self::SQUAD_START).enumerate() {
            let stats = Self::squad_stats(member);
            let e = spawn(&mut world, i as u32 + 1, &member.name, Faction::Squad, pos, stats);
            world.entity_mut(e).insert((member.model, Upgrades(member.upgrades.clone())));
            if let Some(skill) = member.skill {
                world.entity_mut(e).insert(skill);
            }
            units.push(e);
        }

        // Enemy positions are drawn after the map, so a seed still gives the same map. Every
        // enemy starts dormant.
        let enemies = Self::ENEMIES;
        let spots = pick_enemy_hexes(&map, &Self::SQUAD_START, enemies.len(), &mut rng);
        for (i, ((name, speed), pos)) in enemies.into_iter().zip(spots).enumerate() {
            let stats =
                Stats { speed, max_ap: 3, max_hp: Self::ENEMY_MAX_HP, damage: Self::ENEMY_DAMAGE, range: Self::MELEE_RANGE };
            let e = spawn(&mut world, Self::FIRST_ENEMY_ID + i as u32, name, Faction::Enemy, pos, stats);
            world.entity_mut(e).insert(Dormant);
            units.push(e);
        }

        // The apex uses its own rng, so it changes nothing else. It roams at the start.
        let mut apex_rng = apex::apex_rng(seed);
        let taken: BTreeSet<Hex> = units.iter().map(|e| world.get::<Pos>(*e).expect("pos").0).collect();
        let kind = planet.apex();
        let apex_name = kind.name;
        let stats =
            Stats { speed: kind.speed, max_ap: apex::APEX_AP, max_hp: kind.hp, damage: kind.damage, range: kind.range };
        let at = apex::spawn_hex(&map, &taken, &mut apex_rng);
        let apex = spawn(&mut world, APEX_ID, apex_name, Faction::Enemy, at, stats);
        world.entity_mut(apex).insert((Dormant, Apex::default()));
        units.push(apex);

        // The wrecks use their own rng too. No unit stands on one at the start.
        let mut taken: BTreeSet<Hex> = units.iter().map(|e| world.get::<Pos>(*e).expect("pos").0).collect();
        let wrecks = wreck::place(&map, &taken, &mut wreck::wreck_rng(seed));
        // The supply caches have their own rng too. A cache is never on a wreck.
        taken.extend(wrecks.iter().map(|w| w.pos));
        let caches = cache::place(&map, &taken, &mut cache::cache_rng(seed));
        // The blight pods have their own rng too. A pod is never on a wreck or a cache.
        taken.extend(caches.iter().map(|c| c.pos));
        let pods = pod::place(&map, &taken, &mut pod::pod_rng(seed));
        // The Spitters come last, also with their own rng, so they move nothing else.
        if spitters {
            taken.extend(pods.iter().map(|p| p.pos));
            let enemies: Vec<Hex> =
                units[squad.len()..].iter().map(|e| world.get::<Pos>(*e).expect("pos").0).collect();
            let spots = spitter::place(&map, &taken, &enemies, &mut spitter::spitter_rng(seed));
            for ((id, name, _, speed), pos) in SPITTERS.into_iter().zip(spots) {
                let stats =
                    Stats { speed, max_ap: SPITTER_AP, max_hp: SPITTER_HP, damage: SPITTER_DAMAGE, range: SPITTER_RANGE };
                let e = spawn(&mut world, id, name, Faction::Enemy, pos, stats);
                world.entity_mut(e).insert(Dormant);
                units.push(e);
            }
        }

        // Decks are shuffled after the enemy spawns, so a seed still gives the same spawns.
        // Only squad units get a deck.
        for (member, e) in squad.iter().zip(&units) {
            let mut deck = Deck::new(&Self::squad_deck(member));
            rng.shuffle(&mut deck.draw);
            world.entity_mut(*e).insert((deck, Mutation::default(), Perks::default()));
        }

        let mut game = Game {
            world,
            units,
            order: Vec::new(),
            active: 0,
            turn: 0,
            round: 0,
            seed,
            planet,
            ship_upgrades: Vec::new(),
            rng,
            offer_rng: Rng::new(seed ^ Self::OFFER_SEED),
            apex_rng,
            apex_alive: true,
            tracks: Tracks::default(),
            apex_seen_round: None,
            map,
            events: Vec::new(),
            outcome: None,
            materials: Materials::default(),
            fog: Fog::default(),
            landing: Self::landing_zone(),
            wrecks,
            caches,
            pods,
            traps: Vec::new(),
            kills: 0,
            extracted: Vec::new(),
            escaped: Vec::new(),
            damage_taken: [0; 3],
            unit_reports: Vec::new(),
            blight: 0,
            awake_enemy_at_turn_start: false,
            turn_started_off_landing: false,
            cues: Vec::new(),
            #[cfg(test)]
            cue_sight: Vec::new(),
            #[cfg(test)]
            forced_rolls: VecDeque::new(),
        };
        game.refresh();
        game.log(format!(
            "The squad lands on the planet at the landing zone (L). {} Blightlings and {} Spitters lurk somewhere on \
             the map, dormant until disturbed. The apex monster {apex_name} roams far from the landing zone. Destroy the \
             {apex_name} and extract at the landing zone.",
            Self::ENEMIES.len(),
            SPITTERS.len()
        ));
        game.lay_old_trail(at);
        game.learn_tracks();
        game.check_outcome();
        game.start_round();
        game.run_enemy_turns();
        // The cues belong to `act`.
        game.clear_cues();
        game
    }

    /// The same game with these upgrades of the ship. They change only what the squad knows.
    pub fn with_ship_upgrades(mut self, upgrades: &[ShipUpgrade]) -> Self {
        self.ship_upgrades = upgrades.to_vec();
        self
    }

    /// Enemies destroyed so far (the apex too).
    pub fn kills(&self) -> u32 {
        self.kills
    }

    /// True when `h` is a landing-zone hex.
    pub fn is_landing(&self, h: Hex) -> bool {
        self.landing.contains(&h)
    }

    /// The fog state of hex `h` for the squad.
    pub fn sight(&self, h: Hex) -> Sight {
        self.fog.sight(h)
    }

    /// Names of the extracted squad units, in the order they left.
    pub fn extracted(&self) -> Vec<&str> {
        self.extracted.iter().map(|(_, n)| n.as_str()).collect()
    }

    /// Names of the squad units that left with the escape device, in the order they left.
    pub fn escaped(&self) -> Vec<&str> {
        self.escaped.iter().map(|(_, n)| n.as_str()).collect()
    }

    /// The results of the squad units that left the game so far, by id. After the end of the game: all units.
    pub fn unit_reports(&self) -> Vec<UnitReport> {
        let mut out = self.unit_reports.clone();
        out.sort_by_key(|r| r.id);
        out
    }

    /// True after the death of the apex.
    pub fn apex_destroyed(&self) -> bool {
        !self.apex_alive
    }

    /// `(draw pile, discard pile)` sizes of the active unit. `None` when the game is over or the
    /// active unit has no deck.
    pub fn active_piles(&self) -> Option<(usize, usize)> {
        if self.outcome.is_some() {
            return None;
        }
        self.deck(self.active_unit()).map(|d| (d.draw.len(), d.discard.len()))
    }

    /// True for an enemy that does not hunt yet: a dormant Blightling or Spitter, or the roaming apex.
    fn is_unaware(&self, e: Entity) -> bool {
        self.world.get::<Dormant>(e).is_some()
    }

    fn is_apex(&self, e: Entity) -> bool {
        self.world.get::<Apex>(e).is_some()
    }

    /// True for a dormant Blightling or Spitter.
    pub(crate) fn is_dormant(&self, e: Entity) -> bool {
        self.is_unaware(e) && !self.is_apex(e)
    }

    /// True for the apex before it hunts.
    pub(crate) fn is_roaming(&self, e: Entity) -> bool {
        self.is_unaware(e) && self.is_apex(e)
    }

    /// True for a turned pilot.
    fn is_turned(&self, e: Entity) -> bool {
        self.world.get::<Turned>(e).is_some()
    }

    /// The planet of this expedition.
    pub fn planet(&self) -> Planet {
        self.planet
    }

    /// The name of the apex of this planet, also after its death.
    pub fn apex_name(&self) -> &'static str {
        self.planet.apex().name
    }

    /// The living apex.
    fn apex(&self) -> Option<Entity> {
        self.entity_by_id(APEX_ID)
    }

    /// What the apex does now. The squad knows it, also when the apex is out of sight.
    pub fn apex_state(&self) -> ApexState {
        if !self.apex_alive {
            ApexState::Dead
        } else if self.apex().is_some_and(|e| self.is_roaming(e)) {
            ApexState::Roaming
        } else {
            ApexState::Hunting
        }
    }

    /// The sign of the living apex out of sight: from the nearest squad unit (tie: lowest id), the
    /// direction and the distance band, and with the seismograph its hex. `None` when the apex is in sight or
    /// dead, or when the game is over.
    pub fn apex_sign(&self) -> Option<ApexSign> {
        if self.outcome.is_some() {
            return None;
        }
        let at = self.pos(self.apex().filter(|e| !self.in_sight(*e))?);
        let unit = self
            .units
            .iter()
            .copied()
            .filter(|e| self.unit(*e).faction == Faction::Squad)
            .min_by_key(|e| (self.pos(*e).distance(at), self.unit(*e).id))?;
        let from = self.pos(unit);
        Some(ApexSign {
            unit: self.unit(unit).id,
            direction: vision::direction(from, at)?,
            band: apex::band(from.distance(at))?,
            blocked: from.distance(at) <= VISION_RANGE,
            pos: self.ship_upgrades.contains(&ShipUpgrade::Seismograph).then_some(at),
        })
    }

    /// `APEX SIGN: the Brassback is to the NE of Cog [3], 10-12 hexes away` with a newline, or an
    /// empty string when there is no apex sign. An apex in the vision range of the squad gets `, hidden by rock
    /// or ridge` (`ApexSign::blocked`). With the seismograph also `; seismograph: at (5, -4)`.
    fn apex_sign_text(&self) -> String {
        let Some(s) = self.apex_sign() else {
            return String::new();
        };
        let who = self.entity_by_id(s.unit).map(|u| self.label(u)).unwrap_or_default();
        let apex_name = self.apex_name();
        let exact = s.pos.map(|at| format!("; {}: at {at}", ShipUpgrade::Seismograph)).unwrap_or_default();
        let blocked = if s.blocked { ", hidden by rock or ridge" } else { "" };
        format!("APEX SIGN: the {apex_name} is to the {} of {who}, {} hexes away{blocked}{exact}\n", s.direction, s.band)
    }

    /// True when the squad knows where unit `e` is: squad units always, enemies only on a visible hex.
    fn in_sight(&self, e: Entity) -> bool {
        self.unit(e).faction == Faction::Squad || self.fog.is_visible(self.pos(e))
    }

    /// Updates the fog from the living squad units, then wakes every dormant or roaming enemy within
    /// `ALERT_RANGE` of a squad unit. A wake is logged when the enemy is in sight now or was in
    /// sight before the fog update (a step can take it out of sight: the new hex sees less than
    /// the old one). Uses no randomness.
    fn refresh(&mut self) {
        let seen_before: Vec<Entity> = self.enemies_in_sight();
        let squad: Vec<Hex> =
            self.units.iter().filter(|e| self.unit(**e).faction == Faction::Squad).map(|e| self.pos(*e)).collect();
        self.fog.update(&self.map, squad.iter().copied());
        let seen_now = self.enemies_in_sight();
        for e in seen_before.iter().filter(|e| !seen_now.contains(e)) {
            self.cue(Cue::Lost { unit: self.unit(*e).id });
        }
        for e in seen_now.iter().filter(|e| !seen_before.contains(e)) {
            self.cue(Cue::Seen { unit: self.cue_unit(*e), at: self.pos(*e) });
        }
        let near: Vec<Entity> = self
            .units
            .iter()
            .copied()
            .filter(|e| self.is_unaware(*e) && squad.iter().any(|s| s.distance(self.pos(*e)) <= Self::ALERT_RANGE))
            .collect();
        for e in near {
            self.wake_seen(e, "notices the squad", seen_before.contains(&e));
        }
        self.learn_tracks();
    }

    /// Lays the old trail to the spawn hex of the apex (`track::old_trail`), with its own rng.
    fn lay_old_trail(&mut self, spawn: Hex) {
        let visible: BTreeSet<Hex> = self.map.iter().map(|(h, _)| h).filter(|h| self.fog.is_visible(*h)).collect();
        let mut path = track::old_trail(&self.map, spawn, &visible, &mut track::track_rng(self.seed));
        path.push(spawn);
        for step in path.windows(2) {
            self.tracks.lay(step[0], step[1], 0);
        }
    }

    /// After a step of unit `e` from `from`: the apex leaves a track there. Nothing for the other units.
    fn leave_track(&mut self, e: Entity, from: Hex) {
        if self.is_apex(e) {
            self.tracks.lay(from, self.pos(e), self.round);
            // A trap can kill the apex before the next `refresh`.
            self.note_apex_seen();
        }
    }

    /// True when the squad sees the living apex now.
    fn apex_in_sight(&self) -> bool {
        self.apex().is_some_and(|e| self.in_sight(e))
    }

    /// Remembers the first round with the apex in sight.
    fn note_apex_seen(&mut self) {
        if self.apex_seen_round.is_none() && self.apex_in_sight() {
            self.apex_seen_round = Some(self.round);
        }
    }

    /// The squad learns the tracks that it sees now. Logged when the newest of them is newer than all known
    /// tracks, but not while the apex is in sight. Nothing after the death of the apex.
    fn learn_tracks(&mut self) {
        if !self.apex_alive {
            return;
        }
        self.note_apex_seen();
        let newest = self.tracks.learn(|h| self.fog.is_visible(h));
        if let Some(t) = newest.filter(|_| !self.apex_in_sight()) {
            self.log(format!(
                "The squad finds tracks of the {} at {}: it went {}, {}.",
                self.apex_name(),
                t.pos,
                t.direction,
                track::age_text(t.round, self.round)
            ));
        }
    }

    /// The tracks of the apex that the squad knows, the newest first. Empty after the death of the apex.
    pub fn tracks(&self) -> Vec<Track> {
        if self.apex_alive { self.tracks.known() } else { Vec::new() }
    }

    /// The number of hexes on which the squad found a track, also after the death of the apex.
    pub fn tracks_found(&self) -> u32 {
        self.tracks.found()
    }

    /// The first round with the apex in sight. `None` when the squad never saw it.
    pub fn apex_seen_round(&self) -> Option<u32> {
        self.apex_seen_round
    }

    /// `TRACKS: the Brassback went NE at (2, -3), 1 round ago; E at (1, -3), before the landing (+2 more known)` with a
    /// newline: the newest `TRACKS_SHOWN` known tracks. Empty without a known track and when the game is over.
    fn tracks_text(&self) -> String {
        let tracks = self.tracks();
        if tracks.is_empty() || self.outcome.is_some() {
            return String::new();
        }
        let parts: Vec<String> = tracks
            .iter()
            .take(TRACKS_SHOWN)
            .map(|t| format!("{} at {}, {}", t.direction, t.pos, track::age_text(t.round, self.round)))
            .collect();
        let more = match tracks.len().saturating_sub(TRACKS_SHOWN) {
            0 => String::new(),
            n => format!(" (+{n} more known)"),
        };
        format!("TRACKS: the {} went {}{more}\n", self.apex_name(), parts.join("; "))
    }

    /// Wakes a dormant or roaming enemy: it hunts for the rest of the game. See `wake_seen` for the log.
    fn wake(&mut self, e: Entity, why: &str) {
        self.wake_seen(e, why, false);
    }

    /// Wakes an enemy. Logged when it is in sight, and when `seen_before` (the squad saw the enemy
    /// before this action). An enemy out of sight now gets `; it is now out of sight` at the end of the
    /// event. The start of the apex hunt is always logged: with the reason, but without a position when the
    /// squad does not see it.
    fn wake_seen(&mut self, e: Entity, why: &str, seen_before: bool) {
        if self.world.entity_mut(e).take::<Dormant>().is_none() {
            return;
        }
        let in_sight = self.in_sight(e);
        if in_sight || seen_before {
            let gone = if in_sight { "" } else { "; it is now out of sight" };
            let text = format!("{} at {} {why} and starts hunting{gone}.", self.label(e), self.pos(e));
            self.log(text);
        } else if self.is_apex(e) {
            self.log(format!("The {} {why} and starts hunting (out of sight).", self.apex_name()));
        }
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// The visible effects of the last `act`, in their order. Empty after a rejected action. Only for display.
    pub fn cues(&self) -> &[Cue] {
        &self.cues
    }

    fn clear_cues(&mut self) {
        self.cues.clear();
        #[cfg(test)]
        self.cue_sight.clear();
    }

    fn cue(&mut self, cue: Cue) {
        self.cues.push(cue);
        #[cfg(test)]
        {
            let squad = self.units.iter().filter(|e| self.unit(**e).faction == Faction::Squad).map(|e| self.pos(*e));
            let visible = self.map.iter().map(|(h, _)| h).filter(|h| self.fog.is_visible(*h));
            let seen = squad.chain(visible).collect();
            self.cue_sight.push(seen);
        }
    }

    /// The values of unit `e` now, for a cue.
    fn cue_unit(&self, e: Entity) -> CueUnit {
        let Unit { id, name, .. } = self.unit(e).clone();
        CueUnit { id, name, hp: self.vitals(e).hp, max_hp: self.stats(e).max_hp }
    }

    /// The hex of unit `e`, when the squad knows where it is.
    fn seen_pos(&self, e: Entity) -> Option<Hex> {
        self.in_sight(e).then(|| self.pos(e))
    }

    /// `None` while play continues.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    /// Minerals the squad has collected in this expedition.
    pub fn minerals(&self) -> u32 {
        self.materials.minerals
    }

    /// The materials the squad has collected in this expedition.
    pub fn materials(&self) -> Materials {
        self.materials
    }

    /// True when the materials go to the ship: a unit extracted at the landing zone. An escape does not carry
    /// them.
    pub fn carries_materials(&self) -> bool {
        !self.extracted.is_empty()
    }

    /// Ids of the extracted squad units, in the order they left.
    pub fn extracted_ids(&self) -> Vec<u32> {
        self.extracted.iter().map(|(id, _)| *id).collect()
    }

    /// Ids of the squad units that left with the escape device, in the order they left.
    pub fn escaped_ids(&self) -> Vec<u32> {
        self.escaped.iter().map(|(id, _)| *id).collect()
    }

    /// `(level, limit)` of the squad-wide blight.
    pub fn blight(&self) -> (u32, u32) {
        (self.blight, TURN_LIMIT)
    }

    /// Rounds until the blight reaches `TURN_LIMIT`; 0 at the limit. While the blight rises
    /// (level 1 and more) this is `TURN_LIMIT - level`. Before it starts to rise (level 0,
    /// rounds 1 to `MUTATION_PER_ROUND_AFTER`) the rounds before the first rise are added, so the
    /// number is always the real count of rounds under the normal clock.
    pub fn blight_rounds_left(&self) -> u32 {
        self.rounds_until_blight(TURN_LIMIT)
    }

    /// Rounds until the blight level is `level` or more (see `blight_rounds_left`).
    fn rounds_until_blight(&self, level: u32) -> u32 {
        if self.blight >= level {
            0
        } else if self.blight > 0 {
            level - self.blight
        } else {
            (level + MUTATION_PER_ROUND_AFTER).saturating_sub(self.round).max(level)
        }
    }

    /// The personal mutation of a squad unit: the blight level plus `KILL_MUTATION` for each enemy
    /// the unit destroyed itself and `POD_MUTATION` for each pod it absorbed. `None` for enemies (turned
    /// pilots too).
    pub fn mutation(&self, e: Entity) -> Option<u32> {
        self.world.get::<Mutation>(e).filter(|_| !self.is_turned(e)).map(|m| self.blight + m.own())
    }

    /// Rounds until the mutation of squad unit `e` is at `TURN_LIMIT` with the kills and pods it has now;
    /// 0 at the limit. Each kill brings the limit `KILL_MUTATION` rounds nearer, and each pod `POD_MUTATION`.
    fn rounds_until_limit(&self, e: Entity) -> u32 {
        let own = self.world.get::<Mutation>(e).map_or(0, Mutation::own);
        self.rounds_until_blight(TURN_LIMIT.saturating_sub(own))
    }

    /// The rounds from now until squad unit `e` turns into an enemy, at the start of its turn, with the kills
    /// and pods it has now: until its mutation is at `TURN_LIMIT` (`rounds_until_limit`), or until its next turn when
    /// that is later (this round when its turn is still to come, else the next round). 0 = in this round.
    /// `None` for enemies.
    pub fn turns_in(&self, e: Entity) -> Option<u32> {
        self.mutation(e)?;
        // The active unit's turn has started, so it turns in a later round.
        Some(self.rounds_until_limit(e).max(u32::from(self.has_acted(e))))
    }

    /// True when the turn of `e` in this round has started already.
    fn has_acted(&self, e: Entity) -> bool {
        self.order.iter().position(|x| *x == e).is_some_and(|i| i <= self.active)
    }

    /// How much the blight rises at the start of the next round (0 or 1), as `start_round` does it.
    fn blight_rise_next_round(&self) -> u32 {
        u32::from(self.round >= MUTATION_PER_ROUND_AFTER && self.blight < TURN_LIMIT)
    }

    /// The warning at the end of a strike preview when the hit kills `target` and the kill makes the
    /// mutation of squad unit `me` dangerous. With 12 to 14 after the kill: `[a kill gives Ada
    /// mutation 12: unstable, Regrowth stops]` (the last part only with Regrowth). When the unit then
    /// turns at its next turn (also because of the blight rise at the next round start): `[a kill gives
    /// Ada mutation 15: Ada turns at the start of its next turn, before it can act]`. Else `None`.
    fn kill_warning(&self, me: Entity, target: Entity, damage: u32) -> Option<String> {
        if damage < self.vitals(target).hp {
            return None;
        }
        self.mutation_warning(me, KILL_MUTATION, "a kill")
    }

    /// The warning when `cause` (`a kill`, `this pod`) gives `gain` mutation to squad unit `me`, the active unit
    /// (see `kill_warning`). `None` when the new mutation is below `MUTATION_LIMIT`.
    fn mutation_warning(&self, me: Entity, gain: u32, cause: &str) -> Option<String> {
        let now = self.mutation(me)?;
        let after = now + gain;
        if after < MUTATION_LIMIT {
            return None;
        }
        let name = &self.unit(me).name;
        let mut parts: Vec<String> = Vec::new();
        if after < TURN_LIMIT {
            parts.push("unstable".to_string());
            if self.has_bonus(me, Bonus::Regrow) {
                let state = if now < MUTATION_LIMIT { "stops" } else { "stays off" };
                parts.push(format!("{} {state}", Bonus::Regrow.name()));
            }
        }
        // The next turn of the active unit is always in the next round.
        let next = after + self.blight_rise_next_round();
        if next >= TURN_LIMIT {
            if after < TURN_LIMIT {
                parts.push(format!("the blight makes it {next} at the start of the next round"));
            }
            parts.push(format!("{name} turns at the start of its next turn, before it can act"));
        }
        Some(format!("[{cause} gives {name} mutation {after}: {}]", parts.join(", ")))
    }

    /// The effect of `bonus` for squad unit `e` in the action list. Regrowth shows the mutation
    /// of the unit now, and says when it has no effect (from `MUTATION_LIMIT` on; the mutation never falls).
    fn bonus_effect_now(&self, e: Entity, bonus: Bonus) -> String {
        let (Bonus::Regrow, Some(now)) = (bonus, self.mutation(e)) else {
            return bonus.effect();
        };
        let name = &self.unit(e).name;
        if now >= MUTATION_LIMIT {
            return format!("no effect: it works only below mutation {MUTATION_LIMIT}, and {name} has mutation {now} now");
        }
        // The next turn of a unit that is still to act comes before the blight rises again.
        let next = if self.has_acted(e) { now + self.blight_rise_next_round() } else { now };
        let soon = if next >= MUTATION_LIMIT {
            format!("; the blight makes it {next} before the next turn of {name}, so it will not heal")
        } else {
            String::new()
        };
        format!("{} ({name} has mutation {now} now{soon})", bonus.effect())
    }

    /// True when `e` is a squad unit or a turned pilot with this bonus.
    fn has_bonus(&self, e: Entity, bonus: Bonus) -> bool {
        self.world.get::<Mutation>(e).is_some_and(|m| m.has(bonus))
    }

    /// True when the mech of `e` (a squad unit or a turned pilot) has this upgrade.
    fn has_upgrade(&self, e: Entity, upgrade: Upgrade) -> bool {
        self.world.get::<Upgrades>(e).is_some_and(|u| u.0.contains(&upgrade))
    }

    /// True when the pilot of `e` (a squad unit or a turned pilot) has this trait.
    fn has_trait(&self, e: Entity, skill: Trait) -> bool {
        self.world.get::<Trait>(e) == Some(&skill)
    }

    /// The open mutation offer of `e`. Empty for enemies and when no choice is open.
    fn offer(&self, e: Entity) -> &[Bonus] {
        self.world.get::<Mutation>(e).map_or(&[], |m| m.offer.as_slice())
    }

    /// `mutation 5/15, turns in 10 rounds, counting only the blight: each kill or pod makes it shorter (level 1, next
    /// at 6)`, for the UNITS line of a squad unit (the rounds: `turns_in`). From `MUTATION_LIMIT` on: `mutation 13, turns
    /// in 2 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3)`; from `TURN_LIMIT` on: `mutation 16, turns in 1 round (unstable,
    /// turns at the start of its next turn, level 3)`. An unstable unit with Regrowth also gets
    /// `; Regrowth is off`. An open offer adds the number of bonuses that the unit can choose now, one
    /// after the other: `, 2 bonuses to choose`. At the top bonus level: `(level 3 of 3)`. `brief` shortens the
    /// clock: `turns in 10 rounds at the latest`. A level that ignores carapace points of the apex adds
    /// `  level ignores 1 apex carapace` at the end. Empty for enemies.
    fn mutation_text(&self, e: Entity, brief: bool) -> String {
        let Some(value) = self.mutation(e) else {
            return String::new();
        };
        let level = mutation::level_for(value);
        // At the limit a kill or a pod makes no difference.
        let clock = match value < TURN_LIMIT {
            true if brief => " at the latest",
            true => ", counting only the blight: each kill or pod makes it shorter",
            false => "",
        };
        let turns = match self.turns_in(e).unwrap_or(0) {
            0 => "turns in this round".to_string(),
            1 => format!("turns in 1 round{clock}"),
            n => format!("turns in {n} rounds{clock}"),
        };
        let choose = match self.world.get::<Mutation>(e).filter(|m| !m.offer.is_empty()) {
            // Each reached level without a bonus is one choice.
            Some(m) => match (m.level as usize).saturating_sub(m.bonuses.len()) {
                0 | 1 => ", 1 bonus to choose".to_string(),
                n => format!(", {n} bonuses to choose"),
            },
            None => String::new(),
        };
        let ignores = match level.min(self.planet.apex().carapace) {
            0 => String::new(),
            points => format!("  level ignores {points} apex carapace"),
        };
        if value < MUTATION_LIMIT {
            let next = mutation::next_level_at(value).map_or_else(
                || format!(" of {}", MUTATION_LEVELS.len()),
                |at| format!(", next at {at}"),
            );
            return format!("mutation {value}/{TURN_LIMIT}, {turns} (level {level}{next}{choose}){ignores}");
        }
        let off = if self.has_bonus(e, Bonus::Regrow) { format!("; {} is off", Bonus::Regrow.name()) } else { String::new() };
        let when = if value < TURN_LIMIT { TURN_LIMIT.to_string() } else { "the start of its next turn".to_string() };
        format!("mutation {value}, {turns} (unstable, turns at {when}, level {level}{choose}{off}){ignores}")
    }

    /// Raises the stored mutation level of squad unit `e` to its mutation, one level at a time. Each
    /// new level is logged with the sources of the mutation (`mutation_sources`); it opens an offer when none is
    /// open (one offer at a time).
    fn update_mutation_level(&mut self, e: Entity) {
        let reached = self.mutation(e).map_or(0, mutation::level_for);
        let carapace = self.planet.apex().carapace;
        let sources = self.mutation_sources(e);
        // With the id, the actions are valid in the turn of each squad unit.
        let id = Some(self.unit(e).id);
        while let Some(mut m) = self.world.get_mut::<Mutation>(e).filter(|m| m.level < reached) {
            m.level += 1;
            let head = format!("reaches mutation level {} {sources}{}", m.level, Self::carapace_level_note(m.level, carapace));
            let text = if m.draw_offer(&mut self.offer_rng) {
                format!("{head}. Choose: {}.", m.offer_actions(id))
            } else {
                let first = m.bonuses.len() + 1;
                format!("{head}. Choose the bonus of level {first} first: {}.", m.offer_actions(id))
            };
            let name = self.unit(e).name.clone();
            self.log(format!("{name} {text} {}", Self::choice_note(&name)));
        }
    }

    /// `(mutation 3 = blight 3 + 0 from kills + 0 from pods)`: where the mutation of squad unit `e` comes from.
    /// Empty for enemies.
    fn mutation_sources(&self, e: Entity) -> String {
        let (Some(value), Some(m)) = (self.mutation(e), self.world.get::<Mutation>(e)) else {
            return String::new();
        };
        format!(
            "(mutation {value} = blight {} + {} from kills + {} from pods)",
            self.blight,
            m.from_kills(),
            m.from_pods()
        )
    }

    /// ` (level effect, not the bonus: its hits now ignore 1 carapace point of the apex)`: what the new mutation
    /// `level` of a unit does against an apex with this `carapace`. Empty when the level ignores no more points:
    /// without a carapace, and at each level above the carapace.
    fn carapace_level_note(level: u32, carapace: u32) -> String {
        // Each level ignores 1 point, so level `carapace` ignored the last one.
        if level > carapace {
            return String::new();
        }
        let s = if level == 1 { "" } else { "s" };
        format!(" (level effect, not the bonus: its hits now ignore {level} carapace point{s} of the apex)")
    }

    /// `Brask can choose in any squad turn (0 AP).`, the end of each event about a mutation offer.
    fn choice_note(name: &str) -> String {
        format!("{name} can choose in any squad turn ({} AP).", Action::MUTATE_AP)
    }

    /// `5/15`, or `15 (limit 15: Ada turns into an enemy at the start of its next turn)`: the mutation of squad
    /// unit `e` in the event of a kill or an absorbed pod.
    fn new_mutation_text(&self, e: Entity) -> String {
        let value = self.mutation(e).unwrap_or(0);
        if value < TURN_LIMIT {
            return format!("{value}/{TURN_LIMIT}");
        }
        let name = &self.unit(e).name;
        format!("{value} (limit {TURN_LIMIT}: {name} turns into an enemy at the start of its next turn)")
    }

    /// A kill of squad unit `e` (the last hit): +`KILL_MUTATION` mutation for this unit only.
    fn count_kill(&mut self, e: Entity) {
        let Some(mut m) = self.world.get_mut::<Mutation>(e) else {
            return;
        };
        m.kills += 1;
        let (name, value) = (self.unit(e).name.clone(), self.new_mutation_text(e));
        self.log(format!("{name} gets {KILL_MUTATION:+} mutation for the kill: mutation {value}."));
        self.update_mutation_level(e);
    }

    /// Squad unit `e`, active or not, takes `bonus` from its offer. Changes its stats, then opens the next offer
    /// when another level is still unused. Returns the result text.
    fn mutate(&mut self, e: Entity, bonus: Bonus) -> String {
        let (id, name) = (self.unit(e).id, self.unit(e).name.clone());
        let mut m = self.world.get_mut::<Mutation>(e).expect("a squad unit");
        m.bonuses.push(bonus);
        m.offer.clear();
        let mut s = self.world.get_mut::<Stats>(e).expect("stats");
        match bonus {
            Bonus::Hide => {
                s.max_hp += mutation::HIDE_HP;
                self.world.get_mut::<Vitals>(e).expect("vitals").hp += mutation::HIDE_HP;
            }
            Bonus::Claw => s.damage += mutation::CLAW_DAMAGE,
            // The AP of a turn that has started and the turn order of this round stay as they are.
            Bonus::Heart => {
                s.max_ap += mutation::HEART_AP;
                s.speed = s.speed.saturating_sub(mutation::HEART_SPEED);
            }
            // Checked where they apply: `hit_chance_from`, `damage_on`, `begin_turn`.
            Bonus::Eye | Bonus::Plates | Bonus::Regrow => {}
        }
        let msg = format!("{name} mutates: {} ({}).", bonus.name(), bonus.effect());
        self.log(msg.clone());
        let mut m = self.world.get_mut::<Mutation>(e).expect("a squad unit");
        if m.draw_offer(&mut self.offer_rng) {
            let level = m.bonuses.len() + 1;
            let text = format!(
                "{name} also has the bonus of mutation level {level}. Choose: {}. {}",
                m.offer_actions(Some(id)),
                Self::choice_note(&name)
            );
            self.log(text);
        }
        msg
    }

    /// The squad units on the map with an open offer: the active unit first, then the others by id. Empty in the turn
    /// of an enemy.
    fn choosers(&self) -> Vec<Entity> {
        let active = self.active_unit();
        if self.unit(active).faction != Faction::Squad {
            return Vec::new();
        }
        let others = self.squad().into_iter().filter(|u| *u != active);
        std::iter::once(active).chain(others).filter(|u| !self.offer(*u).is_empty()).collect()
    }

    /// The unit id in the `mutate` action of `e`: none for the active unit.
    fn mutate_target(&self, e: Entity) -> Option<u32> {
        (e != self.active_unit()).then(|| self.unit(e).id)
    }

    /// `action`, but a `mutate` with the id of the active unit is the same as one without an id.
    fn own_form(&self, action: &Action) -> Action {
        match action {
            Action::Mutate { bonus, target: Some(id) } if *id == self.unit(self.active_unit()).id => {
                Action::Mutate { bonus: *bonus, target: None }
            }
            _ => action.clone(),
        }
    }

    /// `offer_text` for the active unit, for a `mutate` with a wrong or missing key. `None` when the game is over.
    pub fn mutation_offer_text(&self) -> Option<String> {
        if self.outcome.is_some() {
            return None;
        }
        self.offer_text(self.active_unit())
    }

    /// The offer of squad unit `e` for a rejected `mutate`: `Offer of Cog: hide, claw, eye`, or
    /// that the unit has no bonus to choose now. Then each other unit with an open offer: `; Brask [2] has
    /// an open offer: claw, eye, heart (use 'mutate <key> 2' in any squad turn)`. `None` for an enemy.
    fn offer_text(&self, e: Entity) -> Option<String> {
        let name = &self.unit(e).name;
        let offer = self.offer(e);
        let mut text = if offer.is_empty() {
            let value = self.mutation(e)?;
            let next = mutation::next_level_at(value).map_or_else(String::new, |at| format!(", next at {at}"));
            format!("{name} has no bonus to choose now (mutation {value}{next})")
        } else {
            format!("Offer of {name}: {}", bonus_keys(offer))
        };
        for other in self.choosers().into_iter().filter(|u| *u != e) {
            let (id, keys) = (self.unit(other).id, bonus_keys(self.offer(other)));
            text += &format!("; {} has an open offer: {keys} (use 'mutate <key> {id}' in any squad turn)", self.label(other));
        }
        Some(text)
    }

    /// `MUTATION: free bonus to choose now (0 AP): Cog ('mutate <key>'), Brask ('mutate <key> 2').`, the last line of
    /// the LEGAL ACTIONS text: each squad unit with an open offer, the active unit first. `None` when no unit has
    /// an open offer or the game is over.
    pub fn mutation_note(&self) -> Option<String> {
        if self.outcome.is_some() {
            return None;
        }
        let units: Vec<String> = self
            .choosers()
            .into_iter()
            .map(|u| {
                let id = self.mutate_target(u).map(|id| format!(" {id}")).unwrap_or_default();
                format!("{} ('mutate <key>{id}')", self.unit(u).name)
            })
            .collect();
        let ap = Action::MUTATE_AP;
        (!units.is_empty()).then(|| format!("MUTATION: free bonus to choose now ({ap} AP): {}.", units.join(", ")))
    }

    /// The damage of a hit of `amount` by `attacker` on `target`. Scale Plates take `PLATES_BLOCK` off
    /// each enemy hit (on a turned pilot: each squad hit), but it still does at least `MIN_ENEMY_HIT`.
    /// The carapace of the apex takes damage off each squad hit (`apex::hit_damage`): each
    /// mutation level of the attacker and the piercer upgrade ignore a part of it.
    fn damage_on(&self, attacker: Entity, target: Entity, amount: u32) -> u32 {
        if self.is_apex(target) {
            let (level, piercer) = self.carapace_ignored(attacker);
            apex::hit_damage(amount, self.planet.apex().carapace, level + piercer)
        } else if self.has_bonus(target, Bonus::Plates) {
            amount.saturating_sub(mutation::PLATES_BLOCK).max(mutation::MIN_ENEMY_HIT)
        } else {
            amount
        }
    }

    /// `(mutation level, piercer points)` of `attacker`: each one ignores points of the carapace.
    fn carapace_ignored(&self, attacker: Entity) -> (u32, u32) {
        let level = self.mutation(attacker).map_or(0, mutation::level_for);
        (level, if self.has_upgrade(attacker, Upgrade::Piercer) { gear::PIERCER_POINTS } else { 0 })
    }

    /// True for an apex with a carapace.
    fn has_carapace(&self, target: Entity) -> bool {
        self.is_apex(target) && self.planet.apex().carapace > 0
    }

    /// ` (carapace 1: damage -1)` or `, carapace 1 ignored: Ada has mutation level 1`: the damage that the
    /// carapace takes off a hit of `amount` by `attacker` on `target`, and why (`apex::carapace_note`). Empty when `target` has no carapace.
    fn carapace_note(&self, attacker: Entity, target: Entity, amount: u32) -> String {
        if !self.has_carapace(target) {
            return String::new();
        }
        let (level, piercer) = self.carapace_ignored(attacker);
        apex::carapace_note(&self.unit(attacker).name, amount, self.planet.apex().carapace, level, piercer)
    }

    /// The damage of a hit with `blow` by `attacker` on `target`, and the note about the carapace:
    /// `carapace_note`, or ` (ignores the carapace)` for a piercing blow on an apex with a carapace.
    fn blow_damage(&self, attacker: Entity, target: Entity, blow: Blow) -> (u32, String) {
        if blow.pierce && self.is_apex(target) {
            let note = if self.has_carapace(target) { " (ignores the carapace)" } else { "" };
            return (blow.damage, note.to_string());
        }
        (self.damage_on(attacker, target, blow.damage), self.carapace_note(attacker, target, blow.damage))
    }

    /// `BLIGHT 8/15 (rises each round; mutation of a squad unit = blight + 2 per own kill + 3 per absorbed pod; a
    /// unit turns into an enemy at mutation 15)`. Before the first rise: `BLIGHT 0/15 (starts to rise in round 6, then rises each
    /// round; ...)`. Or `BLIGHT 15/15 (limit reached: each squad unit turns into an enemy at the start
    /// of its turn)` at the limit. `brief`: only `BLIGHT 8/15`, or `BLIGHT 0/15 (rises from round 6)` before the
    /// first rise; the warning at the limit stays.
    fn blight_text(&self, brief: bool) -> String {
        if self.blight >= TURN_LIMIT {
            format!(
                "BLIGHT {}/{TURN_LIMIT} (limit reached: each squad unit turns into an enemy at the start of its turn)",
                self.blight
            )
        } else if brief {
            let start = if self.blight == 0 {
                format!(" (rises from round {})", MUTATION_PER_ROUND_AFTER + 1)
            } else {
                String::new()
            };
            format!("BLIGHT {}/{TURN_LIMIT}{start}", self.blight)
        } else {
            let start = if self.blight == 0 {
                format!("starts to rise in round {}, then ", MUTATION_PER_ROUND_AFTER + 1)
            } else {
                String::new()
            };
            format!(
                "BLIGHT {}/{TURN_LIMIT} ({start}rises each round; mutation of a squad unit = blight + {KILL_MUTATION} per own \
                 kill + {POD_MUTATION} per absorbed pod; a unit turns into an enemy at mutation {TURN_LIMIT})",
                self.blight
            )
        }
    }

    /// The walk of squad unit `e` to the nearest landing hex over the `go` search (each step costs
    /// `Action::MOVE_AP`; other units in sight block): `(turns, arrival round)`. The active unit
    /// starts with its AP left, a unit still to act starts this round with full AP, a unit that
    /// already acted starts next round. `(0, this round)` on the landing zone. `None` when no route
    /// is known.
    fn landing_walk(&self, e: Entity, acted: bool) -> Option<(u32, u32)> {
        let reach = self.go_search(e);
        let steps = self.landing.iter().filter_map(|h| reach.get(h).map(|(s, _)| *s)).min()?;
        if steps == 0 {
            return Some((0, self.round));
        }
        let per_turn = self.stats(e).max_ap / Action::MOVE_AP;
        let now = if e == self.active_unit() {
            self.vitals(e).ap / Action::MOVE_AP
        } else if acted {
            0
        } else {
            per_turn
        };
        let later = steps.saturating_sub(now).div_ceil(per_turn);
        Some((later + u32::from(now > 0), self.round + later))
    }

    /// A warning for each squad unit on the map, by id, that turns into an enemy in this round or
    /// the next one, or before the round in which it can reach the landing zone (no known route counts
    /// as never). The unit turns at the start of its turn, so an arrival in the turn round is too
    /// late too. The turn round comes from `turns_in`. Empty when the game is over.
    pub fn blight_warnings(&self) -> Vec<BlightWarning> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        let squad = self.by_id(self.units.iter().copied().filter(|e| self.unit(*e).faction == Faction::Squad).collect());
        squad
            .into_iter()
            .filter_map(|e| {
                // The active unit's turn has started, so an arrival in this round is always in time.
                let acted = self.order.iter().position(|x| *x == e).is_some_and(|i| i <= self.active);
                let turn_round = self.round + self.turns_in(e)?;
                let walk = self.landing_walk(e, acted);
                let too_late = walk.is_none_or(|(_, arrival)| arrival >= turn_round);
                // The next round in which the unit has AP for an escape. In `turn_round` it turns before it can act.
                let can_act = if e == self.active_unit() { self.vitals(e).ap >= Action::ESCAPE_AP } else { !acted };
                let in_time = self.round + u32::from(!can_act) < turn_round;
                (too_late || turn_round <= self.round + 1).then(|| BlightWarning {
                    unit: self.unit(e).id,
                    mutation: self.mutation(e).unwrap_or(0),
                    turn_round,
                    arrival_round: walk.map(|(_, arrival)| arrival),
                    turns: walk.map_or(0, |(turns, _)| turns),
                    escape: self.has_escape(e).then_some(in_time),
                })
            })
            .collect()
    }

    /// `BLIGHT WARNING: Cog [3] (mutation 13) turns into an enemy in round 18, at the start of its
    /// turn, before it can act; needs 3 turns to reach the landing zone (round 19)`, one line (without a
    /// newline) for each of `blight_warnings`. With the escape device the line also names `escape`, or it says
    /// that no turn is left for it.
    pub fn blight_warning_lines(&self) -> Vec<String> {
        self.blight_warnings()
            .into_iter()
            .map(|w| {
                let who = self.entity_by_id(w.unit).map(|u| self.label(u)).unwrap_or_default();
                let walk = match (w.arrival_round, w.turns) {
                    (None, _) => "no known go route to the landing zone".to_string(),
                    (Some(_), 0) => "stands on the landing zone".to_string(),
                    (Some(r), n) => {
                        let s = if n == 1 { "" } else { "s" };
                        format!("needs {n} turn{s} to reach the landing zone (round {r})")
                    }
                };
                let escape = match w.escape {
                    None => String::new(),
                    Some(true) => format!(
                        "; it has the escape device: use 'escape' ({} AP) before round {}",
                        Action::ESCAPE_AP,
                        w.turn_round
                    ),
                    Some(false) => "; it has the escape device, but no turn is left for 'escape'".to_string(),
                };
                format!(
                    "BLIGHT WARNING: {who} (mutation {}) turns into an enemy in round {}, at the start of its \
                     turn, before it can act; {walk}{escape}",
                    w.mutation, w.turn_round
                )
            })
            .collect()
    }

    pub(crate) fn unit(&self, e: Entity) -> &Unit {
        self.world.get::<Unit>(e).expect("unit")
    }
    pub(crate) fn pos(&self, e: Entity) -> Hex {
        self.world.get::<Pos>(e).expect("pos").0
    }
    pub(crate) fn stats(&self, e: Entity) -> Stats {
        *self.world.get::<Stats>(e).expect("stats")
    }
    pub(crate) fn vitals(&self, e: Entity) -> Vitals {
        *self.world.get::<Vitals>(e).expect("vitals")
    }
    pub(crate) fn map(&self) -> &HexMap {
        &self.map
    }
    /// The deck of a squad unit. `None` for enemies.
    pub(crate) fn deck(&self, e: Entity) -> Option<&Deck> {
        self.world.get::<Deck>(e)
    }
    fn deck_mut(&mut self, e: Entity) -> Mut<'_, Deck> {
        self.world.get_mut::<Deck>(e).expect("deck")
    }
    /// All living units, in spawn order.
    pub(crate) fn living(&self) -> &[Entity] {
        &self.units
    }

    fn log(&mut self, text: impl Into<String>) {
        self.events.push(Event { round: self.round, text: text.into(), ship: false });
    }

    /// The unit whose turn it is. While the game is over, this is the unit that acted last.
    pub fn active_unit(&self) -> Entity {
        self.order[self.active]
    }

    /// `Name [id]` of the active unit. `None` when the game is over.
    pub fn active_label(&self) -> Option<String> {
        self.outcome.is_none().then(|| self.label(self.active_unit()))
    }

    /// The name of the active unit (`Ada`). `None` when the game is over.
    pub fn active_name(&self) -> Option<String> {
        self.outcome.is_none().then(|| self.unit(self.active_unit()).name.clone())
    }

    /// The number of the current turn. It increases each time a unit starts a turn, also when the same
    /// unit gets the next turn.
    pub fn turn_number(&self) -> u64 {
        self.turn
    }

    /// `(ap, max_ap)` of the active unit. `None` when the game is over.
    pub fn active_ap(&self) -> Option<(u32, u32)> {
        if self.outcome.is_some() {
            return None;
        }
        let e = self.active_unit();
        Some((self.vitals(e).ap, self.stats(e).max_ap))
    }

    fn entity_by_id(&self, id: u32) -> Option<Entity> {
        self.units.iter().copied().find(|e| self.unit(*e).id == id)
    }

    fn start_round(&mut self) {
        self.round += 1;
        // The blight clock: +1 at the start of each round after MUTATION_PER_ROUND_AFTER, up to
        // TURN_LIMIT (so `blight_for_round(round)`). No randomness.
        if self.round > MUTATION_PER_ROUND_AFTER && self.blight < TURN_LIMIT {
            self.blight += 1;
            self.log(format!("The blight grows: {}.", self.blight_text(false)));
            // The blight is part of the mutation of each squad unit.
            for e in self.units.clone() {
                self.update_mutation_level(e);
            }
        }
        let mut order: Vec<(usize, Entity)> = self.units.iter().copied().enumerate().collect();
        // Higher speed acts first. Ties: lower unit index first (so squad before enemies).
        order.sort_by_key(|(i, e)| (Reverse(self.stats(*e).speed), *i));
        self.order = order.into_iter().map(|(_, e)| e).collect();
        self.active = 0;
        self.begin_turn();
    }

    /// Starts the active unit's turn. A squad unit whose mutation is `TURN_LIMIT` or more first turns
    /// into an enemy (`turn_pilot`), and the turn goes on as an enemy turn (unless the game is over).
    /// Then: full AP, a log line, the healing of Regrowth (not from `MUTATION_LIMIT` on) and the card
    /// draw. A dormant or roaming enemy gets nothing (no AP, no log): it does no action on its turn. A
    /// hunting enemy out of sight gets its AP, but no log line. Remembers whether the unit starts
    /// outside the landing zone (`turn_started_off_landing`) and whether an awake enemy in sight is near
    /// it now (`awake_enemy_at_turn_start`).
    fn begin_turn(&mut self) {
        self.turn += 1;
        let e = self.active_unit();
        if self.mutation(e).is_some_and(|m| m >= TURN_LIMIT) {
            self.turn_pilot(e);
            if self.outcome.is_some() {
                return;
            }
        }
        self.awake_enemy_at_turn_start = self.awake_enemy_near(e);
        self.turn_started_off_landing = !self.is_landing(self.pos(e));
        if self.is_unaware(e) {
            return;
        }
        let max_ap = self.stats(e).max_ap;
        self.world.get_mut::<Vitals>(e).expect("vitals").ap = max_ap;
        let name = self.unit(e).name.clone();
        if self.in_sight(e) {
            let round = self.round;
            self.log(format!("Round {round}: {name}'s turn ({max_ap} AP)."));
        }
        // Enemies (turned pilots too) have no mutation value, so they never regrow.
        if self.has_bonus(e, Bonus::Regrow) && self.mutation(e).is_some_and(|m| m < MUTATION_LIMIT) {
            let (hp, max_hp) = (self.vitals(e).hp, self.stats(e).max_hp);
            let healed = (hp + mutation::REGROW_HP).min(max_hp);
            if healed > hp {
                self.world.get_mut::<Vitals>(e).expect("vitals").hp = healed;
                self.log(format!("{name} regrows: {:+} HP. {name} HP {healed}/{max_hp}.", healed - hp));
            }
        }
        self.start_turn_cards(e);
    }

    /// The complete mutation of squad unit `e`: it becomes an awake enemy on its hex. It keeps its id,
    /// HP, stats and bonuses, and loses its cards and an open offer. Always logged with the hex. The
    /// squad loses its sight and the unit itself (fog update and outcome check). No randomness.
    fn turn_pilot(&mut self, e: Entity) {
        let (old, at) = (self.unit(e).name.clone(), self.pos(e));
        self.record_fate(e, Fate::Turned);
        let mut unit = self.world.get_mut::<Unit>(e).expect("unit");
        unit.faction = Faction::Enemy;
        unit.name = format!("Turned {old}");
        self.world.get_mut::<Mutation>(e).expect("a squad unit").offer.clear();
        self.world.entity_mut(e).remove::<Deck>().insert(Turned);
        self.log(format!("{old} mutates completely at {at} and turns into an enemy: {}.", self.label(e)));
        self.cue(Cue::Turn { unit: self.cue_unit(e), at });
        self.refresh();
        self.check_outcome();
    }

    /// The next unit in the order becomes active (a new round after the last one).
    fn advance(&mut self) {
        self.active += 1;
        self.continue_turns();
    }

    /// Starts the turn of the unit at `active`, or a new round when `active` is past the end.
    fn continue_turns(&mut self) {
        if self.active >= self.order.len() {
            self.start_round();
        } else {
            self.begin_turn();
        }
    }

    /// Start of a squad unit's turn: Brace ends, then the unit draws until its hand holds
    /// `HAND_SIZE` cards (reshuffling the discard pile when the draw pile is empty). A hand kept
    /// from the last turn (no enemy was in sight) is only topped up; a hand above `HAND_SIZE`
    /// first loses its last cards to the discard pile, so the hand never holds more than
    /// `HAND_SIZE` cards. Enemies have no deck, so nothing happens for them.
    fn start_turn_cards(&mut self, e: Entity) {
        let name = self.unit(e).name.clone();
        let (extra, refill, hand) = {
            let Some(mut deck) = self.world.get_mut::<Deck>(e) else {
                return;
            };
            deck.braced = false;
            let extra = deck.discard_over_limit();
            // Reshuffles use the seeded rng directly, never the test-forced rolls.
            let refill = deck.refill(&mut self.rng);
            (extra, refill, card_keys(&deck.hand))
        };
        if !extra.is_empty() {
            self.log(format!("{name} discards {} (hand limit {HAND_SIZE}).", card_keys(&extra)));
        }
        for n in refill.reshuffled {
            self.log(format!("{name} shuffles {n} discarded cards into a new draw pile."));
        }
        if !refill.drawn.is_empty() {
            self.log(format!("{name} draws {}. Hand: {hand}.", card_keys(&refill.drawn)));
        }
    }

    /// What happens to the active unit's unplayed hand if its turn ends with `ap_left` AP (see
    /// `HandFate`).
    fn hand_fate(&self, ap_left: u32) -> HandFate {
        if !self.awake_enemy_near(self.active_unit()) {
            HandFate::KeepNoEnemy
        } else if !self.awake_enemy_at_turn_start && ap_left < Action::ATTACK_AP {
            HandFate::KeepNewSight
        } else {
            HandFate::Discard
        }
    }

    /// Ends the active unit's turn: its unused AP is lost, an unused Aim ends, a squad unit
    /// discards all unplayed cards when an awake enemy in sight is within `DISCARD_RANGE` of it (logged
    /// as its own event after the end-turn event), and the next unit's turn begins. It keeps them
    /// instead when there is no such enemy (dormant enemies do not count), or when there was none at
    /// the start of its turn and it has fewer than `Action::ATTACK_AP` AP left. Brace stays until
    /// the unit's next turn starts. Returns the end-turn text; the discard is only an event.
    fn end_turn(&mut self) -> String {
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        let fate = self.hand_fate(self.vitals(e).ap);
        let threat = self.discard_reason(e);
        let unused = {
            let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
            let unused = v.ap;
            v.ap = 0;
            unused
        };
        if let Some(mut deck) = self.world.get_mut::<Deck>(e) {
            deck.aimed = false;
        }
        let msg = if unused > 0 {
            format!("{name} ends the turn ({unused} AP unused, lost).")
        } else {
            format!("{name} ends the turn (all AP used).")
        };
        // An enemy out of sight ends its turn without a log line.
        if self.in_sight(e) {
            self.log(msg.clone());
        }
        // With an awake enemy near, unplayed cards go to the discard pile, so the next turn starts
        // with a fresh hand. With none near (walking), or when an enemy only came near during the
        // turn and too few AP are left for an attack, the hand is kept.
        let discarded = match self.world.get_mut::<Deck>(e) {
            Some(mut deck) if fate == HandFate::Discard && !deck.hand.is_empty() => deck.discard_hand(),
            _ => Vec::new(),
        };
        if !discarded.is_empty() {
            self.log(format!("{name} discards the unplayed hand{threat}: {}.", card_keys(&discarded)));
        } else if let Some(kept) = self.deck(e).filter(|_| fate != HandFate::Discard).map(|d| d.hand.clone())
            && !kept.is_empty()
        {
            self.log(format!("{name} keeps the unplayed hand ({}): {}.", fate.reason(), card_keys(&kept)));
        }
        self.advance();
        msg
    }

    /// True when at least one living enemy (dormant or awake) stands on a visible hex.
    fn enemy_in_sight(&self) -> bool {
        self.units.iter().any(|e| self.unit(*e).faction == Faction::Enemy && self.in_sight(*e))
    }

    /// The living enemies that hunt and stand on a visible hex.
    fn awake_enemies_in_sight(&self) -> impl Iterator<Item = Entity> + '_ {
        self.units
            .iter()
            .copied()
            .filter(|e| self.unit(*e).faction == Faction::Enemy && self.in_sight(*e) && !self.is_unaware(*e))
    }

    fn awake_enemy_in_sight(&self) -> bool {
        self.awake_enemies_in_sight().next().is_some()
    }

    /// True when an awake enemy in sight of the squad is within `DISCARD_RANGE` of unit `e`. Only these
    /// enemies make a squad unit discard its unplayed hand: a dormant or roaming enemy does not attack.
    fn awake_enemy_near(&self, e: Entity) -> bool {
        self.nearest_awake_enemy(e).is_some_and(|(d, _)| d <= DISCARD_RANGE)
    }

    /// The awake enemy in sight of the squad that is nearest to unit `e` (tie: lowest id), with its distance.
    fn nearest_awake_enemy(&self, e: Entity) -> Option<(i32, Entity)> {
        let here = self.pos(e);
        self.awake_enemies_in_sight()
            .map(|x| (self.pos(x).distance(here), x))
            .min_by_key(|(d, x)| (*d, self.unit(*x).id))
    }

    /// ` (Blightling c [6] is awake, 4 hexes away)`: why unit `e` discards its hand (`HandFate::Discard`), with a space
    /// at the start. Empty without an awake enemy in sight.
    fn discard_reason(&self, e: Entity) -> String {
        self.nearest_awake_enemy(e).map_or(String::new(), |(d, x)| format!(" ({})", self.awake_text(d, x)))
    }

    /// `Blightling c [6] is awake, 4 hexes away`: the awake enemy `x` at distance `d`.
    fn awake_text(&self, d: i32, x: Entity) -> String {
        format!("{} is awake, {d} hex{} away", self.label(x), if d == 1 { "" } else { "es" })
    }

    /// Lowers AP of `e` by `cost`. Returns the AP left.
    fn spend_ap(&mut self, e: Entity, cost: u32) -> u32 {
        let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
        v.ap -= cost;
        v.ap
    }

    /// Lowers HP of `e` by `amount` (not below 0). Counts the lost HP of a squad unit (`damage_taken`). Returns
    /// the HP left.
    fn damage(&mut self, e: Entity, amount: u32) -> u32 {
        let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
        let lost = v.hp.min(amount);
        v.hp -= lost;
        let left = v.hp;
        let Unit { id, faction, .. } = *self.unit(e);
        if faction == Faction::Squad {
            self.damage_taken[id as usize - 1] += lost;
        }
        left
    }

    /// Adds the result of squad unit `e`, which leaves the game now. The unit must still be a squad unit.
    fn record_fate(&mut self, e: Entity, fate: Fate) {
        let Unit { id, name, .. } = self.unit(e).clone();
        let mutation = self.mutation(e).unwrap_or(0);
        self.unit_reports.push(UnitReport {
            id,
            name,
            fate,
            round: self.round,
            damage_taken: self.damage_taken[id as usize - 1],
            mutation,
            mutation_level: mutation::level_for(mutation),
            kills: self.world.get::<Mutation>(e).map_or(0, |m| m.kills),
            pods: self.world.get::<Mutation>(e).map_or(0, |m| m.pods),
        });
    }

    /// The cue of unit `e`, which leaves the map now.
    fn cue_leave(&mut self, e: Entity, fate: Fate) {
        if let Some(at) = self.seen_pos(e) {
            self.cue(Cue::Leave { unit: self.unit(e).id, at, fate });
        }
    }

    /// Removes a dead unit from `units`, `order` and the map, counts an enemy as a kill (for the
    /// squad, and for the mutation of the squad unit `killer` that did the last hit), collects its
    /// material (a Blightling or a Spitter: bio material, the apex: apex parts, a turned pilot: nothing), updates the
    /// fog (a dead squad unit sees nothing) and checks the outcome. A dead unit that has not
    /// acted yet this round loses its turn. An enemy can die in its own turn (`snap_trap`): then `active`
    /// points to the unit after it, and the caller must start the next turn (`continue_turns`). A squad unit
    /// never dies in its own turn.
    fn destroy(&mut self, e: Entity, killer: Option<Entity>) {
        let name = self.unit(e).name.clone();
        let enemy = self.unit(e).faction == Faction::Enemy;
        let apex = self.is_apex(e);
        if !enemy {
            self.record_fate(e, Fate::Dead);
        }
        self.cue_leave(e, Fate::Dead);
        // A turned pilot gives no material.
        let haul = match (enemy, apex) {
            (true, true) => Materials::new(0, 0, self.planet.apex().parts),
            (true, false) if !self.is_turned(e) => Materials::new(0, gear::BLIGHTLING_BIO, 0),
            _ => Materials::default(),
        };
        if let Some(i) = self.order.iter().position(|x| *x == e) {
            self.order.remove(i);
            if i < self.active {
                self.active -= 1;
            }
        }
        self.units.retain(|x| *x != e);
        self.world.despawn(e);
        if enemy {
            self.kills += 1;
        }
        if apex {
            self.apex_alive = false;
            self.log(format!("The {name} is destroyed. Return to the landing zone."));
        } else {
            self.log(format!("{name} is destroyed."));
        }
        if haul != Materials::default() {
            self.materials.add(haul);
            self.log(format!("The squad collects {}. Squad materials: {}.", haul.cost_text(), self.materials));
        }
        if let Some(killer) = killer.filter(|_| enemy) {
            self.count_kill(killer);
        }
        self.refresh();
        self.check_outcome();
    }

    /// The active squad unit leaves the map at the landing zone. The next unit's turn starts
    /// (unless the game is over). Returns the result text.
    fn extract(&mut self) -> String {
        let here = self.pos(self.active_unit());
        let (id, name) = self.take_off_map(Fate::Extracted);
        self.extracted.push((id, name.clone()));
        let names: Vec<&str> = self.extracted.iter().map(|(_, n)| n.as_str()).collect();
        let apex_name = self.apex_name();
        let msg = format!(
            "{name} extracts at {here} and leaves the planet. Extracted: {}. The {apex_name} is {}.",
            names.join(", "),
            if self.apex_alive { "alive" } else { "dead" }
        );
        self.after_leaving(&msg);
        msg
    }

    /// The active squad unit uses its escape device: it leaves the map from any hex. The turn order goes on as
    /// after `extract`. The campaign takes the device off the mech. Returns the result text.
    fn escape(&mut self) -> String {
        let here = self.pos(self.active_unit());
        let (id, name) = self.take_off_map(Fate::Escaped);
        self.escaped.push((id, name.clone()));
        let msg = format!(
            "{name} escapes from {here} and leaves the planet. The escape device of {name} is used. An escape carries \
             no materials and does not count for VICTORY."
        );
        self.after_leaving(&msg);
        msg
    }

    /// Removes the active squad unit from the game and adds its result. Returns its id and its name. `active`
    /// then points at the unit after it.
    fn take_off_map(&mut self, fate: Fate) -> (u32, String) {
        let e = self.active_unit();
        let (id, name) = (self.unit(e).id, self.unit(e).name.clone());
        self.record_fate(e, fate);
        self.cue_leave(e, fate);
        self.order.remove(self.active);
        self.units.retain(|x| *x != e);
        self.world.despawn(e);
        (id, name)
    }

    /// The end of `extract` and `escape`: logs `msg`, then the next unit's turn starts (unless the game is
    /// over).
    fn after_leaving(&mut self, msg: &str) {
        self.log(msg);
        self.refresh();
        self.check_outcome();
        if self.outcome.is_none() {
            self.continue_turns();
        }
    }

    /// True for a squad unit with the escape device. A turned pilot keeps the upgrade, but it cannot use it.
    fn has_escape(&self, e: Entity) -> bool {
        self.unit(e).faction == Faction::Squad && self.has_upgrade(e, Upgrade::Escape)
    }

    /// The game ends when no squad unit is left on the map: DEFEAT when none was extracted or escaped,
    /// VICTORY when at least one was extracted and the apex is dead, RETREAT otherwise.
    fn check_outcome(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        if self.units.iter().any(|e| self.unit(*e).faction == Faction::Squad) {
            return;
        }
        let outcome = if self.extracted.is_empty() && self.escaped.is_empty() {
            Outcome::Defeat
        } else if self.apex_alive || self.extracted.is_empty() {
            Outcome::Retreat
        } else {
            Outcome::Victory
        };
        self.outcome = Some(outcome);
        let text = format!("{}: {}", outcome.to_string().to_uppercase(), self.outcome_reason());
        self.log(text);
    }

    /// Why the game ended, for the log and the text view. Empty while play continues.
    pub(crate) fn outcome_reason(&self) -> String {
        let apex_name = self.apex_name();
        let units = |n: usize| format!("{n} squad unit{}", if n == 1 { "" } else { "s" });
        let extracted = units(self.extracted.len());
        // Only after an escape.
        let escaped = match self.escaped.len() {
            0 => String::new(),
            n => format!(" {} escaped (an escape does not count for VICTORY).", units(n)),
        };
        match self.outcome {
            Some(Outcome::Victory) => format!(
                "the {apex_name} is destroyed and {extracted} extracted.{escaped} Materials carried home: {}.",
                self.materials
            ),
            Some(Outcome::Retreat) if self.extracted.is_empty() => format!(
                "{} escaped, no unit extracted, and the {apex_name} is {}. An escape does not count for VICTORY. A \
                 retreat is not a win. An escape carries no materials. Materials lost: {}.",
                units(self.escaped.len()),
                if self.apex_alive { "alive" } else { "destroyed" },
                self.materials
            ),
            Some(Outcome::Retreat) => format!(
                "{extracted} extracted, but the {apex_name} is alive.{escaped} A retreat is not a win. Materials \
                 carried home: {}.",
                self.materials
            ),
            Some(Outcome::Defeat) => {
                format!("all squad units are destroyed or turned. Materials lost: {}.", self.materials)
            }
            None => String::new(),
        }
    }

    pub(crate) fn unit_at(&self, h: Hex) -> Option<Entity> {
        self.units.iter().copied().find(|e| self.pos(*e) == h)
    }

    /// Hit chance of an attack or jab by `attacker` on `target`, for squad and enemies alike.
    /// Cover: the target stands on scrub (a mined rock is scrub too). Flank: at least one other living unit of the
    /// attacker's faction is adjacent to the target. Height: `+HEIGHT_BONUS` when only the
    /// attacker stands on a ridge, `-HEIGHT_BONUS` when only the target does. Distance:
    /// `DISTANCE_PENALTY` for each hex beyond the first between attacker and target (0 when
    /// adjacent). Aim: the attacker played Aim this turn. Brace: the target played Brace and its
    /// next turn has not started yet. Mutation: the attacker has Lens Eye. Lens: the mech of the
    /// attacker has the lens upgrade. Gunner: the pilot of the attacker has this trait. All modifiers apply at any distance.
    pub fn hit_chance(&self, attacker: Entity, target: Entity) -> HitChance {
        self.hit_chance_from(attacker, self.pos(attacker), target)
    }

    /// Like `hit_chance`, but with `attacker` standing at `from`: `from` sets the distance and the
    /// attacker's height. Flank still counts only units other than the attacker and the target, so
    /// the attacker's real position never flanks. The enemy AI uses this to plan a step, then an
    /// attack.
    pub(crate) fn hit_chance_from(&self, attacker: Entity, from: Hex, target: Entity) -> HitChance {
        let side = self.unit(attacker).faction;
        let at = self.pos(target);
        let distance = distance_modifier(from.distance(at));
        let cover = if self.map.get(at) == Some(Terrain::Scrub) { COVER_SCRUB } else { 0 };
        let flanked = self
            .units
            .iter()
            .any(|e| *e != attacker && *e != target && self.unit(*e).faction == side && self.pos(*e).distance(at) == 1);
        let flank = if flanked { FLANK_BONUS } else { 0 };
        let height = match (self.map.is_high(from), self.map.is_high(at)) {
            (true, false) => HEIGHT_BONUS,
            (false, true) => -HEIGHT_BONUS,
            _ => 0,
        };
        let aim = if self.deck(attacker).is_some_and(|d| d.aimed) { AIM_BONUS } else { 0 };
        let brace = if self.deck(target).is_some_and(|d| d.braced) { BRACE_MODIFIER } else { 0 };
        let mutation = if self.has_bonus(attacker, Bonus::Eye) { mutation::EYE_HIT } else { 0 };
        let lens = if self.has_upgrade(attacker, Upgrade::Lens) { LENS_HIT } else { 0 };
        let gunner = if self.has_trait(attacker, Trait::Gunner) { GUNNER_HIT } else { 0 };
        HitChance::new(BASE_HIT, cover, flank, height, distance, aim, brace)
            .with_mutation(mutation)
            .with_lens(lens)
            .with_gunner(gunner)
    }

    /// One roll in 0..=99 from the seeded `rng`. In tests, forced rolls come first.
    fn roll_percent(&mut self) -> u32 {
        #[cfg(test)]
        if let Some(roll) = self.forced_rolls.pop_front() {
            return roll;
        }
        self.rng.percent()
    }

    /// `Name [id]` of a unit.
    fn label(&self, e: Entity) -> String {
        let u = self.unit(e);
        format!("{} [{}]", u.name, u.id)
    }

    /// Why unit `name` with `deck` and `ap` AP cannot play `card`: it does not have it, or not the AP for it.
    fn play_problems(name: &str, deck: &Deck, ap: u32, card: Card) -> Vec<String> {
        let mut problems = Vec::new();
        if !deck.holds(card) {
            problems.push(if card.is_item() {
                format!("{name} has no one-use item '{card}' (items: {})", item_text(&deck.item_uses()))
            } else {
                format!("{name} has no '{card}' card in hand (hand: {})", card_keys(&deck.hand))
            });
        }
        if ap < card.ap_cost() {
            let kind = if card.is_item() { "one-use item" } else { "card" };
            problems.push(format!("{name} has {ap} AP, a {kind} needs {}", card.ap_cost()));
        }
        problems
    }

    /// Why `action` is not legal for the active unit now. All failed checks, joined with `; `.
    /// Checks that make the other checks meaningless return alone: an unknown unit id, a hex off
    /// the map, a target on the acting unit's side, and an enemy that tries to mine or flank.
    fn illegal_reason(&self, action: &Action) -> String {
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        let ap = self.vitals(e).ap;
        let here = self.pos(e);
        let mut reasons: Vec<String> = Vec::new();
        match *action {
            Action::Move { to } => {
                let Some(terrain) = self.map.get(to) else {
                    return format!("{to} is off the map");
                };
                if ap < Action::MOVE_AP {
                    reasons.push(format!("{name} has {ap} AP, a move needs {}", Action::MOVE_AP));
                }
                let d = here.distance(to);
                if d != 1 {
                    reasons.push(format!("{to} is not adjacent to {name} at {here} (distance {d})"));
                }
                if let Some(hidden) = self.hidden_hex_reason(to) {
                    // Nothing about the terrain of a hex out of sight or a unit on it.
                    reasons.push(hidden);
                } else {
                    if !terrain.passable() {
                        reasons.push(format!("{to} is rock"));
                    }
                    if terrain.is_high() && !self.map.is_high(here) {
                        reasons.push(format!(
                            "{to} is a ridge: climb onto it with 'climb {} {}' ({} AP)",
                            to.q,
                            to.r,
                            Action::CLIMB_AP
                        ));
                    }
                    if let Some(other) = self.unit_at(to).filter(|o| *o != e) {
                        reasons.push(format!("{to} is occupied by {}", self.unit(other).name));
                    }
                }
            }
            Action::Climb { to } => {
                let Some(terrain) = self.map.get(to) else {
                    return format!("{to} is off the map");
                };
                if ap < Action::CLIMB_AP {
                    reasons.push(format!("{name} has {ap} AP, a climb needs {}", Action::CLIMB_AP));
                }
                let d = here.distance(to);
                if d != 1 {
                    reasons.push(format!("{to} is not adjacent to {name} at {here} (distance {d})"));
                }
                if let Some(hidden) = self.hidden_hex_reason(to) {
                    reasons.push(hidden);
                } else {
                    if !terrain.passable() {
                        reasons.push(format!("{to} is rock"));
                    } else if !terrain.is_high() {
                        reasons.push(format!("{to} is not a ridge ({}): use 'move {} {}'", terrain.name(), to.q, to.r));
                    }
                    if let Some(other) = self.unit_at(to).filter(|o| *o != e) {
                        reasons.push(format!("{to} is occupied by {}", self.unit(other).name));
                    }
                }
                if self.map.is_high(here) {
                    reasons.push(format!("{name} already stands on a ridge: use 'move {} {}'", to.q, to.r));
                }
            }
            Action::Mine { at } => {
                let Some(terrain) = self.map.get(at) else {
                    return format!("{at} is off the map");
                };
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot mine");
                }
                if ap < Action::MINE_AP {
                    reasons.push(format!("{name} has {ap} AP, mining needs {}", Action::MINE_AP));
                }
                let d = here.distance(at);
                if d != 1 {
                    reasons.push(format!("{at} is not adjacent to {name} at {here} (distance {d})"));
                }
                if let Some(hidden) = self.hidden_hex_reason(at) {
                    reasons.push(hidden);
                } else if terrain != Terrain::Rock {
                    reasons.push(format!("{at} is not rock ({})", terrain.name()));
                }
            }
            Action::Flank { to } => {
                let Some(terrain) = self.map.get(to) else {
                    return format!("{to} is off the map");
                };
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot flank");
                }
                if ap < Action::FLANK_AP {
                    reasons.push(format!("{name} has {ap} AP, a flank needs {}", Action::FLANK_AP));
                }
                let d = here.distance(to);
                if d != FLANK_DISTANCE {
                    reasons.push(format!("{to} is not {FLANK_DISTANCE} hexes from {name} at {here} (distance {d})"));
                }
                if let Some(hidden) = self.hidden_hex_reason(to) {
                    // A flank needs an enemy in sight next to the target hex, so a hex out of
                    // sight gets this reason alone (besides AP and distance).
                    reasons.push(hidden);
                } else {
                    if !terrain.passable() {
                        reasons.push(format!("{to} is rock"));
                    }
                    if terrain.is_high() {
                        reasons.push(format!("{to} is a ridge: a flank cannot end on a ridge"));
                    }
                    if let Some(other) = self.unit_at(to).filter(|o| *o != e) {
                        reasons.push(format!("{to} is occupied by {}", self.unit(other).name));
                    }
                    if self.flanked_targets(e, to).is_empty() {
                        reasons.push(format!("no enemy next to {to} has another squad unit next to it"));
                    }
                    if d == FLANK_DISTANCE && self.flank_via(e, to).is_none() {
                        reasons.push(format!("no free hex without rock or ridge between {here} and {to}"));
                    }
                }
            }
            Action::Attack { target } => {
                if ap < Action::ATTACK_AP {
                    reasons.push(format!("{name} has {ap} AP, an attack needs {}", Action::ATTACK_AP));
                }
                match self.target_problem(target, self.stats(e).range) {
                    Err(alone) => return alone,
                    Ok(Some(problem)) => reasons.push(problem),
                    Ok(None) => {}
                }
            }
            Action::Play { card, target } => {
                let Some(deck) = self.deck(e) else {
                    return format!("{name} has no cards");
                };
                reasons.extend(Self::play_problems(&name, deck, ap, card));
                match (card, target) {
                    (Card::Jab | Card::Harpoon | Card::Patch, None) => {
                        reasons.push(format!("{card} needs a target: 'play {card} <unit id>'"));
                    }
                    (Card::Harpoon, Some(t)) => match self.target_problem(t, HARPOON_RANGE) {
                        Err(alone) => return alone,
                        Ok(Some(_)) => {
                            let t = self.entity_by_id(t).expect("a unit in sight");
                            let d = here.distance(self.pos(t));
                            reasons.push(format!(
                                "{} is out of range of the harpoon (distance {d}, harpoon range {HARPOON_RANGE})",
                                self.label(t)
                            ));
                        }
                        Ok(None) => {}
                    },
                    (Card::Patch, Some(t)) => match self.patch_problems(e, t) {
                        Err(alone) => return alone,
                        Ok(problems) => reasons.extend(problems),
                    },
                    (Card::Jab, Some(t)) => match self.target_problem(t, Self::JAB_RANGE) {
                        Err(alone) => return alone,
                        Ok(Some(problem)) => reasons.push(problem),
                        Ok(None) => {}
                    },
                    (_, Some(_)) => reasons.push(format!("{card} takes no target: use 'play {card}'")),
                    (Card::Aim, None) => {
                        if deck.aimed {
                            reasons.push(format!("{name} is already aimed"));
                        }
                        match self.aim_problem(e, ap) {
                            Some(AimProblem::FewAp { hit, needs }) if ap >= card.ap_cost() => {
                                reasons.push(match hit {
                                    Some(hit) => format!("{name} has {ap} AP: aim and a {hit} need {needs}"),
                                    None if deck.aim_card().is_some() => format!(
                                        "{name} has {ap} AP: aim and an attack need {needs}, and no enemy is in range of the \
                                         jab or harpoon in the hand"
                                    ),
                                    None => format!(
                                        "{name} has {ap} AP: aim and an attack need {needs}, and {name} holds no jab or harpoon"
                                    ),
                                });
                            }
                            Some(AimProblem::NoTarget) => reasons.push(
                                "aim needs a target now: move into range first, then play aim (it costs the same AP)".to_string(),
                            ),
                            _ => {}
                        }
                        if !self.enemy_in_sight() {
                            reasons.push("aim needs an enemy in sight".to_string());
                        }
                    }
                    (Card::Brace, None) if deck.braced => reasons.push(format!("{name} is already braced")),
                    (Card::Trap | Card::Leap, None) => reasons.push(format!("{card} needs a target hex: 'play {card} <q> <r>'")),
                    (Card::Brace | Card::Surge, None) => {}
                }
            }
            Action::PlaceTrap { at } => {
                let Some(deck) = self.deck(e) else {
                    return format!("{name} has no cards");
                };
                let Some(terrain) = self.map.get(at) else {
                    return format!("{at} is off the map");
                };
                reasons.extend(Self::play_problems(&name, deck, ap, Card::Trap));
                let d = here.distance(at);
                if d != 1 {
                    reasons.push(format!("{at} is not adjacent to {name} at {here} (distance {d})"));
                }
                if let Some(hidden) = self.hidden_hex_reason(at) {
                    reasons.push(hidden);
                } else {
                    if !terrain.passable() {
                        reasons.push(format!("{at} is rock"));
                    }
                    if let Some(other) = self.unit_at(at) {
                        reasons.push(format!("{at} is occupied by {}", self.unit(other).name));
                    }
                }
                if self.trap_at(at).is_some() {
                    reasons.push(format!("a trap is already at {at}"));
                }
            }
            Action::Leap { to } => {
                let Some(deck) = self.deck(e) else {
                    return format!("{name} has no cards");
                };
                let Some(terrain) = self.map.get(to) else {
                    return format!("{to} is off the map");
                };
                reasons.extend(Self::play_problems(&name, deck, ap, Card::Leap));
                let d = here.distance(to);
                if d != LEAP_DISTANCE {
                    reasons.push(format!("{to} is not exactly {LEAP_DISTANCE} hexes from {name} at {here} (distance {d})"));
                }
                if self.fog.sight(to) == Sight::Unseen {
                    // Nothing about the terrain of an unseen hex or a unit on it.
                    reasons.extend(self.hidden_hex_reason(to));
                } else {
                    // The squad knows the terrain of a remembered hex.
                    if !terrain.passable() {
                        reasons.push(format!("{to} is rock"));
                    }
                    if terrain.is_high() {
                        reasons.push(format!("{to} is a ridge: a leap cannot end on a ridge"));
                    }
                    match self.unit_at(to) {
                        Some(other) if self.in_sight(other) => {
                            reasons.push(format!("{to} is occupied by {}", self.unit(other).name));
                        }
                        // The text does not name a unit out of sight, and only a possible leap finds it.
                        Some(_) if reasons.is_empty() => reasons.push(format!("{to} is not in sight now, and it is not free")),
                        _ => {}
                    }
                }
            }
            Action::Salvage => {
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot salvage");
                }
                if ap < Action::SALVAGE_AP {
                    reasons.push(format!("{name} has {ap} AP, a salvage needs {}", Action::SALVAGE_AP));
                }
                match self.wreck_at(here) {
                    Some(w) if w.salvaged => reasons.push(format!("the wreck at {here} is already salvaged")),
                    Some(_) => {}
                    None => reasons.push(format!("{name} at {here} is not on a wreck (see the WRECKS line)")),
                }
            }
            Action::Search => {
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot search");
                }
                if ap < Action::SEARCH_AP {
                    reasons.push(format!("{name} has {ap} AP, a search needs {}", Action::SEARCH_AP));
                }
                match self.cache_at(here) {
                    Some(c) if c.searched => reasons.push(format!("the supply cache at {here} is already searched")),
                    Some(_) => {}
                    None => reasons.push(format!("{name} at {here} is not on a supply cache (see the CACHES line)")),
                }
            }
            Action::Absorb => {
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot absorb");
                }
                if ap < Action::ABSORB_AP {
                    reasons.push(format!("{name} has {ap} AP, an absorb needs {}", Action::ABSORB_AP));
                }
                match self.pod_at(here) {
                    Some(p) if p.absorbed => reasons.push(format!("the blight pod at {here} is already empty")),
                    Some(_) => {}
                    None => reasons.push(format!("{name} at {here} is not on a blight pod (see the PODS line)")),
                }
            }
            Action::Repair => reasons = self.repair_problems(e),
            Action::Mutate { bonus, target } => {
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot mutate");
                }
                // An enemy gets the same text as an unknown id, so the text never tells about a hidden enemy.
                let chooser = match target {
                    None => Some(e),
                    Some(id) => self.squad().into_iter().find(|u| self.unit(*u).id == id),
                };
                if let Some(u) = chooser {
                    if self.has_bonus(u, bonus) {
                        reasons.push(format!("{} already has '{bonus}' ({})", self.unit(u).name, bonus.name()));
                    } else if !self.offer(u).is_empty() {
                        reasons.push(format!("'{bonus}' is not in the offer"));
                    }
                } else if let Some(id) = target {
                    reasons.push(format!("no squad unit on the map has id {id}"));
                }
                reasons.extend(self.offer_text(chooser.unwrap_or(e)));
            }
            Action::Extract => {
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot extract");
                }
                if !self.is_landing(here) {
                    let nearest = self.landing.iter().map(|h| h.distance(here)).min().unwrap_or(0);
                    reasons.push(format!(
                        "{name} at {here} is not on the landing zone (L hexes on the map; the nearest is {nearest} hexes away)"
                    ));
                }
            }
            Action::Escape => {
                if self.unit(e).faction != Faction::Squad {
                    return format!("{name} cannot escape");
                }
                if !self.has_escape(e) {
                    reasons.push(format!(
                        "the mech of {name} has no escape device (on the ship: 'research {0}', then 'fit {0} <unit id>')",
                        Upgrade::Escape
                    ));
                }
                if ap < Action::ESCAPE_AP {
                    reasons.push(format!("{name} has {ap} AP, an escape needs {}", Action::ESCAPE_AP));
                }
            }
            Action::EndTurn => {}
            Action::Go { to } => {
                if let Err(why) = self.go_path(to) {
                    return why;
                }
            }
            Action::March { to } => reasons = self.march_problems(to),
        }
        if reasons.is_empty() {
            return "it does not fit the current state".to_string();
        }
        reasons.join("; ")
    }

    /// Checks unit id `target` as the target of an attack or jab by the active unit that reaches
    /// up to `max` hexes (the unit's range for attacks, `JAB_RANGE` for jabs).
    /// `Err` for a problem that makes other checks meaningless (unknown id, an enemy out of sight,
    /// own side), `Ok(Some)` when the target is too far away, `Ok(None)` when the target is fine.
    /// An enemy out of sight gets the same text as an unknown id, so a rejection never tells where
    /// a hidden enemy is. For `max` 1 the text is `... is not adjacent (distance 2)`, else
    /// `... is out of range (distance 5, Ada's range 4)`.
    fn target_problem(&self, target: u32, max: u32) -> Result<Option<String>, String> {
        let e = self.active_unit();
        let Some(t) = self.entity_by_id(target).filter(|t| self.unit(e).faction != Faction::Squad || self.in_sight(*t))
        else {
            return Err(format!("no living unit in sight has id {target}"));
        };
        if self.unit(t).faction == self.unit(e).faction {
            return Err(format!("{} is on your side", self.label(t)));
        }
        let d = self.pos(e).distance(self.pos(t));
        if in_reach(d, max) {
            return Ok(None);
        }
        let label = self.label(t);
        Ok(Some(if max <= 1 {
            format!("{label} is not adjacent (distance {d})")
        } else {
            format!("{label} is out of range (distance {d}, {}'s range {max})", self.unit(e).name)
        }))
    }

    /// Checks unit id `target` as the target of a patch by squad unit `e`. `Err` for a problem that
    /// makes other checks meaningless (unknown id or an enemy out of sight, an enemy), else the list
    /// of problems: too far away, full HP. Empty when the target is fine.
    fn patch_problems(&self, e: Entity, target: u32) -> Result<Vec<String>, String> {
        let Some(t) = self.entity_by_id(target).filter(|t| self.in_sight(*t)) else {
            return Err(format!("no living unit in sight has id {target}"));
        };
        let label = self.label(t);
        if self.unit(t).faction != self.unit(e).faction {
            return Err(format!("{label} is an enemy: patch works only on squad units"));
        }
        let mut problems = Vec::new();
        let d = self.pos(e).distance(self.pos(t));
        if d > 1 {
            problems.push(format!("{label} is not adjacent (distance {d})"));
        }
        let (hp, max_hp) = (self.vitals(t).hp, self.stats(t).max_hp);
        if hp >= max_hp {
            problems.push(format!("{label} has full HP ({hp}/{max_hp})"));
        }
        Ok(problems)
    }

    /// Ids of the legal patch targets of squad unit `e`, sorted: `e` itself and adjacent squad units
    /// with less than max HP.
    fn patch_targets(&self, e: Entity) -> Vec<u32> {
        self.by_id(self.units.clone())
            .into_iter()
            .map(|t| self.unit(t).id)
            .filter(|id| self.patch_problems(e, *id).is_ok_and(|p| p.is_empty()))
            .collect()
    }

    /// The HP that a patch gives unit `t` now.
    fn patch_gain(&self, t: Entity) -> u32 {
        PATCH_HP.min(self.stats(t).max_hp.saturating_sub(self.vitals(t).hp))
    }

    /// Why unit `e` cannot `repair` now, one text for each failed check. Empty when it can. An awake
    /// enemy out of sight does not count, and no text tells about it.
    fn repair_problems(&self, e: Entity) -> Vec<String> {
        let name = &self.unit(e).name;
        if self.unit(e).faction != Faction::Squad {
            return vec![format!("{name} cannot repair")];
        }
        let mut problems = Vec::new();
        let (v, max_hp) = (self.vitals(e), self.stats(e).max_hp);
        if v.ap < REPAIR_AP {
            problems.push(format!("{name} has {} AP, a repair needs {REPAIR_AP}", v.ap));
        }
        if v.hp >= max_hp {
            problems.push(format!("{name} has full HP ({}/{max_hp})", v.hp));
        }
        let here = self.pos(e);
        let near = self.awake_enemies_in_sight().map(|x| (self.pos(x).distance(here), self.unit(x).id, x)).min();
        if let Some((d, _, x)) = near.filter(|(d, _, _)| *d <= DISCARD_RANGE) {
            problems.push(format!(
                "the awake enemy {} is too near (distance {d}): a repair needs every awake enemy in sight to be more \
                 than {DISCARD_RANGE} hexes away",
                self.label(x)
            ));
        }
        problems
    }

    fn can_repair(&self, e: Entity) -> bool {
        self.repair_problems(e).is_empty()
    }

    /// The most HP that one repair of unit `e` gives.
    fn repair_max(&self, e: Entity) -> u32 {
        if self.has_trait(e, Trait::Mechanic) { MECHANIC_REPAIR_HP } else { REPAIR_HP }
    }

    /// The HP that a repair gives unit `e` now.
    fn repair_gain(&self, e: Entity) -> u32 {
        self.repair_max(e).min(self.stats(e).max_hp.saturating_sub(self.vitals(e).hp))
    }

    /// The active squad unit restores HP to itself. No randomness.
    fn repair(&mut self) -> String {
        let e = self.active_unit();
        let gain = self.repair_gain(e);
        self.world.get_mut::<Vitals>(e).expect("vitals").hp += gain;
        let ap = self.spend_ap(e, REPAIR_AP);
        let msg = format!(
            "{0} repairs itself: {gain:+} HP. {0} HP {1}/{2}. AP left: {ap}.",
            self.unit(e).name,
            self.vitals(e).hp,
            self.stats(e).max_hp
        );
        self.log(msg.clone());
        msg
    }

    /// The wrecks, salvaged or not, sorted by hex.
    pub fn wrecks(&self) -> &[Wreck] {
        &self.wrecks
    }

    /// The wreck on hex `h`, salvaged or not.
    fn wreck_at(&self, h: Hex) -> Option<&Wreck> {
        self.wrecks.iter().find(|w| w.pos == h)
    }

    /// True when a wreck that is not salvaged is on hex `h`.
    fn is_open_wreck(&self, h: Hex) -> bool {
        self.wreck_at(h).is_some_and(|w| !w.salvaged)
    }

    /// `WRECKS: (5, -2) harpoon, 5 hexes E of Ada [1]; (-3, 7) salvaged` with a newline: each wreck
    /// with its content, and the distance and direction from the nearest squad unit (tie: lowest id).
    /// Empty when the game is over.
    fn wrecks_text(&self) -> String {
        let part = |w: &Wreck| {
            if w.salvaged { format!("{} salvaged", w.pos) } else { self.site_text(w.pos, &w.content.to_string()) }
        };
        self.sites_line("WRECKS", self.wrecks.iter().map(part).collect())
    }

    /// `CACHES: (5, -2) one-use item surge x2, 5 hexes E of Ada [1]; (-3, 7) searched` with a newline, like
    /// `wrecks_text`. Empty when the game is over.
    fn caches_text(&self) -> String {
        let part = |c: &Cache| {
            if c.searched { format!("{} searched", c.pos) } else { self.site_text(c.pos, &c.content.to_string()) }
        };
        self.sites_line("CACHES", self.caches.iter().map(part).collect())
    }

    /// `PODS: (5, -2) full, 5 hexes E of Ada [1]; (-3, 7) empty` with a newline, like `wrecks_text`. Empty when the
    /// game is over.
    fn pods_text(&self) -> String {
        let part = |p: &Pod| if p.absorbed { format!("{} empty", p.pos) } else { self.site_text(p.pos, "full") };
        self.sites_line("PODS", self.pods.iter().map(part).collect())
    }

    /// `TRAPS: (2, -1) placed by Ada [1]; (4, 0) placed by Cog [3]` with a newline. Empty without a trap and
    /// when the game is over.
    fn traps_text(&self) -> String {
        let part = |t: &Trap| format!("{} placed by {} [{}]", t.pos, t.owner_name, t.owner);
        self.sites_line("TRAPS", self.traps.iter().map(part).collect())
    }

    /// The steam traps on the map, in the order of their placement.
    pub fn traps(&self) -> &[Trap] {
        &self.traps
    }

    /// The trap on hex `h`.
    fn trap_at(&self, h: Hex) -> Option<&Trap> {
        self.traps.iter().find(|t| t.pos == h)
    }

    /// The hex of the trap that snaps when an enemy completes a move to `h`: the trap on `h`, else the trap
    /// on the lowest adjacent hex.
    pub(crate) fn trap_near(&self, h: Hex) -> Option<Hex> {
        self.traps.iter().map(|t| t.pos).filter(|p| p.distance(h) <= 1).min_by_key(|p| (p.distance(h), *p))
    }

    /// The hexes on which unit `e` can place a trap: adjacent, passable, without a unit and without a trap.
    fn trap_hexes(&self, e: Entity) -> Vec<Hex> {
        let open = |h: &Hex| self.map.is_passable(*h) && self.unit_at(*h).is_none() && self.trap_at(*h).is_none();
        self.pos(e).neighbors().into_iter().filter(open).collect()
    }

    /// The hexes to which unit `e` can leap, sorted: exactly `LEAP_DISTANCE` hexes away, seen, free, passable and
    /// not a ridge.
    fn leap_hexes(&self, e: Entity) -> BTreeSet<Hex> {
        let here = self.pos(e);
        let open = |h: &Hex| {
            h.distance(here) == LEAP_DISTANCE
                && self.fog.sight(*h) != Sight::Unseen
                && self.map.is_passable(*h)
                && !self.map.is_high(*h)
                && self.unit_at(*h).is_none()
        };
        here.neighbors().into_iter().flat_map(|n| n.neighbors()).filter(open).collect()
    }

    /// The active squad unit places a trap at `at`. No randomness.
    fn place_trap(&mut self, at: Hex) -> String {
        let e = self.active_unit();
        let (owner, owner_name) = (self.unit(e).id, self.unit(e).name.clone());
        let used = self.deck_mut(e).use_up(Card::Trap);
        debug_assert!(used, "{owner_name} placed a trap without the item");
        let ap = self.spend_ap(e, Card::Trap.ap_cost());
        let msg = format!("{owner_name} places a trap at {at}. AP left: {ap}.");
        self.traps.push(Trap { pos: at, owner, owner_name });
        self.log(msg.clone());
        msg
    }

    /// Enemy `e` completed a move (hunting or roaming). A trap on its hex or next to it snaps (`trap_near`; one
    /// move triggers only one trap). The enemy takes `TRAP_DAMAGE`, also under a carapace, and loses its AP,
    /// so its turn ends. A roaming apex starts to hunt. The event is always logged. Nothing for a squad unit.
    ///
    /// When the enemy dies, the squad unit that placed the trap gets the kill, when it is still a squad unit on
    /// the map. The dead enemy was the active unit, so the turn of the next unit starts here. Returns false
    /// when the enemy died.
    fn snap_trap(&mut self, e: Entity) -> bool {
        if self.unit(e).faction != Faction::Enemy {
            return true;
        }
        let Some(at) = self.trap_near(self.pos(e)) else {
            return true;
        };
        let i = self.traps.iter().position(|t| t.pos == at).expect("the trap that snaps");
        let trap = self.traps.remove(i);
        let hp = self.damage(e, TRAP_DAMAGE);
        self.world.get_mut::<Vitals>(e).expect("vitals").ap = 0;
        self.log(format!(
            "The trap at {at} snaps: {} takes {TRAP_DAMAGE} damage. HP {hp}/{}.",
            self.label(e),
            self.stats(e).max_hp
        ));
        let (seen_at, hex) = (self.fog.is_visible(at).then_some(at), self.seen_pos(e));
        if seen_at.is_some() || hex.is_some() {
            self.cue(Cue::Trap { at: seen_at, unit: self.cue_unit(e), hex, damage: TRAP_DAMAGE });
        }
        if hp > 0 {
            self.wake(e, "is hit by the trap");
            return true;
        }
        let owner = self.entity_by_id(trap.owner).filter(|o| self.unit(*o).faction == Faction::Squad);
        self.destroy(e, owner);
        if self.outcome.is_none() {
            // `active` now points at the unit after the dead one.
            self.continue_turns();
        }
        false
    }

    /// The line of the wrecks, caches, pods or traps. Empty without `parts` and when the game is over.
    fn sites_line(&self, name: &str, parts: Vec<String>) -> String {
        if parts.is_empty() || self.outcome.is_some() {
            return String::new();
        }
        format!("{name}: {}\n", parts.join("; "))
    }

    /// `(5, -2) harpoon, 5 hexes E of Ada [1]`: the hex and content of an open wreck, cache or pod, and the way
    /// from the nearest squad unit (tie: lowest id).
    fn site_text(&self, at: Hex, content: &str) -> String {
        let head = format!("{at} {content}");
        let squad = self.units.iter().copied().filter(|e| self.unit(*e).faction == Faction::Squad);
        let Some(near) = squad.min_by_key(|e| (self.pos(*e).distance(at), self.unit(*e).id)) else {
            return head;
        };
        let (from, who) = (self.pos(near), self.label(near));
        match (from.distance(at), vision::direction(from, at)) {
            (d @ 1.., Some(direction)) => {
                format!("{head}, {d} {} {direction} of {who}", if d == 1 { "hex" } else { "hexes" })
            }
            _ => format!("{head}, {who} stands on it"),
        }
    }

    /// The supply caches, searched or not, sorted by hex.
    pub fn caches(&self) -> &[Cache] {
        &self.caches
    }

    /// The supply cache on hex `h`, searched or not.
    fn cache_at(&self, h: Hex) -> Option<&Cache> {
        self.caches.iter().find(|c| c.pos == h)
    }

    /// True when a supply cache that is not searched is on hex `h`.
    fn is_open_cache(&self, h: Hex) -> bool {
        self.cache_at(h).is_some_and(|c| !c.searched)
    }

    /// The blight pods, full or empty, sorted by hex.
    pub fn pods(&self) -> &[Pod] {
        &self.pods
    }

    /// The blight pod on hex `h`, full or empty.
    fn pod_at(&self, h: Hex) -> Option<&Pod> {
        self.pods.iter().find(|p| p.pos == h)
    }

    /// True when a full blight pod is on hex `h`.
    fn is_full_pod(&self, h: Hex) -> bool {
        self.pod_at(h).is_some_and(|p| !p.absorbed)
    }

    /// The active squad unit absorbs the blight pod under it: `POD_MUTATION` mutation for this unit and `POD_BIO`
    /// bio material for the squad. The pod is empty after that. A new mutation level opens an offer.
    fn absorb(&mut self) -> String {
        let e = self.active_unit();
        let (name, here) = (self.unit(e).name.clone(), self.pos(e));
        self.pods.iter_mut().find(|p| p.pos == here).expect("a legal absorb has a pod").absorbed = true;
        let ap = self.spend_ap(e, Action::ABSORB_AP);
        self.world.get_mut::<Mutation>(e).expect("a squad unit").pods += 1;
        self.materials.bio += POD_BIO;
        let msg = format!(
            "{name} absorbs the blight pod at {here}: {POD_MUTATION:+} mutation, mutation {}; {POD_BIO:+} bio material. \
             Squad bio material: {}. AP left: {ap}.",
            self.new_mutation_text(e),
            self.materials.bio
        );
        self.log(msg.clone());
        self.update_mutation_level(e);
        msg
    }

    /// The active squad unit searches the supply cache under it. It gets the uses of a one-use item (the piles
    /// of its deck do not change) or a perk, and up to `cache::SEARCH_HP` HP (`search_gain`). A perk changes the
    /// stats of the unit. No randomness.
    fn search(&mut self) -> String {
        let e = self.active_unit();
        let (name, here) = (self.unit(e).name.clone(), self.pos(e));
        let cache = self.caches.iter_mut().find(|c| c.pos == here).expect("a legal search has a cache");
        cache.searched = true;
        let content = cache.content;
        let ap = self.spend_ap(e, Action::SEARCH_AP);
        let gain = match content {
            CacheContent::Item(item) => {
                let mut deck = self.deck_mut(e);
                deck.items.extend([item; cache::ITEM_USES]);
                format!("{name} gets the {content}. Items of {name}: {}", item_text(&deck.item_uses()))
            }
            CacheContent::Perk(perk) => {
                self.add_perk(e, perk);
                format!("{name} gets the perk {perk} ({}) for this run", perk.effect())
            }
        };
        let healed = self.search_gain(e);
        let hp_text = if healed > 0 { format!(" {healed:+} HP.") } else { String::new() };
        self.world.get_mut::<Vitals>(e).expect("vitals").hp += healed;
        let (hp, max_hp) = (self.vitals(e).hp, self.stats(e).max_hp);
        let msg = format!(
            "{name} searches the supply cache at {here}: {gain}.{hp_text} {name} HP {hp}/{max_hp}. AP left: {ap}."
        );
        self.log(msg.clone());
        msg
    }

    /// The HP that a search gives unit `e` now.
    fn search_gain(&self, e: Entity) -> u32 {
        cache::SEARCH_HP.min(self.stats(e).max_hp.saturating_sub(self.vitals(e).hp))
    }

    /// Gives `perk` to unit `e`. The AP of this turn and the turn order of this round stay as they are.
    fn add_perk(&mut self, e: Entity, perk: Perk) {
        self.world.get_mut::<Perks>(e).expect("a squad unit").0.push(perk);
        let mut s = self.world.get_mut::<Stats>(e).expect("stats");
        match perk {
            Perk::Boiler => {
                s.max_ap += cache::BOILER_AP;
                s.speed = s.speed.saturating_sub(cache::BOILER_SPEED);
            }
            Perk::Barrel => s.range += cache::BARREL_RANGE,
        }
    }

    /// The active squad unit salvages the wreck under it: its hand goes to the discard pile, then it
    /// takes `SALVAGE_CARDS` cards of the wreck content into the hand. The squad gets
    /// `gear::SALVAGE_MINERALS` minerals. No randomness.
    fn salvage(&mut self) -> String {
        let e = self.active_unit();
        let (name, here) = (self.unit(e).name.clone(), self.pos(e));
        let wreck = self.wrecks.iter_mut().find(|w| w.pos == here).expect("a legal salvage has a wreck");
        wreck.salvaged = true;
        let new = [wreck.content; SALVAGE_CARDS];
        let mut deck = self.deck_mut(e);
        let old = deck.discard_hand();
        deck.hand.extend_from_slice(&new);
        let ap = self.spend_ap(e, Action::SALVAGE_AP);
        self.materials.minerals += gear::SALVAGE_MINERALS;
        let old = if old.is_empty() { "no cards".to_string() } else { card_keys(&old) };
        let msg = format!(
            "{name} salvages the wreck at {here}: new cards in hand: {}; discarded: {old}; {:+} minerals. Squad \
             minerals: {}. AP left: {ap}.",
            card_keys(&new),
            gear::SALVAGE_MINERALS,
            self.materials.minerals
        );
        self.log(msg.clone());
        msg
    }

    /// `None` when hex `h` is in sight. Otherwise the only thing a rejection may say about it:
    /// `(q, r) has not been seen yet` (unseen) or `(q, r) is not in sight now` (remembered). Never
    /// its terrain or a unit on it.
    fn hidden_hex_reason(&self, h: Hex) -> Option<String> {
        match self.fog.sight(h) {
            Sight::Visible => None,
            Sight::Remembered => Some(format!("{h} is not in sight now")),
            Sight::Unseen => Some(format!("{h} has not been seen yet")),
        }
    }

    /// The hexes a `go` of the active squad unit to `to` steps on, in order (`to` last), or why
    /// there is no such walk. `to` can be any hex of the map, seen or unseen. The path is the one of `go_route`.
    fn go_path(&self, to: Hex) -> Result<Vec<Hex>, String> {
        let e = self.active_unit();
        let name = &self.unit(e).name;
        let ap = self.vitals(e).ap;
        if self.map.get(to).is_none() {
            return Err(format!("{to} is off the map"));
        }
        if self.unit(e).faction != Faction::Squad {
            return Err(format!("{name} cannot go"));
        }
        if to == self.pos(e) {
            return Err(format!("{name} already stands on {to}"));
        }
        if ap < Action::MOVE_AP {
            return Err(format!("{name} has {ap} AP, each step of a go needs {}", Action::MOVE_AP));
        }
        let path = self.go_route(to)?;
        let first = Action::Move { to: path[0] };
        if !self.legal_actions_raw().contains(&first) {
            return Err(format!("the first step, '{first}', is not possible: {}", self.illegal_reason(&first)));
        }
        Ok(path)
    }

    /// The way of the active unit to `to`, another hex of the map, with what the squad knows now: the shortest path
    /// found by a breadth-first search in `Hex::neighbors` order (ties are deterministic) over the hexes of `go_open`.
    /// A way over seen hexes only wins against another way of the same length. `Err` when `to` is known rock, a known
    /// ridge or taken by a unit in sight, or when there is no way. It never reads the terrain of an unseen hex or a
    /// unit on it, and the reason names only known things.
    fn go_route(&self, to: Hex) -> Result<Vec<Hex>, String> {
        let e = self.active_unit();
        let here = self.pos(e);
        if self.fog.sight(to) != Sight::Unseen {
            // The terrain of a known hex is known (remembered hexes keep the terrain last seen).
            if !self.map.is_passable(to) {
                return Err(format!("{to} is rock"));
            }
            if self.map.is_high(to) {
                return Err(format!("{to} is a ridge: go does not climb; walk next to it, then 'climb {} {}'", to.q, to.r));
            }
        }
        if let Some(other) = self.unit_at(to).filter(|u| *u != e && self.in_sight(*u)) {
            return Err(format!("{to} is occupied by {}", self.label(other)));
        }
        let any = self.map.bfs(here, |h| self.go_open(e, h));
        if !any.contains_key(&to) {
            return Err(self.go_blocked_reason(to));
        }
        Ok(self.go_way(e, to, any))
    }

    /// The path of unit `e` to `to`, a reached hex of `any` (the search over the hexes of `go_open`). A way over seen
    /// hexes only wins against another way of the same length.
    fn go_way(&self, e: Entity, to: Hex, any: std::collections::BTreeMap<Hex, (u32, Hex)>) -> Vec<Hex> {
        let here = self.pos(e);
        let steps = any[&to].0;
        let known = self.go_search(e);
        let reached = if known.get(&to).is_some_and(|(n, _)| *n == steps) { known } else { any };
        let mut path = vec![to];
        let mut at = to;
        while reached[&at].1 != here {
            at = reached[&at].1;
            path.push(at);
        }
        path.reverse();
        path
    }

    /// What a `go` of the active unit to `to` costs, or the reason why it is not possible. Changes nothing. For the
    /// render mode: `go` is not in `legal_actions`. The walk can stop earlier, for example when an enemy comes into
    /// sight, and it can become longer when new ground comes into sight.
    pub fn go_preview(&self, to: Hex) -> Result<GoPreview, String> {
        if let Some(outcome) = self.outcome {
            return Err(format!("the game is over: {outcome}"));
        }
        let path = self.go_path(to)?;
        let ap = self.vitals(self.active_unit()).ap;
        let ap_cost = (path.len() as u32 * Action::MOVE_AP).min(ap);
        // `go_path` accepts only a unit with the AP for a step.
        let end = path[(ap_cost / Action::MOVE_AP) as usize - 1];
        let warning = if ap_cost == ap { self.no_extract_warning(end, false) } else { None };
        let through_unseen = path.iter().any(|h| self.fog.sight(*h) == Sight::Unseen);
        Ok(GoPreview { steps: path.len() as u32, ap_cost, through_unseen, warning })
    }

    /// Why `action` is not legal now, with the text of a rejection in `act`. `None` for a legal action. Changes
    /// nothing. For the render mode.
    pub fn why_not(&self, action: &Action) -> Option<String> {
        if let Some(outcome) = self.outcome {
            return Some(format!("the game is over: {outcome}"));
        }
        let legal = match action {
            Action::Go { to } => self.go_path(*to).is_ok(),
            Action::March { to } => self.march_problems(*to).is_empty(),
            _ => self.legal_actions_raw().contains(&self.own_form(action)),
        };
        (!legal).then(|| self.illegal_reason(action))
    }

    /// Why `go` finds no path to the hex `to`, which is not known to be blocked itself. Unseen hexes are open.
    /// Each check lifts one kind of block of the `go` search; the first check that opens a path gives the reason: units in sight,
    /// ridges, then rock. With no single reason the general text.
    /// Uses only what the squad knows (known terrain, units in sight). One short sentence.
    fn go_blocked_reason(&self, to: Hex) -> String {
        let e = self.active_unit();
        let seen = |h: Hex| self.fog.sight(h) != Sight::Unseen;
        // The terrain checks pass on unseen hexes, so they never read hidden terrain.
        let no_rock = |h: Hex| !seen(h) || self.map.is_passable(h);
        let no_ridge = |h: Hex| !seen(h) || !self.map.is_high(h);
        let no_unit = |h: Hex| self.unit_at(h).filter(|u| *u != e && self.in_sight(*u)).is_none();
        let reaches = |open: &dyn Fn(Hex) -> bool| self.map.bfs(self.pos(e), open).contains_key(&to);
        if reaches(&|h| no_rock(h) && no_ridge(h)) {
            format!("units in sight block every known route to {to}")
        } else if reaches(&|h| no_rock(h) && no_unit(h)) {
            format!("ridges block every known route to {to}; go does not climb")
        } else if reaches(&|h| no_ridge(h) && no_unit(h)) {
            format!("rock blocks every known route to {to}; mine a rock or pick another hex")
        } else {
            format!("no free path to {to} (go does not cross known rock, known ridges and units in sight)")
        }
    }

    /// `go_search` from the active unit.
    #[cfg(test)]
    fn go_reachable(&self) -> std::collections::BTreeMap<Hex, (u32, Hex)> {
        self.go_search(self.active_unit())
    }

    /// The breadth-first search (`HexMap::bfs`) from unit `e`, active or not, over the known hexes (visible or
    /// remembered) of `go_open`. For each reached hex: the number of steps and the hex it was reached from. The
    /// warnings about the way back use it, so they never count on an unseen hex.
    fn go_search(&self, e: Entity) -> std::collections::BTreeMap<Hex, (u32, Hex)> {
        self.map.bfs(self.pos(e), |h| self.fog.sight(h) != Sight::Unseen && self.go_open(e, h))
    }

    /// True when a `go` of unit `e` can plan a step onto `h`: each unseen hex, whatever its terrain is (its terrain and
    /// its units are never read), and each known hex without rock, ridge or another unit in sight.
    fn go_open(&self, e: Entity, h: Hex) -> bool {
        self.fog.sight(h) == Sight::Unseen
            || (self.map.is_passable(h)
                && !self.map.is_high(h)
                && self.unit_at(h).filter(|u| *u != e && self.in_sight(*u)).is_none())
    }

    /// Living enemies in sight, sorted by id.
    fn enemies_in_sight(&self) -> Vec<Entity> {
        self.by_id(
            self.units.iter().copied().filter(|e| self.unit(*e).faction == Faction::Enemy && self.in_sight(*e)).collect(),
        )
    }

    /// Does a `go` of the active squad unit to `to` (checked by `act`): one normal `move` per
    /// path step, each with its own event, fog update and wake-ups. Stops when the unit reaches
    /// `to`, has no AP left, a hostile that was not in sight before the step is in sight, an
    /// enemy in sight woke, or the apex starts to hunt (in sight or not). When a step shows that a later
    /// step is blocked, the walk goes on along a new path; it stops when `to` itself is blocked or when there is
    /// no path (`go_route`). Logs and returns a summary that
    /// names every reason for the stop. After a new path the summary has `The route changed: new ground came
    /// into sight.` When the whole path (the steps done and the newest path) is longer than the hex distance, it
    /// has `Whole route: 7 steps, 3 done (straight distance 4).` before the reasons.
    fn go(&mut self, to: Hex) -> String {
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        // The steps still to do on the newest path. `None`: there is no way any more.
        let mut rest = Some(std::collections::VecDeque::from(self.go_path(to).expect("act checks the go path")));
        let straight = self.pos(e).distance(to);
        let (mut steps, mut changed) = (0, "");
        let mut stops: Vec<String> = Vec::new();
        while let Some(step) = rest.as_mut().and_then(|path| path.pop_front()) {
            let mv = Action::Move { to: step };
            if !self.legal_actions_raw().contains(&mv) {
                stops.push(format!("the next step to {step} is not possible ({})", self.illegal_reason(&mv)));
                break;
            }
            let in_sight_before = self.enemies_in_sight();
            let hunted_before = self.apex_state() == ApexState::Hunting;
            let dormant_before: Vec<Entity> = self.units.iter().copied().filter(|x| self.is_unaware(*x)).collect();
            self.apply(&mv);
            steps += 1;
            let labels = |list: Vec<Entity>| list.into_iter().map(|x| self.label(x)).collect::<Vec<_>>().join(", ");
            let new_in_sight: Vec<Entity> =
                self.enemies_in_sight().into_iter().filter(|x| !in_sight_before.contains(x)).collect();
            // Only a wake of an enemy the squad saw (before or after the step) stops the walk, so
            // a stop never tells about a hidden enemy.
            let mut seen = in_sight_before.clone();
            seen.extend(self.enemies_in_sight().into_iter().filter(|x| !in_sight_before.contains(x)));
            let woke: Vec<Entity> =
                self.by_id(seen.into_iter().filter(|x| dormant_before.contains(x) && !self.is_unaware(*x)).collect());
            // The start of the hunt is always logged, so this stop tells nothing new. It has no position.
            let hunt_starts = self.apex_state() == ApexState::Hunting
                && !hunted_before
                && !woke.iter().any(|x| self.is_apex(*x));
            if self.pos(e) == to {
                stops.push(format!("reached {to}"));
            }
            if hunt_starts {
                stops.push(format!("the {} starts hunting", self.apex_name()));
            }
            if !new_in_sight.is_empty() {
                stops.push(format!("enemy now in sight: {}", labels(new_in_sight)));
            }
            if !woke.is_empty() {
                stops.push(format!("enemy woke: {}", labels(woke)));
            }
            if self.vitals(e).ap == 0 {
                stops.push("out of AP".to_string());
            }
            // An enemy that comes into sight on the target is a reason of its own (see above).
            let taken = self.unit_at(to).is_some_and(|x| self.in_sight(x));
            let blocked = |h: &Hex| !self.go_open(e, *h);
            if !taken && rest.as_ref().is_some_and(|path| path.iter().any(blocked)) {
                match self.go_route(to) {
                    Ok(path) => {
                        rest = Some(path.into());
                        changed = " The route changed: new ground came into sight.";
                    }
                    Err(why) => {
                        rest = None;
                        stops.push(why);
                    }
                }
            }
            if !stops.is_empty() {
                break;
            }
        }
        let s = if steps == 1 { "" } else { "s" };
        let route = match rest.map(|path| steps + path.len()) {
            Some(total) if total > straight as usize => {
                format!("{changed} Whole route: {total} steps, {steps} done (straight distance {straight}).")
            }
            _ => changed.to_string(),
        };
        let msg = format!(
            "{name} goes toward {to}: {steps} step{s}, now at {}, AP left: {}.{route} Stopped: {}.",
            self.pos(e),
            self.vitals(e).ap,
            stops.join("; ")
        );
        self.log(msg.clone());
        msg
    }

    /// The squad units on the map, by id.
    fn squad(&self) -> Vec<Entity> {
        self.by_id(self.units.iter().copied().filter(|e| self.unit(*e).faction == Faction::Squad).collect())
    }

    /// True when a squad unit stands on `to` and each other one stands next to it.
    fn gathered_at(&self, to: Hex) -> bool {
        let far: Vec<i32> = self.squad().into_iter().map(|e| self.pos(e).distance(to)).collect();
        far.contains(&0) && far.iter().all(|d| *d <= 1)
    }

    /// `(3, -2) is rock` or `(3, -2) is a ridge: march does not climb`, when the squad knows it.
    fn known_block(&self, to: Hex) -> Option<String> {
        if self.fog.sight(to) == Sight::Unseen {
            None
        } else if !self.map.is_passable(to) {
            Some(format!("{to} is rock"))
        } else {
            self.map.is_high(to).then(|| format!("{to} is a ridge: march does not climb"))
        }
    }

    /// True when the squad knows that no squad unit can walk to the hex `to`, which is not known to be blocked itself, or
    /// to a hex next to it. Only known rock and known ridges block; units do not, because they can move away. Unseen
    /// hexes are open.
    fn march_cut_off(&self, to: Hex) -> bool {
        let open = |h: Hex| self.fog.sight(h) == Sight::Unseen || (self.map.is_passable(h) && !self.map.is_high(h));
        // One search from the target for all units. A unit can stand on a ridge and walk down from it, so the search
        // must only come next to the unit.
        let reached = self.map.bfs(to, open);
        !self.squad().into_iter().any(|e| {
            let here = self.pos(e);
            here == to || here.neighbors().iter().any(|n| reached.contains_key(n))
        })
    }

    /// Why a `march` to `to` is not possible now, one text for each failed check. Empty when it is possible. It reads
    /// no unseen terrain and no unit out of sight.
    fn march_problems(&self, to: Hex) -> Vec<String> {
        let e = self.active_unit();
        let name = &self.unit(e).name;
        if self.map.get(to).is_none() {
            return vec![format!("{to} is off the map")];
        }
        if self.unit(e).faction != Faction::Squad {
            return vec![format!("{name} cannot march")];
        }
        let mut problems: Vec<String> = self.known_block(to).into_iter().collect();
        if problems.is_empty() && self.march_cut_off(to) {
            problems.push(format!("no known way leads to {to}"));
        }
        let foes: Vec<String> = self.enemies_in_sight().into_iter().map(|x| self.label(x)).collect();
        if !foes.is_empty() {
            problems.push(format!("a march needs quiet ground, and an enemy is in sight (a dormant one also counts): {}", foes.join(", ")));
        }
        for u in self.squad() {
            if let Some(m) = self.mutation(u).filter(|m| *m >= MUTATION_LIMIT) {
                problems.push(format!("{} is unstable (mutation {m})", self.label(u)));
            }
        }
        if !self.offer(e).is_empty() {
            problems.push(format!("{name} has an open mutation offer: choose a bonus first with 'mutate <key>'"));
        }
        if self.gathered_at(to) {
            problems.push(format!("the squad has already arrived at {to}"));
        }
        problems
    }

    /// The next step of the active unit in a `march` to `to`, with the path rules of `go`: toward `to` itself while no
    /// squad unit stands on it, else toward the nearest free hex next to it (tie: lowest hex). `None` when the unit has
    /// no AP or cannot get closer.
    fn march_step(&self, to: Hex) -> Option<Action> {
        let e = self.active_unit();
        let here = self.pos(e);
        if self.vitals(e).ap < Action::MOVE_AP || here == to {
            return None;
        }
        let taken = self.squad().into_iter().any(|u| self.pos(u) == to);
        if taken && here.distance(to) == 1 {
            return None;
        }
        let any = self.map.bfs(here, |h| self.go_open(e, h));
        let goals = if taken { to.neighbors().to_vec() } else { vec![to] };
        let (_, goal) = goals.into_iter().filter_map(|h| Some((any.get(&h)?.0, h))).min()?;
        let step = Action::Move { to: *self.go_way(e, goal, any).first()? };
        self.legal_actions_raw().contains(&step).then_some(step)
    }

    fn march_watch(&self) -> MarchWatch {
        let stable = |e: &Entity| self.mutation(*e).is_some_and(|m| m < MUTATION_LIMIT);
        MarchWatch {
            batch: self.batch_watch(),
            damage_taken: self.damage_taken,
            stable: self.squad().into_iter().filter(stable).map(|e| self.unit(e).id).collect(),
            newest_track: self.tracks.newest_known(),
            cues: self.cues.len(),
        }
    }

    /// The reason of a `march` that stops for tracks (`Tracks::has_fresh_news`).
    fn track_stop(&self) -> String {
        format!("the squad found newer tracks of the {}", self.apex_name())
    }

    /// The events since `before` that stop a `march` to `to`. No enemy was in sight then. An enemy that came into sight
    /// and left it again in one enemy turn counts too, and so does a loss of HP that a healing hides.
    fn march_stops(&self, to: Hex, before: &MarchWatch) -> Vec<String> {
        // These have the awake enemies and the apex that are in sight now.
        let mut why = self.watch_reasons(&before.batch);
        let now = self.batch_watch();
        let dormant: Vec<String> = now
            .dormant_in_sight
            .iter()
            .filter(|id| **id != APEX_ID)
            .filter_map(|id| Some(self.label(self.entity_by_id(*id)?)))
            .collect();
        if !dormant.is_empty() {
            why.push(format!("dormant enemy came into sight: {}", dormant.join(", ")));
        }
        let known = |id: u32| {
            now.awake_in_sight.contains(&id)
                || now.dormant_in_sight.contains(&id)
                || before.batch.squad_hp.iter().any(|(x, _, _)| *x == id)
        };
        let mut gone: Vec<String> = Vec::new();
        for cue in &self.cues[before.cues..] {
            let seen = match cue {
                Cue::Step { unit, .. } | Cue::Seen { unit, .. } | Cue::Trap { unit, hex: Some(_), .. } => unit,
                Cue::Attack { from: None, target, .. } => {
                    why.push(format!("an enemy out of sight attacked {}", target.name));
                    continue;
                }
                _ => continue,
            };
            let text = format!("{} [{}]", seen.name, seen.id);
            if !known(seen.id) && !gone.contains(&text) {
                gone.push(text);
            }
        }
        if !gone.is_empty() {
            why.push(format!("enemy came into sight for a moment: {}", gone.join(", ")));
        }
        for e in self.squad() {
            let Unit { id, name, .. } = self.unit(e);
            let lost = self.damage_taken[*id as usize - 1] - before.damage_taken[*id as usize - 1];
            let hp_fell = before.batch.squad_hp.iter().any(|(x, _, hp)| x == id && self.vitals(e).hp < *hp);
            if lost > 0 && !hp_fell {
                why.push(format!("{name} lost {lost} HP"));
            }
            if before.stable.contains(id) && self.mutation(e).is_some_and(|m| m >= MUTATION_LIMIT) {
                why.push(format!("{name} is unstable now"));
            }
        }
        // Stricter than the event in `learn_tracks`: only for fresh news.
        if self.apex_alive && !self.apex_in_sight() && self.tracks.has_fresh_news(before.newest_track, self.round) {
            why.push(self.track_stop());
        }
        why.extend(self.known_block(to));
        if self.gathered_at(to) {
            why.push("the squad has arrived".to_string());
        }
        why
    }

    /// Does a `march` to `to` (checked by `act`): from the active unit on, each squad unit walks toward `to` in its own
    /// turn (`march_step`), and then its turn ends. Each step is a normal `move` and each end a normal `end_turn`, with
    /// the enemy turns after it (`perform`). It stops at each reason of `march_stops`, at the turn of a unit with an open
    /// mutation offer, after `MARCH_ROUNDS` rounds, after a round in which no unit can get closer, and, when `to` is in
    /// the landing zone, when a unit there has 0 AP and an open turn for `extract`. Logs and returns the summary: the
    /// reasons come first, because the window cuts a long text. Newer tracks that did not stop the march are at the end.
    fn march(&mut self, to: Hex) -> String {
        let (first_round, blight, first_track) = (self.round, self.blight, self.tracks.newest_known());
        // The turns in a row that ended because their unit could not get closer.
        let mut stuck = 0;
        let stops = loop {
            let before = self.march_watch();
            let (turn, step) = (self.turn, self.march_step(to));
            match &step {
                Some(_) => stuck = 0,
                // A unit without AP is not stuck.
                None => stuck += usize::from(self.vitals(self.active_unit()).ap > 0),
            }
            self.perform(step.as_ref().unwrap_or(&Action::EndTurn));
            let mut stops = self.march_stops(to, &before);
            if self.outcome.is_some() {
                break stops;
            }
            let e = self.active_unit();
            let name = &self.unit(e).name;
            if self.turn == turn {
                if self.is_landing(to) && self.vitals(e).ap == 0 {
                    stops.push(format!("{name} has 0 AP on the landing zone and can extract"));
                }
            } else {
                if !self.offer(e).is_empty() {
                    stops.push(format!("{name} has an open mutation offer"));
                }
                if self.round >= first_round + MARCH_ROUNDS {
                    stops.push(format!("the {MARCH_ROUNDS} rounds of the order are over"));
                }
                if stuck >= self.squad().len() {
                    stops.push("no unit can get closer".to_string());
                }
            }
            if !stops.is_empty() {
                break stops;
            }
        };
        let rounds = self.round - first_round;
        let s = if rounds == 1 { "" } else { "s" };
        let mut msg = format!("March toward {to} stopped: {}. {rounds} round{s} passed", stops.join("; "));
        if self.blight != blight {
            msg += &format!(", BLIGHT {blight} -> {}", self.blight);
        }
        let place = |e: Entity| {
            let at = self.pos(e);
            format!("{} {at} distance {}", self.unit(e).name, at.distance(to))
        };
        let places: Vec<String> = self.squad().into_iter().map(place).collect();
        if !places.is_empty() {
            msg += &format!(". {}", places.join(", "));
        }
        if let (Some(name), Some((ap, max_ap))) = (self.active_name(), self.active_ap()) {
            msg += &format!(". Now: {name}, AP {ap}/{max_ap}");
        }
        msg += ".";
        let newer = self.tracks.newer_than(first_track);
        if let Some(t) = newer.filter(|_| self.apex_alive && !stops.contains(&self.track_stop())) {
            msg += &format!(" Newest track: {} going {}, {}.", t.pos, t.direction, track::age_text(t.round, self.round));
        }
        self.log(msg.clone());
        msg
    }

    /// The signs of hidden enemies: for each living enemy out of sight (not the apex, see
    /// `apex_sign`), the nearest living squad unit (tie: lowest id) senses it when it is at most
    /// `SENSE_RANGE` hexes away. A sign holds
    /// only that unit, the direction (`vision::direction`), the distance band and the number of
    /// enemies that share these three (signs are merged). Sorted by unit
    /// id, then band, then direction (`vision::DIRECTION_NAMES` order). Recomputed from the
    /// current state; no randomness. Empty when the game is over.
    pub(crate) fn signs(&self) -> Vec<Sign> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        let squad = self.by_id(self.units.iter().copied().filter(|e| self.unit(*e).faction == Faction::Squad).collect());
        let mut out: Vec<Sign> = Vec::new();
        let senses = self
            .units
            .iter()
            .filter(|e| self.unit(**e).faction == Faction::Enemy && !self.is_apex(**e) && !self.in_sight(**e))
            .filter_map(|enemy| {
                let at = self.pos(*enemy);
                let unit = squad.iter().copied().min_by_key(|s| self.pos(*s).distance(at))?;
                let from = self.pos(unit);
                let band = vision::distance_band(from.distance(at))?;
                let direction = vision::direction(from, at)?;
                Some((self.unit(unit).id, direction, band))
            });
        // Enemies with the same unit, direction and band share one sign.
        for (unit, direction, band) in senses {
            match out.iter_mut().find(|s| (s.unit, s.direction, s.band) == (unit, direction, band)) {
                Some(s) => s.count += 1,
                None => out.push(Sign { unit, direction, band, count: 1 }),
            }
        }
        let dir_index = |d: &str| vision::DIRECTION_NAMES.iter().position(|n| *n == d);
        out.sort_by_key(|s| (s.unit, s.band, dir_index(s.direction)));
        out
    }

    /// `SIGNS: Ada [1] senses movement to the SE, 4-6 hexes away (2 hidden); ...` with a newline,
    /// or an empty string when there are no signs. The `(N hidden)` suffix appears only for N >= 2.
    fn signs_text(&self) -> String {
        let signs = self.signs();
        if signs.is_empty() {
            return String::new();
        }
        let parts: Vec<String> = signs
            .iter()
            .map(|s| {
                let who = self.entity_by_id(s.unit).map(|u| self.label(u)).unwrap_or_default();
                let more = if s.count >= 2 { format!(" ({} hidden)", s.count) } else { String::new() };
                format!("{who} senses movement to the {}, {} hexes away{more}", s.direction, s.band)
            })
            .collect();
        format!("SIGNS: {}\n", parts.join("; "))
    }

    /// The far sign: when no normal sign exists for the whole squad
    /// (`signs`), the squad unit and the hidden enemy (not the apex) that are nearest to each other (tie: lowest
    /// unit id, then lowest enemy id). `None` otherwise, and when the game is over. Recomputed from
    /// the current state; no randomness.
    pub(crate) fn far_sign(&self) -> Option<FarSign> {
        if self.outcome.is_some() || !self.signs().is_empty() {
            return None;
        }
        let of = |faction: Faction| self.units.iter().copied().filter(move |e| self.unit(*e).faction == faction);
        let (unit, enemy) = of(Faction::Squad)
            .flat_map(|s| of(Faction::Enemy).filter(|e| !self.is_apex(*e) && !self.in_sight(*e)).map(move |e| (s, e)))
            .min_by_key(|(s, e)| (self.pos(*s).distance(self.pos(*e)), self.unit(*s).id, self.unit(*e).id))?;
        let (from, at) = (self.pos(unit), self.pos(enemy));
        Some(FarSign {
            unit: self.unit(unit).id,
            direction: vision::direction(from, at)?,
            band: vision::far_band(from.distance(at))?,
        })
    }

    /// `FAR SIGN: Cog [3] senses a trace to the SW, 10-12 hexes away (not the Brassback)` (without a newline).
    /// The part in parentheses shows only while the apex lives. `None` when there is no far sign.
    pub fn far_sign_line(&self) -> Option<String> {
        let s = self.far_sign()?;
        let who = self.entity_by_id(s.unit).map(|u| self.label(u)).unwrap_or_default();
        let not = if self.apex_alive { format!(" (not the {})", self.apex_name()) } else { String::new() };
        Some(format!("FAR SIGN: {who} senses a trace to the {}, {} hexes away{not}", s.direction, s.band))
    }

    /// Ids of living units of the other faction at hex distance `1..=range` of `e`, sorted. For a
    /// squad unit only enemies in sight count.
    fn foes_in_range(&self, e: Entity, range: u32) -> Vec<u32> {
        let faction = self.unit(e).faction;
        let here = self.pos(e);
        let mut ids: Vec<u32> = self
            .units
            .iter()
            .filter(|t| self.unit(**t).faction != faction && in_reach(here.distance(self.pos(**t)), range))
            .filter(|t| faction != Faction::Squad || self.in_sight(**t))
            .map(|t| self.unit(*t).id)
            .collect();
        ids.sort_unstable();
        ids
    }

    /// Sorts units by id.
    fn by_id(&self, mut units: Vec<Entity>) -> Vec<Entity> {
        units.sort_by_key(|u| self.unit(*u).id);
        units
    }

    /// The living units of `e`'s side, other than `e`, that stand next to unit `t`, sorted by id.
    fn allies_next_to(&self, e: Entity, t: Entity) -> Vec<Entity> {
        let side = self.unit(e).faction;
        let at = self.pos(t);
        self.by_id(
            self.units
                .iter()
                .copied()
                .filter(|a| *a != e && *a != t && self.unit(*a).faction == side && self.pos(*a).distance(at) == 1)
                .collect(),
        )
    }

    /// The living enemies of `e`, sorted by id, that have another living unit of `e`'s side (not
    /// `e`) next to them, each with those units.
    fn flanked_foes(&self, e: Entity) -> Vec<(Entity, Vec<Entity>)> {
        let side = self.unit(e).faction;
        let foes = self.by_id(self.units.iter().copied().filter(|t| self.unit(*t).faction != side).collect());
        foes.into_iter()
            .filter_map(|t| {
                let allies = self.allies_next_to(e, t);
                (!allies.is_empty()).then_some((t, allies))
            })
            .collect()
    }

    /// The flanked targets of a flank by `e` onto `to`: the enemies next to `to` (by id) that
    /// another squad unit (not `e`) stands next to, each with those squad units (by id). The
    /// moving unit never counts, wherever it stands.
    fn flanked_targets(&self, e: Entity, to: Hex) -> Vec<(Entity, Vec<Entity>)> {
        self.flanked_foes(e).into_iter().filter(|(t, _)| self.pos(*t).distance(to) == 1).collect()
    }

    /// A hex a flank may pass through or end on: passable, not a ridge, and free of units.
    fn flank_open(&self, h: Hex) -> bool {
        self.map.is_passable(h) && !self.map.is_high(h) && self.unit_at(h).is_none()
    }

    /// The hex a flank by `e` onto `to` passes through: the first hex in `Hex::neighbors` order of
    /// `e`'s hex that is next to `to`, passable, not a ridge and free of units. `None` when there
    /// is no such hex (then the flank is not legal).
    fn flank_via(&self, e: Entity, to: Hex) -> Option<Hex> {
        self.pos(e).neighbors().into_iter().find(|n| n.distance(to) == 1 && self.flank_open(*n))
    }

    /// True when `e` may flank onto `to`, AP aside: `to` is exactly `FLANK_DISTANCE` hexes away,
    /// passable, not a ridge and free; it has a flanked target; and there is a via hex.
    fn flank_fits(&self, e: Entity, to: Hex) -> bool {
        self.pos(e).distance(to) == FLANK_DISTANCE
            && self.flank_open(to)
            && !self.flanked_targets(e, to).is_empty()
            && self.flank_via(e, to).is_some()
    }

    /// `Blightling a [4] (already next to it: Brask [2]) and Blightling b [5] (...)`.
    fn flank_targets_text(&self, e: Entity, to: Hex) -> String {
        let targets: Vec<String> = self
            .flanked_targets(e, to)
            .into_iter()
            .map(|(t, allies)| {
                let allies: Vec<String> = allies.into_iter().map(|a| self.label(a)).collect();
                format!("{} (already next to it: {})", self.label(t), allies.join(", "))
            })
            .collect();
        targets.join(" and ")
    }

    /// Legal actions of the active unit (squad or enemy), in this order: mutations (squad only, the
    /// open offer of the active unit, then the open offers of the other squad units by id), moves, climbs, mines
    /// (squad only), flanks (squad only), attacks (by target id), card plays (aim, brace, then jab,
    /// harpoon and patch, each by target id), `salvage` (squad only, on a wreck that is not salvaged),
    /// `extract` (squad only, on the landing zone), `end_turn`. Aim needs a target now and the AP for this hit
    /// (`aim_problem`). Moves, climbs and mines follow `Hex::neighbors` order. Squad attacks, jabs and
    /// harpoons need an enemy in sight. Flanks go through the flanked enemies by id and, for each, through its `Hex::neighbors` in order; each
    /// destination is listed once. Empty when the game is over.
    ///
    /// A move goes to an adjacent passable free hex, but onto a ridge only from another ridge.
    /// A climb goes from low ground onto an adjacent free ridge. A mine breaks an adjacent rock
    /// into scrub. A flank dashes exactly `FLANK_DISTANCE` hexes through a free hex (no rock, no
    /// ridge) onto a free hex (no rock, no ridge) next to an enemy that another squad unit already
    /// stands next to. An attack reaches enemies within the unit's range; a jab reaches adjacent
    /// enemies only.
    pub(crate) fn legal_actions_raw(&self) -> Vec<Action> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        let e = self.active_unit();
        let ap = self.vitals(e).ap;
        let here = self.pos(e);
        let high = self.map.is_high(here);
        let free = |n: Hex| self.map.is_passable(n) && self.unit_at(n).is_none();
        // Empty in the turn of an enemy.
        let mut out: Vec<Action> = Vec::new();
        for u in self.choosers() {
            let target = self.mutate_target(u);
            out.extend(self.offer(u).iter().map(|bonus| Action::Mutate { bonus: *bonus, target }));
        }
        if ap >= Action::MOVE_AP {
            for n in here.neighbors() {
                if free(n) && (high || !self.map.is_high(n)) {
                    out.push(Action::Move { to: n });
                }
            }
        }
        if ap >= Action::CLIMB_AP && !high {
            for n in here.neighbors() {
                if free(n) && self.map.is_high(n) {
                    out.push(Action::Climb { to: n });
                }
            }
        }
        // Only squad units mine, so enemies (and the AI) never get mine actions.
        if ap >= Action::MINE_AP && self.unit(e).faction == Faction::Squad {
            for n in here.neighbors() {
                if self.map.get(n) == Some(Terrain::Rock) {
                    out.push(Action::Mine { at: n });
                }
            }
        }
        // Only squad units flank, so enemies (and the AI) never get flank actions.
        if ap >= Action::FLANK_AP && self.unit(e).faction == Faction::Squad {
            let mut seen: Vec<Hex> = Vec::new();
            for (t, _) in self.flanked_foes(e) {
                for to in self.pos(t).neighbors() {
                    if !seen.contains(&to) && self.flank_fits(e, to) {
                        seen.push(to);
                        out.push(Action::Flank { to });
                    }
                }
            }
        }
        if ap >= Action::ATTACK_AP {
            let range = self.stats(e).range;
            out.extend(self.foes_in_range(e, range).into_iter().map(|target| Action::Attack { target }));
        }
        // Enemies have no deck, so they never get play actions.
        if let Some(deck) = self.deck(e) {
            for card in Card::ALL {
                if !deck.holds(card) || ap < card.ap_cost() {
                    continue;
                }
                let targets = match card {
                    Card::Aim => {
                        if !deck.aimed && self.aim_problem(e, ap).is_none() {
                            out.push(Action::Play { card, target: None });
                        }
                        continue;
                    }
                    Card::Brace => {
                        if !deck.braced {
                            out.push(Action::Play { card, target: None });
                        }
                        continue;
                    }
                    Card::Surge => {
                        out.push(Action::Play { card, target: None });
                        continue;
                    }
                    Card::Trap => {
                        out.extend(self.trap_hexes(e).into_iter().map(|at| Action::PlaceTrap { at }));
                        continue;
                    }
                    Card::Leap => {
                        out.extend(self.leap_hexes(e).into_iter().map(|to| Action::Leap { to }));
                        continue;
                    }
                    Card::Jab => self.foes_in_range(e, Self::JAB_RANGE),
                    Card::Harpoon => self.foes_in_range(e, HARPOON_RANGE),
                    Card::Patch => self.patch_targets(e),
                };
                out.extend(targets.into_iter().map(|t| Action::Play { card, target: Some(t) }));
            }
        }
        if ap >= Action::SALVAGE_AP && self.unit(e).faction == Faction::Squad && self.is_open_wreck(here) {
            out.push(Action::Salvage);
        }
        if ap >= Action::SEARCH_AP && self.unit(e).faction == Faction::Squad && self.is_open_cache(here) {
            out.push(Action::Search);
        }
        if ap >= Action::ABSORB_AP && self.unit(e).faction == Faction::Squad && self.is_full_pod(here) {
            out.push(Action::Absorb);
        }
        // Only squad units repair, so enemies and turned pilots never get it.
        if self.can_repair(e) {
            out.push(Action::Repair);
        }
        // Only squad units with the escape device, on any hex.
        if ap >= Action::ESCAPE_AP && self.has_escape(e) {
            out.push(Action::Escape);
        }
        // Only squad units extract, and only from the landing zone.
        if self.unit(e).faction == Faction::Squad && self.is_landing(here) {
            out.push(Action::Extract);
        }
        out.push(Action::EndTurn);
        out
    }

    /// `Attack Blightling a [4] at (-1, 3), distance 3, HP 12/12, 3 damage, 55% to hit (base 75, distance -20).`,
    /// without the `kill_warning`. Then the hit chance, the damage part of the text (`ActionInfo::damage`) and
    /// the `kill_warning` when the hit can kill.
    fn strike_description(
        &self,
        verb: &str,
        me: Entity,
        t: Entity,
        blow: Blow,
    ) -> (String, HitChance, String, Option<String>) {
        let hit = self.hit_chance(me, t);
        let (dmg, carapace) = self.blow_damage(me, t, blow);
        let damage = format!("{dmg} damage{carapace}");
        let text = format!(
            "{verb} {} at {}, distance {}, HP {}/{}, {damage}, {}.",
            self.label(t),
            self.pos(t),
            self.pos(me).distance(self.pos(t)),
            self.vitals(t).hp,
            self.stats(t).max_hp,
            hit.describe()
        );
        (text, hit, damage, self.kill_warning(me, t, dmg))
    }

    /// Why squad unit `me` with `ap` AP cannot use an Aim from its hex now. `None` when an attack, or a jab or harpoon in
    /// its hand, has a legal target and `ap` pays for the Aim and for this hit. The one rule for the legal actions, the
    /// reasons and the notes. It does not check that the unit holds an Aim or is aimed already.
    fn aim_problem(&self, me: Entity, ap: u32) -> Option<AimProblem> {
        let deck = self.deck(me)?;
        let cards = [(Card::Jab, Self::JAB_RANGE), (Card::Harpoon, HARPOON_RANGE)];
        // The hits of this unit with a target, the cheapest one first: the card (`None` = attack) and the AP with the Aim.
        let hit = cards
            .into_iter()
            .filter(|(card, _)| deck.hand.contains(card))
            .map(|(card, range)| (Some(card), cards::AIM_CARD_AP, range))
            .chain([(None, cards::AIM_ATTACK_AP, self.stats(me).range)])
            .find(|(_, _, range)| !self.foes_in_range(me, *range).is_empty());
        match hit {
            Some((_, needs, _)) if ap >= needs => None,
            Some((hit, needs, _)) => Some(AimProblem::FewAp { hit, needs }),
            None if ap < deck.aim_min_ap() => {
                Some(AimProblem::FewAp { hit: deck.aim_card(), needs: deck.aim_min_ap() })
            }
            None if self.enemy_in_sight() => Some(AimProblem::NoTarget),
            None => Some(AimProblem::NoEnemy),
        }
    }

    /// The warning of a legal `salvage` of `me` that gives cards of the kind `card`: the AP left after it cannot pay for
    /// one of them, and the end of this turn discards the hand (`hand_fate`, the rule of `end_turn`).
    fn salvage_warning(&self, me: Entity, card: Card) -> Option<String> {
        let after = self.vitals(me).ap.saturating_sub(Action::SALVAGE_AP);
        (after < card.ap_cost() && self.hand_fate(after) == HandFate::Discard).then(|| {
            let new = card_keys(&[card; SALVAGE_CARDS]);
            format!("[AP after the salvage: {after}; the end of this turn discards the new cards: {new}]")
        })
    }

    /// `[wakes Blightling f]` when a squad unit on `to` would wake a dormant or roaming enemy in
    /// sight (within `ALERT_RANGE`), with every such enemy by id. `None` otherwise. A dormant enemy
    /// out of sight is never named.
    fn wake_mark(&self, to: Hex) -> Option<String> {
        let names: Vec<String> = self
            .enemies_in_sight()
            .into_iter()
            .filter(|e| self.is_unaware(*e) && self.pos(*e).distance(to) <= Self::ALERT_RANGE)
            .map(|e| self.unit(e).name.clone())
            .collect();
        (!names.is_empty()).then(|| format!("[wakes {}]", names.join(", ")))
    }

    /// `[ends the turn: no extract in this turn]`: the warning of an action that uses the last AP of the active unit,
    /// which then stands on `end`. `None` when `end` is not on the landing zone, and when the turn stays open there
    /// (`stays_open_on`). `may_kill_apex`: a hit kills the apex, and then the turn stays open too.
    fn no_extract_warning(&self, end: Hex, may_kill_apex: bool) -> Option<String> {
        if !self.is_landing(end) || self.stays_open_on(end) {
            return None;
        }
        let unless = if may_kill_apex { format!(" if the {} survives", self.apex_name()) } else { String::new() };
        Some(format!("[ends the turn{unless}: no extract in this turn]"))
    }

    /// `no_extract_warning` for a legal action of the active unit. `None` also when AP are left after it, and for the
    /// actions that always end the turn (`end_turn`, `extract`, `escape`).
    fn last_ap_warning(&self, action: &Action) -> Option<String> {
        let me = self.active_unit();
        let here = self.pos(me);
        if self.vitals(me).ap > action.ap_cost() {
            return None;
        }
        let kills_apex = |target: u32, blow: Blow| {
            let apex = self.entity_by_id(target).filter(|t| self.is_apex(*t));
            apex.is_some_and(|t| self.blow_damage(me, t, blow).0 >= self.vitals(t).hp)
        };
        let (end, may_kill_apex) = match *action {
            Action::EndTurn | Action::Extract | Action::Escape => return None,
            // It gives AP.
            Action::Play { card: Card::Surge, .. } => return None,
            Action::Move { to } | Action::Climb { to } | Action::Flank { to } | Action::Leap { to } => (to, false),
            Action::Attack { target } => (here, kills_apex(target, Blow::attack(self.stats(me)))),
            Action::Play { card: Card::Jab, target: Some(t) } => (here, kills_apex(t, Blow::JAB)),
            Action::Play { card: Card::Harpoon, target: Some(t) } => (here, kills_apex(t, Blow::HARPOON)),
            _ => (here, false),
        };
        self.no_extract_warning(end, may_kill_apex)
    }

    /// The legal actions of the active unit with their texts. Each warning has one source: `description`
    /// contains `ActionInfo::warning` word for word.
    pub fn legal_actions(&self) -> Vec<ActionInfo> {
        let apex_name = self.apex_name();
        if self.outcome.is_some() {
            return Vec::new();
        }
        let me = self.active_unit();
        self.legal_actions_raw()
            .into_iter()
            .map(|a| {
                let (mut hit_chance, mut damage) = (None, None);
                // `mark` is a warning at the end of the description, `inner` a warning inside of it.
                let (mut mark, mut inner) = (None, None);
                let mut strike = |verb: &str, target: u32, blow: Blow| {
                    let t = self.entity_by_id(target).expect("the target of a legal action");
                    let (text, hit, dmg, kill) = self.strike_description(verb, me, t, blow);
                    (hit_chance, damage, mark) = (Some(hit.chance), Some(dmg), kill);
                    text
                };
                let mut description = match &a {
                    Action::Move { to } => {
                        let t = self.map.get(*to).expect("tile");
                        format!("Move to the adjacent hex {to} ({t:?}).")
                    }
                    Action::Climb { to } => format!(
                        "Climb onto the ridge at {to}: high ground, {HEIGHT_BONUS:+} to hit units below, \
                         -{HEIGHT_BONUS} for units below to hit this unit."
                    ),
                    Action::Mine { at } => format!(
                        "Mine the rock at {at}: it becomes scrub (passable, cover {COVER_SCRUB} for a unit on it), \
                         {:+} squad mineral.",
                        Self::MINERALS_PER_ROCK
                    ),
                    Action::Flank { to } => format!(
                        "Flank: dash {FLANK_DISTANCE} hexes via {} to {to} and end next to {}. Squad attacks on a \
                         flanked enemy get flank {FLANK_BONUS:+}.",
                        self.flank_via(me, *to).expect("a legal flank has a via hex"),
                        self.flank_targets_text(me, *to)
                    ),
                    Action::Attack { target } => strike("Attack", *target, Blow::attack(self.stats(me))),
                    Action::Play { card: Card::Jab, target: Some(target) } => strike("Jab", *target, Blow::JAB),
                    Action::Play { card: Card::Harpoon, target: Some(target) } => {
                        strike("Harpoon", *target, Blow::HARPOON)
                    }
                    Action::Play { card: Card::Patch, target: Some(target) } => {
                        let t = self.entity_by_id(*target).expect("patch target");
                        format!(
                            "Patch {}: {:+} HP (HP {}/{} now).",
                            self.label(t),
                            self.patch_gain(t),
                            self.vitals(t).hp,
                            self.stats(t).max_hp
                        )
                    }
                    Action::Salvage => {
                        let content = self.wreck_at(self.pos(me)).expect("a legal salvage has a wreck").content;
                        mark = self.salvage_warning(me, content);
                        let hand = self.deck(me).map(|d| d.hand.as_slice()).unwrap_or_default();
                        inner = (!hand.is_empty()).then(|| format!("discard the hand ({})", card_keys(hand)));
                        let old = inner.as_ref().map(|text| format!("{text}, then ")).unwrap_or_default();
                        format!(
                            "Salvage the wreck: {old}take {} into the hand. The new cards stay in the deck of this unit \
                             for the run. {:+} squad minerals.",
                            card_keys(&[content; SALVAGE_CARDS]),
                            gear::SALVAGE_MINERALS
                        )
                    }
                    Action::Search => {
                        let name = &self.unit(me).name;
                        // At full HP the text says nothing about HP.
                        let heal = |start: &str| match self.search_gain(me) {
                            0 => String::new(),
                            n => format!("{start} and {n:+} HP (HP {}/{} now)", self.vitals(me).hp, self.stats(me).max_hp),
                        };
                        match self.cache_at(self.pos(me)).expect("a legal search has a cache").content {
                            content @ CacheContent::Item(item) => format!(
                                "Search the supply cache: {name} gets the {content} ('play {item}'){}. Items are not in the \
                                 hand: they do not count for the hand limit, and no rule discards them. Only {name} can use \
                                 them, in this run.",
                                heal("")
                            ),
                            CacheContent::Perk(perk) => format!(
                                "Search the supply cache: {name} gets the perk {perk} ({}) for this run{}.",
                                perk.effect(),
                                heal(",")
                            ),
                        }
                    }
                    Action::Absorb => {
                        mark = self.mutation_warning(me, POD_MUTATION, "this pod");
                        let name = &self.unit(me).name;
                        let now = self.mutation(me).unwrap_or(0);
                        format!(
                            "Absorb the blight pod: {name} gets {POD_MUTATION:+} mutation for this expedition ({now} -> {}). \
                             This gives power and costs time: {name} turns into an enemy earlier. {POD_BIO:+} squad bio \
                             material.",
                            now + POD_MUTATION
                        )
                    }
                    Action::Repair => format!(
                        "Repair {}: restore {} HP ({} -> {}); max HP {}.",
                        self.label(me),
                        self.repair_gain(me),
                        self.vitals(me).hp,
                        self.vitals(me).hp + self.repair_gain(me),
                        self.stats(me).max_hp
                    ),
                    Action::Play { card, .. } => card.rules_text(),
                    Action::PlaceTrap { at } => format!(
                        "Place a steam trap at {at}: the first enemy that completes a move to this hex or next to it \
                         takes {TRAP_DAMAGE} damage (also under a carapace) and its turn ends."
                    ),
                    Action::Leap { to } => {
                        let t = self.map.get(*to).expect("tile");
                        format!(
                            "Leap to the hex {to} ({t:?}), {LEAP_DISTANCE} hexes away. The hex between does not matter."
                        )
                    }
                    Action::Mutate { bonus, target } => {
                        let other = target.and_then(|id| self.entity_by_id(id));
                        let whom = other.map(|u| format!(" for {}", self.label(u))).unwrap_or_default();
                        let effect = self.bonus_effect_now(other.unwrap_or(me), *bonus);
                        format!("Choose the bonus {}{whom}: {effect}.", bonus.name())
                    }
                    Action::Extract => {
                        let name = &self.unit(me).name;
                        let (state, result) =
                            if self.apex_alive { ("alive", "RETREAT (not a win)") } else { ("dead", "VICTORY") };
                        format!(
                            "Extract {name} at the landing zone: {name} leaves the map for good and the next unit acts. \
                             When no squad unit is left on the map, the run ends: VICTORY if the {apex_name} is dead, \
                             otherwise RETREAT. The {apex_name} is {state} ({result} if the run ended now)."
                        )
                    }
                    Action::Escape => {
                        let cost = "the device is used; an escape carries no materials and does not count for VICTORY";
                        inner = Some(cost.to_string());
                        format!("{} leaves the map; {cost}. It works on any hex.", self.unit(me).name)
                    }
                    Action::EndTurn => {
                        let hand = self.deck(me).map(|d| d.hand.as_slice()).unwrap_or_default();
                        let mut notes = Vec::new();
                        if let ap @ 1.. = self.vitals(me).ap {
                            notes.push(format!("{ap} AP unused, lost"));
                        }
                        // Cards that the unit keeps are no loss, so they are not in the warning.
                        let mut kept = None;
                        if !hand.is_empty() {
                            match self.hand_fate(self.vitals(me).ap) {
                                HandFate::Discard => {
                                    notes.push(format!("unplayed cards discarded: {}", card_keys(hand)));
                                }
                                fate => {
                                    kept = Some(format!("{}, unplayed cards kept: {}", fate.reason(), card_keys(hand)));
                                }
                            }
                        }
                        inner = (!notes.is_empty()).then(|| notes.join("; "));
                        notes.extend(kept);
                        if notes.is_empty() {
                            "End the turn of the active unit.".to_string()
                        } else {
                            format!("End the turn of the active unit ({}).", notes.join("; "))
                        }
                    }
                    // Never in the legal list (see `act`).
                    Action::Go { .. } | Action::March { .. } => GO_RULE.to_string(),
                };
                // Moves into the alert range of a dormant enemy in sight say so (go never: its
                // result already names the enemy that woke).
                if let Action::Move { to } | Action::Climb { to } | Action::Flank { to } | Action::Leap { to } = &a {
                    mark = self.wake_mark(*to);
                }
                // The last part of the text. Another mark stands directly before it.
                if let Some(end) = self.last_ap_warning(&a) {
                    mark = Some(mark.map_or(end.clone(), |mark| format!("{mark} {end}")));
                }
                if let Some(mark) = &mark {
                    description += &format!(" {mark}");
                }
                let warning = mark.or(inner);
                ActionInfo { action: a.to_string(), ap_cost: a.ap_cost(), description, hit_chance, damage, warning }
            })
            .collect()
    }

    /// Warnings for the LEGAL ACTIONS text of the active squad unit, one line each (no newline).
    /// Empty when the game is over, for enemies, and when no awake enemy is in sight.
    ///
    /// - `HAND NOTE: at end of turn these cards would be discarded (Blightling c [6] is awake, 4 hexes away): aim, jab
    ///   (jab needs an adjacent enemy)`: when its turn would end now with the hand discarded (see `HandFate`). Names
    ///   the nearest awake enemy in sight. Lists the whole hand; the parentheses after it name cards that cannot be played now, and why. A second pair of
    ///   parentheses says that the cards are kept with fewer AP left, when that is true this turn.
    /// - `NOTE: 1 AP left; an attack costs 2. Cards that cost 1 AP: jab, aim.`: when it has AP left,
    ///   but fewer than `Action::ATTACK_AP`. The cards are the different cards in its hand that its
    ///   AP can pay, by their real cost. When the hand would be kept, the line says so.
    /// - `NOTE: no repair: Brassback [10] is awake, 4 hexes away.`: when it has lost HP and has the AP for a
    ///   `repair`, and only an awake enemy in sight stops it. Names the nearest one, as the HAND NOTE does.
    pub fn action_notes(&self) -> Vec<String> {
        if self.outcome.is_some() || !self.awake_enemy_in_sight() {
            return Vec::new();
        }
        let me = self.active_unit();
        let Some(deck) = self.deck(me) else {
            return Vec::new();
        };
        let ap = self.vitals(me).ap;
        let mut notes = Vec::new();
        let fate = self.hand_fate(ap);
        if !deck.hand.is_empty() && fate == HandFate::Discard {
            let mut why: Vec<String> = Vec::new();
            for card in Card::ALL.into_iter().filter(|c| deck.hand.contains(c)) {
                let problem = match card {
                    Card::Jab if self.foes_in_range(me, Self::JAB_RANGE).is_empty() => {
                        Some("jab needs an adjacent enemy".to_string())
                    }
                    Card::Harpoon if self.foes_in_range(me, HARPOON_RANGE).is_empty() => {
                        Some(format!("harpoon needs an enemy within {HARPOON_RANGE} hexes"))
                    }
                    Card::Patch if self.patch_targets(me).is_empty() => {
                        Some("patch needs this unit or an adjacent squad unit with less than max HP".to_string())
                    }
                    Card::Leap if self.leap_hexes(me).is_empty() => {
                        Some(format!("leap needs a free seen hex exactly {LEAP_DISTANCE} hexes away"))
                    }
                    Card::Aim if deck.aimed => Some("aim is already active".to_string()),
                    Card::Aim => self.aim_problem(me, ap).map(|problem| match problem {
                        AimProblem::FewAp { hit: Some(hit), needs } => format!("aim and a {hit} need {needs} AP"),
                        AimProblem::FewAp { hit: None, needs } => format!("aim and an attack need {needs} AP"),
                        AimProblem::NoTarget | AimProblem::NoEnemy => "aim needs a target in range now".to_string(),
                    }),
                    Card::Brace if deck.braced => Some("brace is already active".to_string()),
                    _ if ap < card.ap_cost() => Some(format!("{card} costs {} AP", card.ap_cost())),
                    _ => None,
                };
                why.extend(problem);
            }
            let why = if why.is_empty() { String::new() } else { format!(" ({})", why.join("; ")) };
            // The note is for the AP left now; with too few AP for an attack the hand may be kept.
            let keep = if self.hand_fate(Action::ATTACK_AP - 1) == HandFate::Discard {
                String::new()
            } else {
                format!(
                    " (with fewer than {} AP left, the cards are kept when no awake enemy in sight was within \
                     {DISCARD_RANGE} hexes at the start of the turn)",
                    Action::ATTACK_AP
                )
            };
            notes.push(format!(
                "HAND NOTE: at end of turn these cards would be discarded{}: {}{why}{keep}",
                self.discard_reason(me),
                card_keys(&deck.hand)
            ));
        }
        if (1..Action::ATTACK_AP).contains(&ap) {
            let mut line = format!("NOTE: {ap} AP left; an attack costs {}.", Action::ATTACK_AP);
            let mut by_cost: std::collections::BTreeMap<u32, Vec<&str>> = std::collections::BTreeMap::new();
            // Aim is left out: it is not legal with so few AP.
            let min_ap = |c: &Card| match c {
                Card::Aim => deck.aim_min_ap(),
                _ => c.ap_cost(),
            };
            for card in deck.hand.iter().filter(|c| ap >= min_ap(c)) {
                let keys = by_cost.entry(card.ap_cost()).or_default();
                if card.ap_cost() <= ap && !keys.contains(&card.key()) {
                    keys.push(card.key());
                }
            }
            by_cost.retain(|_, keys| !keys.is_empty());
            if by_cost.is_empty() {
                line += &format!(" No card in hand works with {ap} AP.");
            }
            for (cost, keys) in by_cost {
                line += &format!(" Cards that cost {cost} AP: {}.", keys.join(", "));
            }
            for ItemUses { item, .. } in deck.item_uses() {
                if item != Card::Trap || !self.trap_hexes(me).is_empty() {
                    line += &format!(" The one-use item {item} costs {} AP.", item.ap_cost());
                }
            }
            if fate != HandFate::Discard && !deck.hand.is_empty() {
                line += &format!(" Ending the turn now keeps the hand ({}).", fate.reason());
            }
            notes.push(line);
        }
        if self.unit(me).faction == Faction::Squad
            && ap >= REPAIR_AP
            && self.repair_gain(me) > 0
            && let Some((d, x)) = self.nearest_awake_enemy(me).filter(|(d, _)| *d <= DISCARD_RANGE)
        {
            notes.push(format!("NOTE: no repair: {}.", self.awake_text(d, x)));
        }
        notes
    }

    /// The squad units on the map in the order of their next turns: the active unit, the units
    /// after it in this round, then the units before it (next round).
    fn squad_in_turn_order(&self) -> Vec<Entity> {
        let n = self.order.len();
        (0..n)
            .map(|i| self.order[(self.active + i) % n])
            .filter(|e| self.unit(*e).faction == Faction::Squad)
            .collect()
    }

    /// The RETURN line for the LEGAL ACTIONS text, after the death of the apex while squad units
    /// are still on the map: `RETURN: nearest landing hex (1, -1); send one call: go 1 -1; extract;
    /// go 0 2; go -1 1 (one go for each unit, in turn order: Ada, Cog, Brask)`. Each squad unit, in the order of its next turn, gets the nearest
    /// free landing hex that no unit before it got (fewest `go` steps over known hexes, else hex
    /// distance; tie: lowest hex). A unit already on the landing zone gets `extract`. A unit that
    /// reaches its hex this turn (also with its last AP) gets `go q r; extract`, so the next `go` runs
    /// for the next unit; otherwise its `go` uses all AP and its turn ends by itself. A batch stops
    /// before an `extract` after such a turn, so the call then ends there, without the next units.
    /// The first hex is the one of the active unit. `None` while the apex is alive, when the game is
    /// over or for an enemy turn.
    pub fn return_hint(&self) -> Option<String> {
        if self.outcome.is_some() || self.apex_alive {
            return None;
        }
        let active = self.active_unit();
        if self.unit(active).faction != Faction::Squad {
            return None;
        }
        let mut taken: Vec<Hex> = Vec::new();
        let mut parts: Vec<String> = Vec::new();
        let mut names: Vec<String> = Vec::new();
        let mut first: Option<Hex> = None;
        let mut turn_ended_by_go = false;
        for e in self.squad_in_turn_order() {
            let here = self.pos(e);
            let ap = if e == active { self.vitals(e).ap } else { self.stats(e).max_ap };
            let (target, steps) = if self.is_landing(here) {
                (here, Some(0))
            } else {
                let reach = self.go_search(e);
                let free = |h: &&Hex| !taken.contains(h) && self.unit_at(**h).filter(|u| self.in_sight(*u)).is_none();
                let by_steps = self
                    .landing
                    .iter()
                    .filter(free)
                    .filter_map(|h| reach.get(h).map(|(s, _)| (*s, *h)))
                    .min()
                    .map(|(s, h)| (h, Some(s)));
                let by_distance = || {
                    self.landing.iter().filter(free).min_by_key(|h| (h.distance(here), **h)).map(|h| (*h, None))
                };
                match by_steps.or_else(by_distance) {
                    Some(t) => t,
                    None => continue,
                }
            };
            if turn_ended_by_go && steps == Some(0) {
                break;
            }
            turn_ended_by_go = steps.is_none_or(|s| s > ap);
            taken.push(target);
            first.get_or_insert(target);
            names.push(self.unit(e).name.clone());
            match steps {
                Some(0) => parts.push("extract".to_string()),
                Some(s) if s <= ap => parts.push(format!("go {} {}; extract", target.q, target.r)),
                _ => parts.push(format!("go {} {}", target.q, target.r)),
            }
        }
        let first = first?;
        Some(format!(
            "RETURN: nearest landing hex {first}; send one call: {} (one go for each unit, in turn order: {})",
            parts.join("; "),
            names.join(", ")
        ))
    }

    /// Does one action for the active squad unit. When an action other than `end_turn` leaves the
    /// unit with 0 AP and the game is not over, its turn ends automatically, exactly like a manual
    /// `end_turn` (same events, unplayed cards discarded). Exception: a unit that came to the landing
    /// zone (`may_extract_at_zero_ap`) stays active, so it can still `extract`. If the turn passes to
    /// enemies, their turns run automatically until a squad unit is active or the game is over.
    /// Returns the action's own short result text (never the automatic end-turn text); everything that
    /// happened is in `events`, and the visible effects are in `cues`.
    pub fn act(&mut self, action: &Action) -> Result<String, String> {
        self.clear_cues();
        if let Some(outcome) = self.outcome {
            return Err(format!("The game is over: {outcome}."));
        }
        // `go` and `march` are never listed (they would make the list too long): `go` is legal when it has a path.
        let legal = match action {
            Action::Go { to } => self.go_path(*to).is_ok(),
            Action::March { to } => self.march_problems(*to).is_empty(),
            _ => self.legal_actions_raw().contains(&self.own_form(action)),
        };
        if !legal {
            let reason = self.illegal_reason(action);
            return Err(format!("'{action}' is not a legal action now: {reason}. Call the actions tool for the list."));
        }
        Ok(match action {
            Action::March { to } => self.march(*to),
            _ => self.perform(action),
        })
    }

    /// The part of `act` after the checks, for a legal `action` other than `march`: the action, the automatic end of
    /// the turn at 0 AP and the enemy turns. A `march` uses it for each of its steps and turn ends.
    fn perform(&mut self, action: &Action) -> String {
        let msg = self.apply(action);
        // A squad unit cannot die in its own turn (only enemies trigger traps), so the active unit is still
        // the unit that acted (an extraction or an escape already passed the turn on).
        if !matches!(action, Action::EndTurn | Action::Extract | Action::Escape)
            && self.outcome.is_none()
            && self.vitals(self.active_unit()).ap == 0
            && !self.may_extract_at_zero_ap()
        {
            self.end_turn();
        }
        self.run_enemy_turns();
        msg
    }

    /// True when the turn of the active squad unit does not end by itself at 0 AP: the unit stands on
    /// a landing hex, and it started this turn outside the landing zone or the apex is dead.
    fn may_extract_at_zero_ap(&self) -> bool {
        self.stays_open_on(self.pos(self.active_unit()))
    }

    /// `may_extract_at_zero_ap` for the active unit on hex `h`.
    fn stays_open_on(&self, h: Hex) -> bool {
        self.is_landing(h) && (self.turn_started_off_landing || !self.apex_alive)
    }

    /// `OPEN TURN: Ada has 0 AP on a landing-zone hex. The turn stays open for 'extract'. ...` while the
    /// turn of the active squad unit is open at 0 AP (`may_extract_at_zero_ap`). Else `None`.
    pub fn open_turn_note(&self) -> Option<String> {
        if self.outcome.is_some() {
            return None;
        }
        let e = self.active_unit();
        if self.unit(e).faction != Faction::Squad || self.vitals(e).ap > 0 || !self.may_extract_at_zero_ap() {
            return None;
        }
        let name = &self.unit(e).name;
        Some(format!(
            "OPEN TURN: {name} has 0 AP on a landing-zone hex. The turn stays open for 'extract'. Use 'extract' or \
             'end_turn'."
        ))
    }

    /// What the squad can see now that decides whether a batch of actions goes on
    /// (`batch_stop_reason`). Holds only what players see.
    pub fn batch_watch(&self) -> BatchWatch {
        let enemies = self.enemies_in_sight();
        let ids = |dormant: bool| -> Vec<u32> {
            enemies.iter().filter(|e| self.is_unaware(**e) == dormant).map(|e| self.unit(*e).id).collect()
        };
        let squad = self.by_id(self.units.iter().copied().filter(|e| self.unit(*e).faction == Faction::Squad).collect());
        BatchWatch {
            awake_in_sight: ids(false),
            dormant_in_sight: ids(true),
            squad_hp: squad.iter().map(|e| (self.unit(*e).id, self.unit(*e).name.clone(), self.vitals(*e).hp)).collect(),
            squad_levels: squad
                .iter()
                .map(|e| (self.unit(*e).id, self.world.get::<Mutation>(*e).map_or(0, |m| m.level)))
                .collect(),
            kills: self.kills,
            apex_hunting: self.apex_state() == ApexState::Hunting,
        }
    }

    /// Why a batch of actions stops after the actions since `before` (`batch_watch`): the game is
    /// over, an enemy in sight woke, the apex started to hunt (in sight or not), an awake enemy or the
    /// apex (roaming or not) came into sight, a squad unit lost HP, died or turned, an enemy died,
    /// or a squad unit reached a new mutation level. `None` when the batch goes on (a missed attack
    /// alone does not stop it).
    /// Never tells about a hidden enemy, except that the apex hunts (this is always logged).
    pub fn batch_stop_reason(&self, before: &BatchWatch) -> Option<String> {
        let why = self.watch_reasons(before);
        (!why.is_empty()).then(|| why.join("; "))
    }

    /// The single reasons of `batch_stop_reason`.
    fn watch_reasons(&self, before: &BatchWatch) -> Vec<String> {
        let apex_name = self.apex_name();
        let now = self.batch_watch();
        let mut why: Vec<String> = Vec::new();
        if let Some(outcome) = self.outcome {
            why.push(format!("the game is over ({outcome})"));
        }
        let name = |id: u32| self.entity_by_id(id).map(|e| self.label(e)).unwrap_or_default();
        let new_awake: Vec<u32> = now.awake_in_sight.iter().copied().filter(|id| !before.awake_in_sight.contains(id)).collect();
        let was_squad = |id: u32| before.squad_hp.iter().any(|(x, _, _)| *x == id);
        let came: Vec<u32> = new_awake
            .into_iter()
            .filter(|id| *id != APEX_ID && !before.dormant_in_sight.contains(id) && !was_squad(*id))
            .collect();
        let apex_seen = |w: &BatchWatch| w.awake_in_sight.contains(&APEX_ID) || w.dormant_in_sight.contains(&APEX_ID);
        // A dormant enemy the squad saw that is awake now, in sight or not (a step can take it
        // out of sight).
        let woke: Vec<u32> = before
            .dormant_in_sight
            .iter()
            .copied()
            .filter(|id| self.entity_by_id(*id).is_some_and(|e| !self.is_unaware(e)))
            .collect();
        if now.apex_hunting && !before.apex_hunting && !woke.contains(&APEX_ID) {
            why.push(format!("the {apex_name} starts hunting"));
        }
        if !woke.is_empty() {
            why.push(format!("enemy woke: {}", woke.into_iter().map(name).collect::<Vec<_>>().join(", ")));
        }
        if !came.is_empty() {
            why.push(format!("awake enemy came into sight: {}", came.into_iter().map(name).collect::<Vec<_>>().join(", ")));
        }
        if apex_seen(&now) && !apex_seen(before) {
            why.push(format!("the {apex_name} came into sight"));
        }
        let left_now: Vec<u32> = self.extracted.iter().chain(&self.escaped).map(|(id, _)| *id).collect();
        for (id, unit, hp) in &before.squad_hp {
            match now.squad_hp.iter().find(|(x, _, _)| x == id) {
                Some((_, _, now_hp)) if now_hp < hp => why.push(format!("{unit} lost HP ({hp} -> {now_hp})")),
                None if left_now.contains(id) => {}
                // Still on the map: a turned pilot is no longer a squad unit.
                None if self.entity_by_id(*id).is_some() => why.push(format!("{unit} turned into an enemy")),
                None => why.push(format!("{unit} died")),
                _ => {}
            }
        }
        if now.kills > before.kills {
            why.push("an enemy died".to_string());
        }
        for (id, level) in &now.squad_levels {
            if before.squad_levels.iter().any(|(x, old)| x == id && old < level) {
                why.push(format!("{} reached mutation level {level}", name(*id)));
            }
        }
        why
    }

    /// Does a legal action for the active unit and logs it, then updates the fog and wakes
    /// enemies near the squad (`refresh`).
    fn apply(&mut self, action: &Action) -> String {
        let msg = self.apply_action(action);
        self.refresh();
        msg
    }

    /// Logs a step of unit `e` from `from`: squad steps always, enemy steps only when the start or
    /// the end hex is in sight.
    fn log_step(&mut self, e: Entity, from: Hex, msg: &str) {
        let shown = self.unit(e).faction == Faction::Squad || self.fog.is_visible(from) || self.in_sight(e);
        if shown {
            self.log(msg);
        }
        self.cue_step(e, from);
    }

    /// The cue of a step of unit `e` from `from` to its hex, with the rule of `log_step`.
    fn cue_step(&mut self, e: Entity, from: Hex) {
        let squad = self.unit(e).faction == Faction::Squad;
        let from = (squad || self.fog.is_visible(from)).then_some(from);
        let to = self.seen_pos(e);
        if from.is_some() || to.is_some() {
            self.cue(Cue::Step { unit: self.cue_unit(e), from, to });
        }
    }

    fn apply_action(&mut self, action: &Action) -> String {
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        match *action {
            Action::Move { to } => {
                let from = self.pos(e);
                self.world.get_mut::<Pos>(e).expect("pos").0 = to;
                let ap = self.spend_ap(e, action.ap_cost());
                let msg = format!("{name} moves to {to}. AP left: {ap}.");
                self.log_step(e, from, &msg);
                self.leave_track(e, from);
                self.snap_trap(e);
                msg
            }
            Action::Climb { to } => {
                let from = self.pos(e);
                self.world.get_mut::<Pos>(e).expect("pos").0 = to;
                let ap = self.spend_ap(e, action.ap_cost());
                let msg = format!("{name} climbs onto the ridge at {to}. AP left: {ap}.");
                self.log_step(e, from, &msg);
                self.leave_track(e, from);
                self.snap_trap(e);
                msg
            }
            Action::Mine { at } => {
                // No roll: mining always works and uses no rng.
                self.map.set(at, Terrain::Scrub);
                self.materials.minerals += Self::MINERALS_PER_ROCK;
                let ap = self.spend_ap(e, action.ap_cost());
                let msg = format!(
                    "{name} mines the rock at {at}: it breaks into scrub (passable, cover {COVER_SCRUB}). \
                     Squad minerals: {}. AP left: {ap}.",
                    self.materials.minerals
                );
                self.log(msg.clone());
                msg
            }
            Action::Flank { to } => {
                // No roll: a flank always works and uses no rng. The via hex depends on the start
                // hex, so it is found before the unit moves.
                let via = self.flank_via(e, to).expect("a legal flank has a via hex");
                let targets: Vec<String> = self.flanked_targets(e, to).into_iter().map(|(t, _)| self.label(t)).collect();
                let here = self.pos(e);
                for (from, to) in [(here, via), (via, to)] {
                    self.world.get_mut::<Pos>(e).expect("pos").0 = to;
                    self.cue_step(e, from);
                }
                let ap = self.spend_ap(e, action.ap_cost());
                let msg = format!("{name} flanks {}: dashes via {via} to {to}. AP left: {ap}.", targets.join(" and "));
                self.log(msg.clone());
                msg
            }
            Action::Attack { target } => {
                let t = self.entity_by_id(target).expect("attack target");
                self.strike(e, t, "attacks", Blow::attack(self.stats(e)), action.ap_cost())
            }
            Action::Play { card, target } => {
                let used = self.deck_mut(e).use_up(card);
                debug_assert!(used, "{name} played {card} without the card or the item");
                match card {
                    Card::Jab => {
                        let t = self.entity_by_id(target.expect("jab target")).expect("jab target");
                        self.strike(e, t, "jabs", Blow::JAB, card.ap_cost())
                    }
                    Card::Harpoon => {
                        let t = self.entity_by_id(target.expect("harpoon target")).expect("harpoon target");
                        self.strike(e, t, "harpoons", Blow::HARPOON, card.ap_cost())
                    }
                    Card::Patch => {
                        let t = self.entity_by_id(target.expect("patch target")).expect("patch target");
                        let gain = self.patch_gain(t);
                        self.world.get_mut::<Vitals>(t).expect("vitals").hp += gain;
                        let ap = self.spend_ap(e, card.ap_cost());
                        let msg = format!(
                            "{name} plays Patch on {}: {gain:+} HP. {} HP {}/{}. AP left: {ap}.",
                            self.label(t),
                            self.unit(t).name,
                            self.vitals(t).hp,
                            self.stats(t).max_hp
                        );
                        self.log(msg.clone());
                        msg
                    }
                    Card::Aim => {
                        self.deck_mut(e).aimed = true;
                        let ap = self.spend_ap(e, card.ap_cost());
                        let msg = format!(
                            "{name} plays Aim: {AIM_BONUS:+} to hit on the next attack, jab or harpoon of {name} this turn. AP left: {ap}."
                        );
                        self.log(msg.clone());
                        msg
                    }
                    Card::Surge => {
                        let ap = self.spend_ap(e, card.ap_cost()) + SURGE_AP;
                        self.world.get_mut::<Vitals>(e).expect("vitals").ap = ap;
                        let msg = format!("{name} plays Surge: {} in this turn. AP left: {ap}.", cards::surge_text());
                        self.log(msg.clone());
                        msg
                    }
                    Card::Trap | Card::Leap => unreachable!("{card} has its own action"),
                    Card::Brace => {
                        self.deck_mut(e).braced = true;
                        let ap = self.spend_ap(e, card.ap_cost());
                        let msg = format!(
                            "{name} plays Brace: attacks on {name} get {BRACE_MODIFIER:+} to hit until {name}'s next turn. AP left: {ap}."
                        );
                        self.log(msg.clone());
                        msg
                    }
                }
            }
            Action::PlaceTrap { at } => self.place_trap(at),
            Action::Leap { to } => {
                // No roll, and nothing on the way counts. `apply` updates the fog and wakes enemies, as for a move.
                let used = self.deck_mut(e).use_up(Card::Leap);
                debug_assert!(used, "{name} leaped without the card");
                let from = self.pos(e);
                self.world.get_mut::<Pos>(e).expect("pos").0 = to;
                self.cue_step(e, from);
                let ap = self.spend_ap(e, action.ap_cost());
                let msg = format!("{name} leaps to {to}. AP left: {ap}.");
                self.log(msg.clone());
                msg
            }
            Action::Salvage => self.salvage(),
            Action::Search => self.search(),
            Action::Absorb => self.absorb(),
            Action::Repair => self.repair(),
            Action::Mutate { bonus, target } => {
                let unit = target.map_or(e, |id| self.entity_by_id(id).expect("the unit of a legal mutate"));
                self.mutate(unit, bonus)
            }
            Action::Extract => self.extract(),
            Action::Escape => self.escape(),
            Action::EndTurn => self.end_turn(),
            Action::Go { to } => self.go(to),
            Action::March { .. } => unreachable!("a march does its own moves and turn ends (`Game::march`)"),
        }
    }

    /// An attack, jab or harpoon by `e` on `t` with `blow` (less damage on a unit with Scale Plates
    /// and on the apex, see `blow_damage`) that costs `cost` AP, hit or miss.
    /// Uses up an Aim of `e`. Logs and returns the event, for example
    /// `Ada jabs Blightling a [4]: 75% to hit (base 75), roll 42, HIT for 1 damage. Blightling a HP 11/12. AP left: 0.`
    fn strike(&mut self, e: Entity, t: Entity, verb: &str, blow: Blow, cost: u32) -> String {
        let name = self.unit(e).name.clone();
        let hit = self.hit_chance(e, t);
        let (dmg, carapace) = self.blow_damage(e, t, blow);
        if let Some(mut deck) = self.world.get_mut::<Deck>(e) {
            deck.aimed = false;
        }
        let ap = self.spend_ap(e, cost);
        let roll = self.roll_percent();
        let target_name = self.unit(t).name.clone();
        let head = format!("{name} {verb} {}: {}, roll {roll}", self.label(t), hit.describe());
        if roll >= hit.chance {
            let msg = format!("{head}, MISS. AP left: {ap}.");
            self.log(msg.clone());
            self.cue_attack(e, t, None);
            return msg;
        }
        let hp = self.damage(t, dmg);
        let max_hp = self.stats(t).max_hp;
        let msg = format!("{head}, HIT for {dmg} damage{carapace}. {target_name} HP {hp}/{max_hp}. AP left: {ap}.");
        self.log(msg.clone());
        self.cue_attack(e, t, Some(dmg));
        if hp == 0 {
            self.destroy(t, Some(e));
        } else {
            // Damage wakes a dormant or roaming enemy.
            self.wake(t, "is hit");
        }
        msg
    }

    /// The cue of an attack of `e` on `t`, after its damage. `None` is a miss.
    fn cue_attack(&mut self, e: Entity, t: Entity, damage: Option<u32>) {
        if let Some(at) = self.seen_pos(t) {
            let (attacker, from) = (self.unit(e).id, self.seen_pos(e));
            self.cue(Cue::Attack { attacker, from, target: self.cue_unit(t), at, damage });
        }
    }

    /// The damage of a hit of the basic attack of `enemy` on `target` (after Scale Plates).
    fn threat_damage(&self, enemy: Entity, target: Entity) -> u32 {
        self.damage_on(enemy, target, self.stats(enemy).damage)
    }

    /// True when one hit of the basic attack of `enemy` takes all HP of `target`.
    fn is_lethal(&self, enemy: Entity, target: Entity) -> bool {
        self.threat_damage(enemy, target) >= self.vitals(target).hp
    }

    /// The attack of each enemy in sight on its next turn if no unit moves first, in `units` order
    /// (by id). The step and the target come from `ai::plan_attack` with the enemy's full AP, the
    /// same rule the enemy turn uses; hit chances use the current state (statuses such as brace
    /// included) from the attack hex. A dormant enemy has no plan. An enemy that triggers a trap before its
    /// first attack has only the trap (`ai::trap_stop`). Enemies out of sight are left out. Empty when the
    /// game is over.
    fn threats(&self) -> Vec<Threat> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        self.units
            .iter()
            .copied()
            .filter(|e| self.unit(*e).faction == Faction::Enemy && self.in_sight(*e))
            .map(|enemy| {
                let trap = if self.is_unaware(enemy) { None } else { ai::trap_stop(self, enemy) };
                if self.is_unaware(enemy) || trap.is_some() {
                    return Threat { enemy, move_to: None, target: None, in_range: Vec::new(), trap };
                }
                let plan = ai::plan_attack(self, enemy, self.stats(enemy).max_ap);
                let move_to = plan.as_ref().and_then(|p| p.move_to);
                let from = move_to.unwrap_or_else(|| self.pos(enemy));
                let range = self.stats(enemy).range;
                let squad_in_range = self.by_id(
                    self.units
                        .iter()
                        .copied()
                        .filter(|u| self.unit(*u).faction == Faction::Squad && in_reach(self.pos(*u).distance(from), range))
                        .collect(),
                );
                let in_range = squad_in_range.into_iter().map(|u| (u, self.hit_chance_from(enemy, from, u))).collect();
                Threat { enemy, move_to, target: plan.map(|p| p.target), in_range, trap }
            })
            .collect()
    }

    /// The THREATS section of the text view: a header and one line per enemy in sight (or a line
    /// that no enemy is in sight). `brief` leaves the rules out of the header. Empty when the game is over.
    fn threats_text(&self, brief: bool) -> String {
        if self.outcome.is_some() {
            return String::new();
        }
        let threats = self.threats();
        let mut out = if brief {
            "THREATS (next enemy attacks if no unit moves first):\n".to_string()
        } else {
            format!(
                "THREATS (each enemy's attack on its next turn if no unit moves first; an enemy attacks the squad unit \
                 in its range with the highest hit chance, tie: lowest HP, then lowest id; with AP for both, it first \
                 moves 1 hex (never a climb) when that gives a higher hit chance, or the same chance on a lower-HP unit; \
                 (lethal) = one hit takes all HP of the unit; enemy move = {} AP, enemy attack = {} AP)\n",
                Action::MOVE_AP,
                Action::ATTACK_AP
            )
        };
        let lethal = |enemy: Entity, unit: Entity| if self.is_lethal(enemy, unit) { " (lethal)" } else { "" };
        // A turned pilot with Steam Heart or boiler (4 or 5 AP): the plan shows only its first attack.
        let max_ap = |e: Entity| self.stats(e).max_ap;
        let extra_ap = |e: Entity| max_ap(e) >= 2 * Action::ATTACK_AP;
        if threats.is_empty() {
            out += "  No enemy in sight.\n";
        }
        for t in threats {
            let head = format!("  {} at {}", self.label(t.enemy), self.pos(t.enemy));
            if self.is_dormant(t.enemy) {
                out += &format!(
                    "{head}: dormant, does nothing on its turn; it wakes when a squad unit comes within {} hexes or \
                     when it is damaged.\n",
                    Self::ALERT_RANGE
                );
                continue;
            }
            if self.is_roaming(t.enemy) {
                out += &format!(
                    "{head}: roaming, does not attack: it moves 1 hex on its turn; it starts to hunt when a squad unit \
                     comes within {} hexes or when it is damaged.\n",
                    Self::ALERT_RANGE
                );
                continue;
            }
            if let Some((stop, trap)) = t.trap {
                out += &format!("{head}: moves toward the squad up to {stop}, no attack [trap at {trap} stops it].\n");
                continue;
            }
            let Some(target) = t.target else {
                out += &format!(
                    "{head}: no squad unit in range {}; it walks toward the nearest squad unit{}.\n",
                    self.stats(t.enemy).range,
                    if extra_ap(t.enemy) {
                        let ap = max_ap(t.enemy);
                        format!(" and can attack after {} steps ({ap} AP)", (ap - Action::ATTACK_AP) / Action::MOVE_AP)
                    } else {
                        String::new()
                    }
                );
                continue;
            };
            // The target is always one of the units in range of the attack hex.
            let from = t.move_to.unwrap_or_else(|| self.pos(t.enemy));
            let hit = t
                .in_range
                .iter()
                .find(|(u, _)| *u == target)
                .map_or_else(|| self.hit_chance_from(t.enemy, from, target), |(_, h)| *h);
            let verb = match t.move_to {
                Some(h) => format!("will move to {h}, then attack"),
                None => "will attack".to_string(),
            };
            let mut line = format!(
                "{head}: {verb} {}: {}, {} damage{}",
                self.label(target),
                hit.describe(),
                self.threat_damage(t.enemy, target),
                lethal(t.enemy, target)
            );
            let others: Vec<String> = t
                .in_range
                .iter()
                .filter(|(u, _)| *u != target)
                .map(|(u, h)| format!("{} {}{}", self.label(*u), h.describe(), lethal(t.enemy, *u)))
                .collect();
            let step_ap = if t.move_to.is_some() { Action::MOVE_AP } else { 0 };
            let attacks = max_ap(t.enemy).saturating_sub(step_ap) / Action::ATTACK_AP;
            if attacks > 1 {
                line += &format!("; it can attack {attacks} times ({} AP)", max_ap(t.enemy));
            }
            if !others.is_empty() {
                line += &format!("; also in range: {}", others.join(", "));
            }
            out += &format!("{line}.\n");
        }
        out
    }

    /// One turn of the roaming apex: 1 hex toward its waypoint (`apex::roam_step`), without AP and
    /// without an attack. Logged only when the start or the end hex is in sight. When it comes near
    /// the squad it starts to hunt (`refresh`), from its next turn on. A trap can stop it (`snap_trap`).
    /// Returns false when the trap killed it: then the turn of the next unit has started.
    fn roam(&mut self) -> bool {
        let e = self.active_unit();
        let here = self.pos(e);
        let occupied: BTreeSet<Hex> = self.units.iter().map(|u| self.pos(*u)).collect();
        let waypoint = self.world.get::<Apex>(e).and_then(|a| a.waypoint);
        let Some((goal, to)) = apex::roam_step(&self.map, here, &occupied, waypoint, &mut self.apex_rng) else {
            return true;
        };
        self.world.get_mut::<Apex>(e).expect("the apex").waypoint = Some(goal);
        self.world.get_mut::<Pos>(e).expect("pos").0 = to;
        self.log_step(e, here, &format!("The {} roams to {to}.", self.apex_name()));
        self.leave_track(e, here);
        let alive = self.snap_trap(e);
        self.refresh();
        alive
    }

    /// Runs enemy turns until a squad unit is active or the game is over. A dormant enemy's turn
    /// passes at once: no action, no AP, no log line. The roaming apex moves 1 hex (`roam`).
    fn run_enemy_turns(&mut self) {
        while self.outcome.is_none() && self.unit(self.active_unit()).faction == Faction::Enemy {
            if self.is_unaware(self.active_unit()) {
                // After the death of the apex in a trap the next unit is already active.
                if !self.is_roaming(self.active_unit()) || self.roam() {
                    self.advance();
                }
                continue;
            }
            let action = ai::choose_action(self);
            debug_assert!(self.legal_actions_raw().contains(&action), "AI chose an illegal action: {action}");
            self.apply(&action);
        }
    }

    /// Map glyph of a unit: the id for squad units, `X`, `Y`, `Z` for turned pilots (ids 1, 2, 3), `a`,
    /// `b`, `c`, ... for Blightlings (ids 4, 5, 6, ...), `s` and `t` for Spitters (ids 11, 12), `APEX_GLYPH` for
    /// the apex.
    fn glyph(&self, e: Entity) -> char {
        if self.is_apex(e) {
            return APEX_GLYPH;
        }
        let u = self.unit(e);
        let glyph = match u.faction {
            Faction::Enemy if self.is_turned(e) => turned_glyph(u.id),
            Faction::Squad => char::from_digit(u.id, 10),
            Faction::Enemy => spitter::glyph(u.id).or_else(|| {
                char::from_u32('a' as u32 + u.id.saturating_sub(Self::FIRST_ENEMY_ID)).filter(char::is_ascii_lowercase)
            }),
        };
        glyph.unwrap_or('?')
    }

    /// The terrain of the hex a unit stands on.
    fn terrain_under(&self, e: Entity) -> Terrain {
        self.map.get(self.pos(e)).expect("units stand on map hexes")
    }

    /// `HIT CHANCE: base 75; cover -25 if ...; clamped to 5..95; the same rules apply to enemy
    /// attacks ...` Built from the constants.
    fn hit_chance_rules() -> String {
        format!(
            "HIT CHANCE: base {BASE_HIT}; cover {COVER_SCRUB:+} if the target stands on scrub; \
             flank {FLANK_BONUS:+} if another unit of the attacker's side stands next to the target (flank works for \
             both sides: an enemy next to your unit gives {FLANK_BONUS:+} to another enemy that attacks this unit); \
             height {HEIGHT_BONUS:+} if the attacker stands on a ridge and the target does not, \
             -{HEIGHT_BONUS} if the target stands on a ridge and the attacker does not; \
             distance {DISTANCE_PENALTY} per hex beyond the first; \
             aim {AIM_BONUS:+}; brace {BRACE_MODIFIER:+}; mutation {:+} if the attacker has Lens Eye; \
             lens {LENS_HIT:+} if the mech of the attacker has the lens upgrade (from the ship); \
             gunner {GUNNER_HIT:+} if the pilot of the attacker has the trait gunner (from the ship); \
             clamped to {MIN_HIT}..{MAX_HIT}; a hit needs a roll (0 to 99) below the chance; \
             the same rules apply to enemy attacks on the squad.",
            mutation::EYE_HIT
        )
    }

    /// `VISION: ...` and `DORMANT: ...`: the fog and alert rules, built from the constants.
    fn vision_rules(&self) -> String {
        let apex_name = self.apex_name();
        format!(
            "VISION: the squad sees a hex when a living squad unit is at most {VISION_RANGE} hexes from it and no \
             rock (#) or ridge (^) lies strictly between them on the straight hex line (the hexes nearest to the \
             line between the two hex centres; the viewer's own hex and the seen hex never block, units never \
             block). Enemies out of sight are hidden: not on the map, not in UNITS or THREATS, 'unknown enemy' in \
             the turn order, and their moves are not logged. Remembered hexes show only their terrain. A squad \
             unit can attack or jab only an enemy in sight.\n\
             DORMANT: every Spitter and every Blightling starts dormant: on its turn it does nothing. It wakes when a squad unit \
             comes within {} hexes of it (sight does not matter) or when it is damaged, and then hunts the squad \
             for the rest of the game.\n\
             SPITTER: {} of the enemies are Spitters (map 's' and 't'): each has {SPITTER_HP} HP and attacks a squad unit up \
             to {SPITTER_RANGE} hexes away for {SPITTER_DAMAGE} damage. Cover ({COVER_SCRUB:+}) and distance \
             ({DISTANCE_PENALTY} per hex beyond the first) lower its hit chance.\n\
             SENSING: each hidden enemy within {SENSE_RANGE} hexes of the squad leaves a sign for the nearest squad \
             unit: the SIGNS line gives the direction as on the text map (E, NE, NW, W, SW, SE) and the distance \
             band (1-3 or 4-6 hexes), never the exact hex; direction = one of 6 sectors of 60 degrees around the \
             squad unit, each centred on one neighbour direction of the map axes: E (q+1, r), NE (q+1, r-1), \
             NW (q, r-1), W (q-1, r), SW (q-1, r+1), SE (q, r+1); a hex on the border of two sectors counts for \
             the next sector counter-clockwise (E, NE, NW, W, SW, SE, E); hidden enemies with the same unit, direction and band \
             share one sign, and '(N hidden)' at its end gives their number when N is 2 or more; no SIGNS line \
             means no hidden enemy within {SENSE_RANGE} hexes. If no sign shows, a far sign \
             shows the nearest hidden enemy. These signs never show the {apex_name} (the FAR SIGN line says so): it has its own APEX SIGN line.\n",
            Self::ALERT_RANGE,
            SPITTERS.len()
        )
    }

    /// `APEX: ...`: the apex of this planet, its roaming, its range, its carapace and its sign.
    fn apex_rules(&self) -> String {
        let kind = self.planet.apex();
        let apex_name = kind.name;
        let range = if kind.range > 1 {
            format!(
                "RANGE: the {apex_name} attacks a squad unit up to {} hexes away, not only an adjacent one, so distance {} \
                 is not safe; each hex beyond the first changes its hit chance by {DISTANCE_PENALTY}. ",
                kind.range, kind.range
            )
        } else {
            String::new()
        };
        let carapace = if kind.carapace > 0 {
            let levels: Vec<u32> = (0..=kind.carapace).collect();
            let list = |of: &dyn Fn(u32) -> u32| levels.iter().map(|l| of(*l).to_string()).collect::<Vec<_>>().join(", ");
            format!(
                "CARAPACE: each squad hit on it (attack or jab) does {} less damage; each mutation \
                 level of the attacker ignores 1 point of the carapace, and the piercer upgrade (from the ship) ignores {} \
                 more; the minimum is {} damage; '(carapace C, mutation level L ignores M, piercer ignores P: damage -N)' \
                 in an attack: C is the carapace, M and P are the carapace points that the attacker ignores, and N is the \
                 damage that the carapace takes off; 'minimum {} damage' shows that the minimum applies; 'carapace C \
                 ignored: ...' names the reason why the hit does its full damage; 'carapace C does not reduce this hit' \
                 shows a hit that has only the minimum damage; a harpoon (see \
                 WRECK SALVAGE) and a steam trap (see SUPPLY CACHES) ignore the full carapace. \
                 The HP of the apex does not change its carapace. So grow before you hunt: an attack ({} damage) does {} \
                 damage at mutation level {}.",
                kind.carapace,
                gear::PIERCER_POINTS,
                apex::MIN_APEX_HIT,
                apex::MIN_APEX_HIT,
                Self::SQUAD_DAMAGE,
                list(&|level| apex::hit_damage(Self::SQUAD_DAMAGE, kind.carapace, level)),
                list(&|level| level)
            )
        } else {
            format!(
                "CARAPACE: the {apex_name} has no carapace: each squad hit does its full damage (an attack: {} damage) at \
                 each mutation level, and the piercer upgrade has no effect.",
                Self::SQUAD_DAMAGE
            )
        };
        format!(
            "APEX: the {apex_name} [{APEX_ID}] (map '{APEX_GLYPH}') is the target of the hunt: HP {}, damage {}, speed {}, \
             {} AP, range {}. At the start it roams: it moves 1 hex on each of its turns, stays {} or more hexes away from \
             (0, 0) and does not attack; it does not count as an awake enemy for the card discard. It starts to hunt when \
             a squad unit comes within {} hexes of it or when it is damaged, and then it hunts the squad for the rest of \
             the game. {range}{carapace} While it is alive and out of sight, the APEX SIGN line gives its direction (sectors \
             as in SENSING) and distance band (1-3, 4-6, 7-9, 10-12 or 13+ hexes) from the nearest squad unit. ', hidden by \
             rock or ridge' in this line: the apex is at most {VISION_RANGE} hexes from this unit, but the terrain \
             blocks the line of sight. With the ship upgrade {} this line also gives the exact hex, for example 'seismograph: at (5, -4)', and 'go q r' \
             walks toward it. The {apex_name} leaves a track on each hex that it leaves, and an old \
             trail leads from the area of the landing zone to the place where it was at the landing. The squad learns a track \
             when it sees the hex, and remembers the last data that it saw. The TRACKS line gives the newest known tracks: \
             where the {apex_name} went from the hex, the hex and the age. On the map '{TRACK_GLYPH}' marks a known track on \
             plain terrain. Tracks show where the {apex_name} went, and newer tracks are nearer to it: follow the newest ones.\n",
            kind.hp,
            kind.damage,
            kind.speed,
            apex::APEX_AP,
            kind.range,
            apex::ROAM_MIN_DISTANCE,
            Self::ALERT_RANGE,
            ShipUpgrade::Seismograph
        )
    }

    /// `WRECK SALVAGE: ...`: the wrecks and the salvage action, built from the constants.
    fn wreck_rules(&self) -> String {
        let kind = self.planet.apex();
        let pierce =
            if kind.carapace > 0 { format!(", and it ignores the carapace of the {}", kind.name) } else { String::new() };
        format!(
            "WRECK SALVAGE: {} crashed mechs of an earlier expedition lie {} to {} hexes from (0, 0) (map \
             '{WRECK_GLYPH}'); the squad knows the crash sites. The WRECKS line shows each one from the start: its hex, \
             its content, and the distance and direction from the nearest squad unit. 'go q r' walks toward a wreck, \
             also when its hex is unseen. On the \
             wreck, 'salvage' ({} AP, squad only, one time for each wreck): the unit discards its hand and takes {SALVAGE_CARDS} new cards of the content into its hand; they \
             stay in its deck for the run; the squad also gets {:+} minerals. harpoon = {HARPOON_DAMAGE} damage within {HARPOON_RANGE} hexes{pierce}; \
             patch = {PATCH_HP:+} HP.\n",
            wreck::WRECK_CONTENTS.len(),
            wreck::WRECK_MIN_DISTANCE,
            wreck::WRECK_MAX_DISTANCE,
            Action::SALVAGE_AP,
            gear::SALVAGE_MINERALS
        )
    }

    /// `SUPPLY CACHES: ...` and `STEAM TRAP: ...`: the caches, the search action, the perks and the traps, built
    /// from the constants. The short effects of the items are in the CARDS line.
    fn cache_rules(&self) -> String {
        let perks: Vec<String> = Perk::ALL.into_iter().map(|p| format!("{p} = {}", p.effect())).collect();
        format!(
            "SUPPLY CACHES: {} supply caches lie {} to {} hexes from (0, 0) (map '{CACHE_GLYPH}'). The CACHES line shows \
             each one from the start: its hex, its content, and the distance and direction from the nearest squad unit. \
             'go q r' walks toward a cache, also when its hex is unseen. On the cache, 'search' ({} AP, squad \
             only, one time for each cache) also gives the unit {:+} HP, up to its max HP. 2 caches hold a one-use item (surge and trap, see CARDS): the unit that searches gets \
             {} uses, and only this unit can play them. Items ('items' in UNITS) are not cards: they are not in the hand, \
             they do not count for the hand limit, and no rule discards them; each 'play surge' or 'play trap <q> <r>' removes 1 \
             use. 2 caches hold a perk for the unit that searches: {}. Items and perks last only for this run. A turned \
             pilot keeps its perks and loses its items.\n\
             STEAM TRAP: 'play trap <q> <r>' ({} AP and 1 use) places a trap on an adjacent passable hex without a unit and \
             without a trap (map '{TRAP_GLYPH}', TRAPS line). It stays until an enemy completes a move to its hex or to an \
             adjacent hex: a Blightling, a Spitter, the {} (hunting or roaming) or a turned pilot. Then the trap snaps: the enemy \
             takes {TRAP_DAMAGE} damage (a trap ignores the carapace), loses all its AP and its turn ends; a roaming {} starts to hunt. \
             One move triggers only one trap. An enemy that does not move triggers no trap. Squad units trigger no trap. \
             Enemies do not avoid traps. When a trap kills, the unit that placed it gets the kill and the mutation (a \
             unit that left the map gets nothing). '[trap at (q, r) stops it]' in THREATS: this enemy triggers the trap \
             before it can attack.\n",
            cache::CACHE_COUNT,
            cache::CACHE_MIN_DISTANCE,
            cache::CACHE_MAX_DISTANCE,
            Action::SEARCH_AP,
            cache::SEARCH_HP,
            cache::ITEM_USES,
            perks.join("; "),
            Card::Trap.ap_cost(),
            self.apex_name(),
            self.apex_name()
        )
    }

    /// `BLIGHT PODS: ...`: the pods, the absorb action and its price, built from the constants.
    fn pod_rules() -> String {
        format!(
            "BLIGHT PODS: {} blight pods grow {} to {} hexes from (0, 0) (map '{POD_GLYPH}'). The PODS line shows each \
             one from the start: its hex, its state (full or empty), and the distance and direction from the nearest \
             squad unit. 'go q r' walks toward a pod, also when its hex is unseen. On a full pod, 'absorb' ({} AP, squad only, \
             one time for each pod) gives the unit {POD_MUTATION:+} mutation for this expedition and the squad \
             {POD_BIO:+} bio material. This is a choice: absorb gives power and costs time. The unit reaches its next \
             mutation level earlier, but it also turns into an enemy earlier. A pod does not block movement, and \
             enemies ignore it.\n",
            pod::POD_COUNT,
            pod::POD_MIN_DISTANCE,
            pod::POD_MAX_DISTANCE,
            Action::ABSORB_AP
        )
    }

    /// `BLIGHT: ...`, `TURNING: ...` and `MUTATION: ...`: the mutation clock, the complete mutation and
    /// the personal mutation, built from the constants.
    fn blight_rules() -> String {
        format!(
            "BLIGHT: a squad-wide level (BLIGHT x/{TURN_LIMIT} in the first line) that rises by 1 at the start of \
             each round from round {} (round {} = 1) up to {TURN_LIMIT}; no randomness. It is the shared part of \
             the mutation of each squad unit. A BLIGHT WARNING line names a unit that turns into an enemy this round, \
             next round, or before the unit can reach the landing zone. The round in this line, and 'turns in N rounds' in \
             UNITS, count only the blight. This is no fixed countdown: each kill of the unit makes the time {KILL_MUTATION} \
             rounds shorter, and each absorbed pod {POD_MUTATION} rounds. Extracted units are safe.\n\
             TURNING: from mutation {MUTATION_LIMIT} on a unit is unstable: Regrowth stops. A squad unit whose mutation \
             is {TURN_LIMIT} or more at the start of its own turn turns into an enemy, and the squad loses it (at blight \
             {TURN_LIMIT} this is every squad unit; a unit with kills or pods turns earlier). A kill or an absorb during a turn does not turn \
             the unit at once: it can still act and extract in that turn. A turned pilot (for example 'Turned Ada [1]', \
             map 'X', 'Y' or 'Z' for id 1, 2 or 3) stays on its hex and acts at once. It keeps its HP, damage, range, \
             speed, AP, trait and bonuses (but Regrowth is off), has no cards, gives no sight to the squad, and hunts like \
             other awake enemies. The squad can attack it, and its kill counts as a normal kill.\n\
             MUTATION: the mutation of a squad unit (see UNITS) = the blight level, and {KILL_MUTATION} more for each \
             enemy that the unit destroyed itself (the last hit counts, also a jab), and {POD_MUTATION} more for each \
             blight pod that it absorbed. At mutation {} the unit reaches \
             a mutation level. Each level gives one bonus: the unit gets an offer of {} different bonuses, and \
             you choose one of them ({} AP, only a key in the offer of the unit): 'mutate <key>' for the active unit, \
             'mutate <key> <unit id>' for another squad unit on the map. So you can choose for each squad unit in the turn \
             of any squad unit, also before the unit acts; the active unit and its AP do not change. The offer stays \
             until you choose. Each level also ignores 1 point of the carapace of the apex, up to the full carapace: this \
             is an effect of the level and not of the bonus ('level ignores N apex carapace' in UNITS). Each unit can have each bonus one time. Bonuses: {}.\n",
            MUTATION_PER_ROUND_AFTER + 1,
            MUTATION_PER_ROUND_AFTER + 1,
            MUTATION_LEVELS.map(|l| l.to_string()).join(", "),
            mutation::OFFER_SIZE,
            Action::MUTATE_AP,
            Bonus::all_rules()
        )
    }

    /// `MATERIALS: ...`: the sources of the materials and what happens to them.
    fn material_rules(&self) -> String {
        let apex_name = self.apex_name();
        format!(
            "MATERIALS: mine = {:+} mineral; salvage = {:+} minerals; a destroyed Blightling or Spitter = {:+} bio material (a turned \
             pilot gives none); an absorbed blight pod = {POD_BIO:+} bio material; the destroyed {apex_name} = {:+} apex parts. They go to the ship only when at least 1 \
             unit extracts at the landing zone: an escape alone does not carry them, and a DEFEAT loses them. On the ship they pay analysis, research, mech upgrades, new mechs and new pilots. \
             A mech without a line 'upgrades' in UNITS has no upgrades.\n",
            Self::MINERALS_PER_ROCK,
            gear::SALVAGE_MINERALS,
            gear::BLIGHTLING_BIO,
            self.planet.apex().parts
        )
    }

    /// `ENEMIES: 7 remain (goal: destroy the Brassback, then extract) | in sight: 0 | extracted: none`.
    /// With enemies in sight and out of sight: `ENEMIES: 6 remain: 1 in sight, 5 out of sight (goal:
    /// ...) | in sight: 1 | extracted: none`. After the death of the apex: `(the Brassback is dead:
    /// extract to win)`. After an escape the line ends with ` | escaped: Cog`. The apex is one of the enemies.
    fn enemies_line(&self) -> String {
        let apex_name = self.apex_name();
        let remain = self.units.iter().filter(|e| self.unit(**e).faction == Faction::Enemy).count();
        let in_sight = self.units.iter().filter(|e| self.unit(**e).faction == Faction::Enemy && self.in_sight(**e)).count();
        let hidden = remain - in_sight;
        let remain = if in_sight > 0 && hidden > 0 {
            format!("{remain} remain: {in_sight} in sight, {hidden} out of sight")
        } else {
            format!("{remain} remain")
        };
        let progress = if self.apex_alive {
            format!("goal: destroy the {apex_name}, then extract")
        } else {
            format!("the {apex_name} is dead: extract to win")
        };
        let names = self.extracted();
        let extracted = if names.is_empty() { "none".to_string() } else { names.join(", ") };
        // Only after an escape.
        let names = self.escaped();
        let escaped = if names.is_empty() { String::new() } else { format!(" | escaped: {}", names.join(", ")) };
        format!("ENEMIES: {remain} ({progress}) | in sight: {in_sight} | extracted: {extracted}{escaped}\n")
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let active = self.outcome.is_none().then(|| self.active_unit());
        let enemies = self.units.iter().filter(|e| self.unit(**e).faction == Faction::Enemy).count() as u32;
        let units = self
            .units
            .iter()
            .filter(|e| self.in_sight(**e))
            .map(|e| {
                let u = self.unit(*e);
                let s = self.stats(*e);
                let v = self.vitals(*e);
                UnitView {
                    id: u.id,
                    name: u.name.clone(),
                    faction: u.faction,
                    pos: self.pos(*e),
                    terrain: self.terrain_under(*e),
                    hp: v.hp,
                    max_hp: s.max_hp,
                    ap: v.ap,
                    max_ap: s.max_ap,
                    speed: s.speed,
                    damage: s.damage,
                    range: s.range,
                    active: Some(*e) == active,
                    cards: self.deck(*e).map(|d| CardsView {
                        hand: d.hand.clone(),
                        draw_pile: d.draw.len(),
                        discard_pile: d.discard.len(),
                    }),
                    items: self.deck(*e).map(Deck::item_uses).unwrap_or_default(),
                    statuses: self.statuses(*e),
                    mutation: self.mutation(*e),
                    turns_in: self.turns_in(*e),
                    mutation_level: self.mutation(*e).map(mutation::level_for),
                    mutations: self.world.get::<Mutation>(*e).map(|m| m.bonuses.clone()),
                    mutation_offer: self
                        .world
                        .get::<Mutation>(*e)
                        .filter(|_| !self.is_turned(*e))
                        .map(|m| m.offer.clone()),
                    mech: self.world.get::<Model>(*e).copied(),
                    skill: self.world.get::<Trait>(*e).copied(),
                    upgrades: self.world.get::<Upgrades>(*e).map(|u| u.0.clone()),
                    perks: self.world.get::<Perks>(*e).map(|p| p.0.clone()),
                }
            })
            .collect();
        let snap = Snapshot {
            seed: self.seed,
            planet: self.planet,
            round: self.round,
            outcome: self.outcome,
            active_unit: active.map(|e| self.unit(e).id),
            turn_order: self.order.iter().map(|e| self.in_sight(*e).then(|| self.unit(*e).id)).collect(),
            minerals: self.materials.minerals,
            bio: self.materials.bio,
            apex_parts: self.materials.apex_parts,
            blight: BlightView { level: self.blight, limit: TURN_LIMIT, rounds_left: self.blight_rounds_left() },
            repair: RepairView {
                ap_cost: REPAIR_AP,
                hp: active.map_or(REPAIR_HP, |e| self.repair_max(e)),
                enemy_range: DISCARD_RANGE,
                legal: active.is_some_and(|e| self.can_repair(e)),
            },
            kills: self.kills,
            apex: ApexView {
                name: self.apex_name(),
                state: self.apex_state(),
                sign: self.apex_sign(),
                hp: self.apex().filter(|e| self.in_sight(*e)).map(|e| self.vitals(e).hp),
            },
            enemies_remaining: enemies,
            hidden_enemies: enemies
                - self.units.iter().filter(|e| self.unit(**e).faction == Faction::Enemy && self.in_sight(**e)).count() as u32,
            extracted: self.extracted_ids(),
            escaped: self.escaped_ids(),
            units,
            threats: self
                .threats()
                .into_iter()
                .map(|t| ThreatView {
                    enemy: self.unit(t.enemy).id,
                    dormant: self.is_dormant(t.enemy),
                    roaming: self.is_roaming(t.enemy),
                    move_to: t.move_to,
                    target: t.target.map(|e| self.unit(e).id),
                    lethal: t.target.is_some_and(|e| self.is_lethal(t.enemy, e)),
                    in_range: t
                        .in_range
                        .into_iter()
                        .map(|(u, hit_chance)| InRangeView {
                            unit: self.unit(u).id,
                            hit_chance,
                            lethal: self.is_lethal(t.enemy, u),
                        })
                        .collect(),
                    trap: t.trap.map(|(_, trap)| trap),
                })
                .collect(),
            signs: self.signs(),
            far_sign: self.far_sign(),
            tracks: self.tracks(),
            blight_warnings: self.blight_warnings(),
            wrecks: self.wrecks.clone(),
            caches: self.caches.clone(),
            pods: self.pods.clone(),
            traps: self.traps.clone(),
            map_radius: self.map.radius,
            vision_range: VISION_RANGE,
            alert_range: Self::ALERT_RANGE,
            tiles: self
                .map
                .iter()
                .map(|(h, t)| {
                    let visibility = self.fog.sight(h);
                    let terrain = (visibility != Sight::Unseen).then_some(t);
                    TileView { q: h.q, r: h.r, terrain, visibility, landing: self.is_landing(h) }
                })
                .collect(),
        };
        serde_json::to_value(snap).expect("snapshot")
    }

    /// Squad units: `aimed`, `braced` (from the deck). Enemies: `dormant`, `roaming` or `hunting` (a
    /// turned pilot: `hunting`, `turned`).
    fn statuses(&self, e: Entity) -> Vec<&'static str> {
        match self.deck(e) {
            Some(d) => d.statuses(),
            None if self.is_dormant(e) => vec!["dormant"],
            None if self.is_roaming(e) => vec!["roaming"],
            None if self.is_turned(e) => vec!["hunting", "turned"],
            None => vec!["hunting"],
        }
    }

    /// The text-map glyph of hex `h`: a unit in sight, else `T` on a steam trap, else `W` on a wreck that is not salvaged (also
    /// on an unseen hex), else `C` on a supply cache that is not searched (also unseen), else `*` on a full
    /// blight pod (also unseen), else `L` on the landing zone, else the terrain (full glyph when visible,
    /// remembered glyph when remembered; `:` for a known track of the apex on plain terrain), else a space (unseen).
    fn map_glyph(&self, h: Hex) -> char {
        if let Some(e) = self.unit_at(h).filter(|e| self.in_sight(*e)) {
            return self.glyph(e);
        }
        if self.trap_at(h).is_some() {
            return TRAP_GLYPH;
        }
        if self.is_open_wreck(h) {
            return WRECK_GLYPH;
        }
        if self.is_open_cache(h) {
            return CACHE_GLYPH;
        }
        if self.is_full_pod(h) {
            return POD_GLYPH;
        }
        if self.is_landing(h) {
            return 'L';
        }
        let Some(t) = self.map.get(h) else { return ' ' };
        // The squad saw each hex with a known track.
        if t == Terrain::Plain && self.apex_alive && self.tracks.is_known(h) {
            return TRACK_GLYPH;
        }
        match self.fog.sight(h) {
            Sight::Visible => t.glyph(),
            Sight::Remembered => t.remembered_glyph(),
            Sight::Unseen => ' ',
        }
    }

    /// Text view for AI agents and humans in a terminal: the first line, the ENEMIES line, the
    /// rules (`rules_text`), then the state that changes during play (`play_text`).
    pub fn render_text(&self) -> String {
        self.head_text(false) + &self.rules_text() + &self.play_text(false)
    }

    /// The text view without the fixed rules (RULES, HIT CHANCE, CARDS, VISION, DORMANT, SENSING, APEX,
    /// BLIGHT, TURNING, MUTATION and Goal lines), for the result of each action: the first line, the
    /// ENEMIES line, the turn order, UNITS, blight warnings, minerals, THREATS, SIGNS or FAR SIGN, APEX
    /// SIGN, TRACKS, the map and the LANDING ZONE line, then `Rules: call observe.`.
    /// It is brief: it also shortens the fixed explanations in the first line, the turn order, the mutation clock,
    /// the legend and the headers of UNITS, SQUAD MATERIALS, THREATS and the map, and it leaves out map rows with
    /// nothing seen. All values, warnings and other lines are the same as in `render_text`.
    pub fn render_text_compact(&self) -> String {
        self.head_text(true) + &self.play_text(true) + "Rules: call observe.\n"
    }

    /// The first line (round, active unit, AP, piles, kills, blight; or GAME OVER), the ENEMIES line and
    /// the PLANET line. `brief`: see `render_text_compact`.
    fn head_text(&self, brief: bool) -> String {
        let mut out = String::new();
        if let Some(outcome) = self.outcome {
            let title = outcome.to_string().to_uppercase();
            let why = self.outcome_reason();
            out += &format!("GAME OVER: {title} | round {} | {why} No more actions are possible.\n", self.round);
        } else {
            let a = self.active_unit();
            let u = self.unit(a);
            let v = self.vitals(a);
            let piles = self.active_piles().map(|(d, x)| format!(" | piles: draw {d}, discard {x}")).unwrap_or_default();
            out += &format!(
                "ROUND {} | active unit: {} [{}] | AP {}/{}{piles} | KILLS {} | APEX {} | {}\n",
                self.round,
                u.name,
                u.id,
                v.ap,
                self.stats(a).max_ap,
                self.kills,
                self.apex_state().name(),
                self.blight_text(brief)
            );
        }
        out += &self.enemies_line();
        out += &format!("PLANET: {} | apex: {}\n", self.planet.name(), self.apex_name());
        out
    }

    /// The fixed rules lines of `render_text`: RULES, HIT CHANCE, CARDS, VISION, DORMANT,
    /// SENSING, APEX, BLIGHT, TURNING, MUTATION and Goal. They depend only on the constants and
    /// on the planet.
    fn rules_text(&self) -> String {
        let apex_name = self.apex_name();
        let mut out = String::new();
        out += &format!(
            "RULES: move = {} AP to an adjacent passable free hex; {GO_RULE} (one move per step along the shortest \
             path around known rock, known ridges and units in sight; it can walk into unseen ground, for example toward the \
             APEX SIGN: it treats unseen hexes as free, and when new ground blocks the way it takes a new path in the same \
             action; it stops early when an enemy comes \
             into sight or wakes, when the {apex_name} starts hunting (also out of sight), or when the target turns out to \
             be rock or a ridge; not in the actions list; it never plays a leap); \
             march q r = go for the whole squad, turn after turn, for up to {MARCH_ROUNDS} rounds (each unit walks in its \
             own turn with the path rules of go, then its turn ends and the enemies act as always; one unit walks onto the \
             hex and the others next to it, also when a squad unit stands on it already; a march costs rounds, and so it \
             costs mutation time; it needs no enemy in sight, no unstable unit, no open offer of the active unit and a way \
             to the hex that known rock and known ridges do not close; it \
             stops when an enemy comes into sight, when the {apex_name} starts hunting, when a unit loses HP, gets a \
             mutation level or becomes unstable, when the squad finds its first track, or a track from after the landing \
             while its newest known track is from before the landing or {TRACK_COLD_ROUNDS} or more rounds old (other newer \
             tracks do not stop it: the result names the newest one), when the squad arrives, when the target turns out \
             to be rock or a ridge, at the turn of a unit with an open offer, when no unit can get closer, and at 0 AP on \
             the landing zone when the target is there; it never attacks, plays, searches or extracts; not in the actions \
             list); \
             climb = {} AP onto an adjacent free ridge ({}); \
             moving along or down a ridge is a normal move; mine = {} AP, squad only, turns an adjacent rock ({}) \
             into scrub ({}) and gives the squad {} mineral; flank = {} AP, squad only, dash exactly {FLANK_DISTANCE} \
             hexes (through a free hex; no rock or ridge on the way or at the end) onto a free hex next to an enemy \
             that another squad unit already stands next to; attack = {} AP, an enemy within the attacker's \
             range (see 'range' in UNITS; range 1 = adjacent only) and in sight; terrain and units do not block attacks; \
             jab is adjacent only, hit chance applies (see HIT CHANCE); card = {} AP, play with 'play <card> [target]'; one-use item (see SUPPLY CACHES) = {} AP, play it like a card; a unit draws \
             up to {HAND_SIZE} cards at the start of its turn; at the end of it the unit discards all unplayed cards \
             if an awake enemy in sight is {DISCARD_RANGE} hexes or less from it, \
             otherwise it keeps them; a dormant enemy and a roaming apex are not awake; it also keeps them when no awake enemy in sight was within {DISCARD_RANGE} hexes at \
             the start of its turn and it has fewer than {} AP left (an enemy came near or woke during the turn); \
             'piles: draw X, discard Y' in the first line = size of the active unit's piles; hands are topped up \
             to {HAND_SIZE} at the start of the unit's turn; \
             salvage = {} AP, squad only, on a wreck ({WRECK_GLYPH}) that is not salvaged (see WRECK SALVAGE); \
             search = {} AP, squad only, on a supply cache ({CACHE_GLYPH}) that is not searched: gives one-use items or a \
             perk, and HP (see SUPPLY CACHES); \
             absorb = {} AP, squad only, on a full blight pod ({POD_GLYPH}): {POD_MUTATION:+} mutation for this unit and \
             {POD_BIO:+} squad bio material (see BLIGHT PODS); \
             repair = {REPAIR_AP} AP, squad only, on any hex: the unit restores up to {REPAIR_HP} HP to itself (a pilot \
             with the trait mechanic: up to {MECHANIC_REPAIR_HP} HP), not above its max HP; not legal at full HP or when an awake enemy in sight is {DISCARD_RANGE} hexes or less from the \
             unit; a dormant enemy and a roaming apex are not awake, so they do not stop a repair; \
             mutate = {} AP, squad only, chooses a bonus of the offer of the active unit ('mutate <key>') or of another squad \
             unit ('mutate <key> <unit id>') (see MUTATION); \
             extract = {} AP, squad only, on a landing-zone hex (L): the unit leaves the map for good; \
             escape = {} AP, only for a unit with the escape device ('escape' in its upgrades in UNITS), on any hex: the \
             unit leaves the map at once and keeps its pilot and its mech; the device works one time; an escape carries \
             no materials and does not count for VICTORY; \
             unused AP is lost at the end of a turn; a squad unit's turn ends automatically when its AP reaches 0; \
             exception: on a landing-zone hex it goes on at 0 AP when the unit started this turn outside the landing \
             zone or the {apex_name} is dead (then use extract or end_turn); \
             {SPEED_RULE}.\n",
            Action::MOVE_AP,
            Action::CLIMB_AP,
            Terrain::Ridge.glyph(),
            Action::MINE_AP,
            Terrain::Rock.glyph(),
            Terrain::Scrub.glyph(),
            Self::MINERALS_PER_ROCK,
            Action::FLANK_AP,
            Action::ATTACK_AP,
            cards::CARD_AP,
            cards::CARD_AP,
            Action::ATTACK_AP,
            Action::SALVAGE_AP,
            Action::SEARCH_AP,
            Action::ABSORB_AP,
            Action::MUTATE_AP,
            Action::EXTRACT_AP,
            Action::ESCAPE_AP
        );
        out += &Self::hit_chance_rules();
        out += "\n";
        let card_rules: Vec<String> = Card::ALL.into_iter().map(Card::rules_text).collect();
        out += &format!("CARDS: {} {DECK_CYCLE_TEXT}\n", card_rules.join(" "));
        out += &self.vision_rules();
        out += &self.apex_rules();
        out += &self.wreck_rules();
        out += &self.cache_rules();
        out += &Self::pod_rules();
        out += &Self::blight_rules();
        out += &self.material_rules();
        out += &format!(
            "Goal: destroy the {apex_name}, then extract every living squad unit at the landing zone (L) with \
             'extract'. The run ends when no squad unit is left on the map: VICTORY when the {apex_name} is dead and at \
             least 1 squad unit extracted, DEFEAT when all squad units are destroyed or turned, RETREAT (not a win) in \
             all other cases (at least 1 unit extracted or escaped). An escape does not count for VICTORY. Kills of other enemies are optional: they give mutation.\n"
        );
        out
    }

    /// The part of `render_text` that changes during play: the turn order, UNITS, blight warnings,
    /// minerals, THREATS, SIGNS or FAR SIGN, APEX SIGN, TRACKS, the map and the LANDING ZONE line.
    /// `brief`: see `render_text_compact`.
    fn play_text(&self, brief: bool) -> String {
        let active = self.outcome.is_none().then(|| self.active_unit());
        let mut out = String::new();
        out += &self.turn_order_text(brief);
        out += "\n";

        out += &if brief { "UNITS\n".to_string() } else { format!("UNITS ({SPEED_RULE})\n") };
        for e in self.units.iter().filter(|e| self.in_sight(**e)) {
            let u = self.unit(*e);
            let s = self.stats(*e);
            let v = self.vitals(*e);
            let mark = match u.faction {
                Faction::Squad if Some(*e) == active => format!("  {} <- active", self.mutation_text(*e, brief)),
                Faction::Squad => format!("  {}", self.mutation_text(*e, brief)),
                Faction::Enemy => format!("  {}", self.statuses(*e).join(", ")),
            };
            // Padded columns: Faction (Debug) and Hex (Display) ignore width flags, so format them first.
            let faction = format!("{:?}", u.faction);
            let pos = self.pos(*e).to_string();
            // Only the active unit has AP that it can use now; the others get theirs at their next turn.
            let ap = if Some(*e) == active { v.ap.to_string() } else { "-".to_string() };
            // The map draws the unit over its hex, so the terrain under it is listed here.
            out += &format!(
                "  [{}] {:<12} {:<5} map '{}' at {:<8} on {:<5}  HP {:>2}/{:<2}  AP {}/{}  speed {}  damage {}  range {}{}\n",
                u.id,
                u.name,
                faction,
                self.glyph(*e),
                pos,
                self.terrain_under(*e).name(),
                v.hp,
                s.max_hp,
                ap,
                s.max_ap,
                s.speed,
                s.damage,
                s.range,
                mark
            );
            // Squad units only: enemies have no deck. Statuses change hit chances, so they are shown.
            if let Some(d) = self.deck(*e) {
                let statuses = d.statuses();
                let status = if statuses.is_empty() { "none".to_string() } else { statuses.join(", ") };
                out += &format!(
                    "      hand: {} | draw pile {} | discard {} | status: {status}\n",
                    card_keys(&d.hand),
                    d.draw.len(),
                    d.discard.len()
                );
                // The one-use items; no line without one.
                if !d.items.is_empty() {
                    out += &format!("      items: {}\n", item_text(&d.item_uses()));
                }
            }
            // The mech model and the trait: squad units and turned pilots.
            if let Some(model) = self.world.get::<Model>(*e) {
                out += &format!("      mech: {model} | trait: {}\n", trait_key(self.world.get::<Trait>(*e).copied()));
            }
            // The chosen bonuses and the open offer; no line when the unit has neither.
            if let Some(m) = self.world.get::<Mutation>(*e).filter(|m| !m.bonuses.is_empty() || !m.offer.is_empty()) {
                // Each action is valid now: with the id of a unit that is not active.
                let id = (Some(*e) != active).then_some(u.id);
                let offer = if m.offer.is_empty() { String::new() } else { format!(" | offer: {}", m.offer_actions(id)) };
                out += &format!("      bonuses: {}{offer}\n", bonus_keys(&m.bonuses));
            }
            // The upgrades of the mech; no line without one.
            if let Some(Upgrades(list)) = self.world.get::<Upgrades>(*e).filter(|u| !u.0.is_empty()) {
                out += &format!("      upgrades: {}\n", upgrade_keys(list));
            }
            // The perks of this run; no line without one.
            if let Some(Perks(list)) = self.world.get::<Perks>(*e).filter(|p| !p.0.is_empty()) {
                out += &format!("      perks: {}\n", perk_keys(list));
            }
        }
        let hidden = self.units.iter().filter(|e| !self.in_sight(**e)).count();
        if hidden > 0 && self.outcome.is_none() {
            out += &format!("  ? {hidden} more enemies out of sight ('unknown enemy' in the turn order)\n");
        }
        // Units that turn into enemies soon; no line when there are none.
        for line in self.blight_warning_lines() {
            out += &format!("{line}\n");
        }
        let note = if brief {
            ""
        } else {
            " (not used in this fight; they go to the ship when at least 1 unit extracts; an escape alone or a DEFEAT \
             loses them)"
        };
        out += &format!("SQUAD MATERIALS: {}{note}\n", self.materials);
        // What each enemy in sight will attack next; nothing when the game is over.
        out += &self.threats_text(brief);
        // Signs of hidden enemies nearby; no line when there are none.
        out += &self.signs_text();
        // When there are no signs: the nearest hidden enemy.
        if let Some(line) = self.far_sign_line() {
            out += &format!("{line}\n");
        }
        // Always while the apex is alive and out of sight.
        out += &self.apex_sign_text();
        // The known tracks of the apex; no line without one.
        out += &self.tracks_text();
        // The crash sites, known from the start.
        out += &self.wrecks_text();
        // The supply caches, known from the start too.
        out += &self.caches_text();
        // The blight pods, known from the start too.
        out += &self.pods_text();
        // The steam traps; no line without one.
        out += &self.traps_text();

        out += &if brief {
            self.brief_legend_text()
        } else {
            self.legend_text(active.map_or(REPAIR_HP, |e| self.repair_max(e)))
        };
        out += "Neighbors of (q, r): (q+1, r) (q-1, r) (q, r-1) (q+1, r-1) (q, r+1) (q-1, r+1)\n";
        let rad = self.map.radius;
        let width = (4 * rad + 1) as usize;
        for r in -rad..=rad {
            let mut row = vec![' '; width];
            let q_min = (-rad).max(-r - rad);
            let q_max = rad.min(-r + rad);
            let mut drawn: Option<(i32, i32)> = None;
            for q in q_min..=q_max {
                let x = (2 * q + r + 2 * rad) as usize;
                row[x] = self.map_glyph(Hex::new(q, r));
                if row[x] != ' ' {
                    drawn = Some(drawn.map_or((q, q), |(first, _)| (first, q)));
                }
            }
            let line: String = row.into_iter().collect();
            // The q range of the drawn (not blank) hexes, so counting 2 characters per q from the
            // first glyph gives the q of every hex in the row.
            let suffix = match drawn {
                Some((first, last)) => format!("(q {first}..{last} drawn)"),
                None if brief => continue,
                None => "(nothing seen)".to_string(),
            };
            out += &format!("  r={r:>3} | {}  {suffix}\n", line.trim_end());
        }
        out += &self.landing_text();
        out
    }

    /// The header of the map and one short legend line for the brief mode: each glyph with its name.
    fn brief_legend_text(&self) -> String {
        format!(
            "\nMAP (axial q, r; 2 characters per hex)\n\
             Legend: {} plain   {} scrub   {} ridge   {} rock   1-3 squad units   a-f Blightlings   s t Spitters   X Y Z turned pilots   \
             {APEX_GLYPH} {}   L landing zone   {WRECK_GLYPH} wreck   {CACHE_GLYPH} supply cache   {POD_GLYPH} blight pod   \
             {TRAP_GLYPH} steam trap   {TRACK_GLYPH} apex track   seen before: {} plain   {} scrub   {} ridge   {} rock\n",
            Terrain::Plain.glyph(),
            Terrain::Scrub.glyph(),
            Terrain::Ridge.glyph(),
            Terrain::Rock.glyph(),
            self.apex_name(),
            Terrain::Plain.remembered_glyph(),
            Terrain::Scrub.remembered_glyph(),
            Terrain::Ridge.remembered_glyph(),
            Terrain::Rock.remembered_glyph()
        )
    }

    /// The header of the map, the legend with the rules of the glyphs, and the fog line. `repair_hp`: the most HP that
    /// a repair of the active unit gives.
    fn legend_text(&self, repair_hp: u32) -> String {
        let apex_name = self.apex_name();
        let mut out = String::new();
        out += "\nMAP (axial coordinates; each row is one r value, columns are q; each hex is 2 characters wide; \
                the first glyph of a row is the first q listed)\n";
        out += &format!(
            "Legend: . plain   \" scrub (cover: {COVER_SCRUB}% to hit a unit on it)   ^ ridge (high ground, \
             enter with climb)   # rock (blocked)   1-3 squad units (by id)   a-f enemies in sight (a = id 4, \
             b = id 5, ... f = id 9)   s t Spitters in sight (id 11, 12)   X Y Z turned pilots in sight (enemies, id 1, 2, 3)   {APEX_GLYPH} the \
             {apex_name} (id {APEX_ID})   L landing zone (plain; extract here)   {WRECK_GLYPH} wreck, \
             not salvaged (passable, not a ridge; a unit on it hides the {WRECK_GLYPH})   {CACHE_GLYPH} supply cache, not searched \
             (passable, not a ridge; a unit on it hides the {CACHE_GLYPH})   {POD_GLYPH} full blight \
             pod (passable, not a ridge; a unit on it hides the {POD_GLYPH})   {TRAP_GLYPH} steam trap of the squad (see TRAPS; \
             a unit on it hides the {TRAP_GLYPH})   {TRACK_GLYPH} known track of the {apex_name} on plain terrain (see TRACKS; \
             other terrain keeps its glyph); the UNITS list shows the terrain under each unit; \
             repair ({REPAIR_AP} AP, {repair_hp:+} HP for the active unit itself) needs no special hex\n"
        );
        out += &format!(
            "Fog: remembered hexes (seen before, not in sight now; units there are not shown): {} plain   {} scrub   \
             {} ridge   {} rock   (blank) never seen\n",
            Terrain::Plain.remembered_glyph(),
            Terrain::Scrub.remembered_glyph(),
            Terrain::Ridge.remembered_glyph(),
            Terrain::Rock.remembered_glyph()
        );
        out
    }

    /// `LANDING ZONE: (0, 0) (1, 0) ...; Ada [1] stands on (0, 0)` with a newline: every landing hex,
    /// then the units in sight that stand on one (the map draws a unit over its `L`), by id.
    fn landing_text(&self) -> String {
        let hexes: Vec<String> = self.landing.iter().map(Hex::to_string).collect();
        let on: Vec<String> = self
            .by_id(self.units.iter().copied().filter(|e| self.in_sight(*e) && self.is_landing(self.pos(*e))).collect())
            .into_iter()
            .map(|e| format!("{} stands on {}", self.label(e), self.pos(e)))
            .collect();
        let on = if on.is_empty() { String::new() } else { format!("; {}", on.join(", ")) };
        format!("LANDING ZONE: {}{on}\n", hexes.join(" "))
    }

    /// `Turn order (next to act first): * Ada [1] > unknown enemy > ... (acted: ...; still to act:
    /// ...) | note`: the rest of the round from the active unit on, then the units that already
    /// acted this round and the units after the active one, each in turn order. An empty list is
    /// left out; with both empty there are no parentheses. Hidden enemies are `unknown enemy`.
    /// `brief` leaves out `still to act` (the list shows it already) and the note. Ends with a newline. Empty when
    /// the game is over.
    fn turn_order_text(&self, brief: bool) -> String {
        if self.outcome.is_some() {
            return String::new();
        }
        let name = |e: &Entity| {
            if self.in_sight(*e) { self.label(*e) } else { "unknown enemy".to_string() }
        };
        let (done, next) = self.order.split_at(self.active);
        let rest: Vec<String> = next.iter().skip(1).map(name).collect();
        let next: Vec<String> =
            next.iter().enumerate().map(|(i, e)| if i == 0 { format!("* {}", name(e)) } else { name(e) }).collect();
        let mut line = format!("Turn order (next to act first): {}", next.join(" > "));
        let done: Vec<String> = done.iter().map(name).collect();
        let mut parts: Vec<String> = Vec::new();
        if !done.is_empty() {
            parts.push(format!("acted: {}", done.join(" > ")));
        }
        if !brief && !rest.is_empty() {
            parts.push(format!("still to act: {}", rest.join(" > ")));
        }
        if !parts.is_empty() {
            line += &format!(" ({})", parts.join("; "));
        }
        if !brief && self.order.iter().any(|e| !self.in_sight(*e)) {
            // Worded so that it never contains the name of a Blightling ("Blightling a" ...).
            line += " | unknown enemy = a hidden enemy; it acts at this place";
        }
        line + "\n"
    }
}

/// The map glyph of the turned pilot with this id: `X`, `Y` or `Z` for id 1, 2 or 3, in the text mode
/// and in the render mode.
pub fn turned_glyph(id: u32) -> Option<char> {
    match id {
        1 => Some('X'),
        2 => Some('Y'),
        3 => Some('Z'),
        _ => None,
    }
}

fn spawn(world: &mut World, id: u32, name: &str, faction: Faction, pos: Hex, stats: Stats) -> Entity {
    world
        .spawn((
            Unit { id, name: name.to_string(), faction },
            Pos(pos),
            stats,
            Vitals { hp: stats.max_hp, ap: 0 },
        ))
        .id()
}

/// Start hexes for `count` enemies, drawn with the seeded `rng` after the map and before the decks.
///
/// Candidates are passable, not in `occupied`, reachable from (0, 0) by BFS over passable hexes,
/// and at a distance from `Game::ENEMY_MIN_DISTANCE` to `Game::ENEMY_MAX_DISTANCE` from (0, 0).
/// They are sorted by `Hex` order; each pick is `rng.below(len)` (one draw per enemy), and then
/// the pick and every candidate closer than `Game::ENEMY_SPACING` to it are removed from the
/// list. If there are too few candidates, the farthest free reachable hexes fill up the rest,
/// without the spacing rule and without rng draws. (On a map that is nearly all rock, the
/// farthest free passable hexes anywhere come last, so this never fails.)
fn pick_enemy_hexes(map: &HexMap, occupied: &[Hex], count: usize, rng: &mut Rng) -> Vec<Hex> {
    pick_enemy_hexes_within(map, occupied, count, Game::ENEMY_MAX_DISTANCE, rng)
}

/// `pick_enemy_hexes` with the first candidate pass limited to `max_distance` from (0, 0).
/// `Game::MAP_RADIUS` gives the spawn rule of slice 3 and before (used for measurements).
fn pick_enemy_hexes_within(map: &HexMap, occupied: &[Hex], count: usize, max_distance: i32, rng: &mut Rng) -> Vec<Hex> {
    let origin = Hex::new(0, 0);
    let reachable = map.bfs(origin, |h| map.is_passable(h));
    let free = |h: &Hex| map.is_passable(*h) && !occupied.contains(h);

    // BTreeMap keys are already in `Hex` order.
    let mut candidates: Vec<Hex> = reachable
        .keys()
        .copied()
        .filter(|h| free(h) && (Game::ENEMY_MIN_DISTANCE..=max_distance).contains(&h.distance(origin)))
        .collect();
    let mut picks = Vec::new();
    while picks.len() < count && !candidates.is_empty() {
        let pick = candidates[rng.below(candidates.len() as u32) as usize];
        candidates.retain(|h| h.distance(pick) >= Game::ENEMY_SPACING);
        picks.push(pick);
    }

    if picks.len() < count {
        let farthest_first = |mut hexes: Vec<Hex>| {
            hexes.sort_by_key(|h| (Reverse(h.distance(origin)), *h));
            hexes
        };
        let rest_reachable =
            farthest_first(reachable.keys().copied().filter(|h| free(h) && !picks.contains(h)).collect());
        let rest_anywhere = farthest_first(
            map.iter()
                .map(|(h, _)| h)
                .filter(|h| free(h) && !picks.contains(h) && !reachable.contains_key(h))
                .collect(),
        );
        let need = count - picks.len();
        picks.extend(rest_reachable.into_iter().chain(rest_anywhere).take(need));
    }
    picks
}

/// Helpers that set up test situations outside the normal rules.
#[cfg(test)]
impl Game {
    pub(crate) fn test_entity(&self, id: u32) -> Entity {
        self.entity_by_id(id).expect("unit id")
    }

    pub(crate) fn test_name(&self, e: Entity) -> &str {
        &self.unit(e).name
    }

    /// Puts unit `id` on `to` and makes that hex plain. Panics if another unit stands there. Then
    /// updates the fog and wakes enemies near the squad, as after an action.
    pub(crate) fn test_place(&mut self, id: u32, to: Hex) {
        let e = self.test_entity(id);
        if let Some(other) = self.unit_at(to) {
            assert_eq!(other, e, "test_place: {to} is taken by {}", self.unit(other).name);
        }
        self.map.set(to, Terrain::Plain);
        self.world.get_mut::<Pos>(e).expect("pos").0 = to;
        self.refresh();
    }

    /// Removes unit `id` from the game without a kill, a log line or an outcome check.
    pub(crate) fn test_remove(&mut self, id: u32) {
        let e = self.test_entity(id);
        let i = self.order.iter().position(|x| *x == e).expect("in the order");
        assert_ne!(i, self.active, "test_remove: unit {id} is active");
        self.order.remove(i);
        if i < self.active {
            self.active -= 1;
        }
        self.units.retain(|x| *x != e);
        self.world.despawn(e);
        self.refresh();
    }

    /// Wakes enemy `id` (no log line).
    pub(crate) fn test_wake(&mut self, id: u32) {
        let e = self.test_entity(id);
        self.world.entity_mut(e).remove::<Dormant>();
    }

    /// Makes enemy `id` dormant again.
    pub(crate) fn test_set_dormant(&mut self, id: u32) {
        let e = self.test_entity(id);
        self.world.entity_mut(e).insert(Dormant);
    }

    /// `test_without_spitters` with the apex taken off the map (it still counts as alive), for tests of rules
    /// that have nothing to do with it.
    pub(crate) fn test_without_apex(seed: u64) -> Game {
        let mut g = Game::test_without_spitters(seed);
        g.test_remove(APEX_ID);
        g
    }

    /// `Game::new` without the Spitters, for tests of rules that have nothing to do with them.
    pub(crate) fn test_without_spitters(seed: u64) -> Game {
        Game::build(seed, Planet::Rustmoor, &Game::basic_squad(), false)
    }

    /// The Blightlings and Spitters that are dormant, by id.
    pub(crate) fn test_dormant_ids(&self) -> Vec<u32> {
        self.by_id(self.units.clone()).into_iter().filter(|e| self.is_dormant(*e)).map(|e| self.unit(e).id).collect()
    }

    pub(crate) fn test_set_hp(&mut self, id: u32, hp: u32) {
        let e = self.test_entity(id);
        self.world.get_mut::<Vitals>(e).expect("vitals").hp = hp;
    }

    /// Damage outside the normal rules. Destroys the unit at 0 HP.
    pub(crate) fn test_damage(&mut self, id: u32, amount: u32) {
        let e = self.test_entity(id);
        if self.damage(e, amount) == 0 {
            self.destroy(e, None);
        }
    }

    /// Makes every hex plain, and updates the fog.
    pub(crate) fn test_clear_map(&mut self) {
        let hexes: Vec<Hex> = self.map.iter().map(|(h, _)| h).collect();
        for h in hexes {
            self.map.set(h, Terrain::Plain);
        }
        self.refresh();
    }

    pub(crate) fn test_event_texts(&self) -> Vec<&str> {
        self.events.iter().map(|e| e.text.as_str()).collect()
    }

    /// The next attack rolls return these values (0..=99), in order, before `rng` is used again.
    pub(crate) fn test_force_rolls(&mut self, rolls: &[u32]) {
        self.forced_rolls.extend(rolls.iter().copied());
    }

    pub(crate) fn test_set_ap(&mut self, id: u32, ap: u32) {
        let e = self.test_entity(id);
        self.world.get_mut::<Vitals>(e).expect("vitals").ap = ap;
    }

    /// Sets the terrain of `h` and updates the fog.
    pub(crate) fn test_set_terrain(&mut self, h: Hex, t: Terrain) {
        self.map.set(h, t);
        self.refresh();
    }

    /// Makes unit `id` (squad or enemy) the active unit with full AP, without running any turn.
    pub(crate) fn test_make_active(&mut self, id: u32) {
        let e = self.test_entity(id);
        self.active = self.order.iter().position(|x| *x == e).expect("a unit in the turn order");
        let max_ap = self.stats(e).max_ap;
        self.world.get_mut::<Vitals>(e).expect("vitals").ap = max_ap;
        self.awake_enemy_at_turn_start = self.awake_enemy_near(e);
        self.turn_started_off_landing = !self.is_landing(self.pos(e));
    }

    /// Sets the blight level outside the normal clock.
    pub(crate) fn test_set_blight(&mut self, level: u32) {
        self.blight = level;
    }

    /// Sets the kills of squad unit `id` (no log line, no new level).
    pub(crate) fn test_set_kills(&mut self, id: u32, kills: u32) {
        let e = self.test_entity(id);
        self.world.get_mut::<Mutation>(e).expect("a squad unit").kills = kills;
    }

    /// Sets whether an awake enemy was near at the start of the active unit's turn.
    pub(crate) fn test_set_awake_enemy_at_turn_start(&mut self, seen: bool) {
        self.awake_enemy_at_turn_start = seen;
    }

    /// The error text of a rejected action. Panics if the action is accepted.
    pub(crate) fn test_rejection(&mut self, action: &str) -> String {
        let a = Action::parse(action).expect("parse");
        self.act(&a).expect_err("the action must be rejected")
    }

    /// Parses and does an action that must be accepted. Returns the result text.
    pub(crate) fn test_act(&mut self, action: &str) -> String {
        let a = Action::parse(action).expect("parse");
        self.act(&a).unwrap_or_else(|e| panic!("'{action}' must be accepted: {e}"))
    }

    /// The deck of squad unit `id`.
    pub(crate) fn test_deck(&self, id: u32) -> &Deck {
        self.deck(self.test_entity(id)).expect("a squad unit with a deck")
    }

    /// Sets the piles of squad unit `id`. `draw[0]` is drawn first. Statuses are unchanged.
    pub(crate) fn test_set_piles(&mut self, id: u32, draw: &[Card], hand: &[Card], discard: &[Card]) {
        let e = self.test_entity(id);
        let mut deck = self.deck_mut(e);
        deck.draw = draw.to_vec();
        deck.hand = hand.to_vec();
        deck.discard = discard.to_vec();
    }

    /// Sets the hand of squad unit `id` and keeps its other piles.
    pub(crate) fn test_set_hand(&mut self, id: u32, hand: &[Card]) {
        let e = self.test_entity(id);
        self.deck_mut(e).hand = hand.to_vec();
    }

    /// Sets the one-use items of squad unit `id`, one entry for each use.
    pub(crate) fn test_set_items(&mut self, id: u32, items: &[Card]) {
        let e = self.test_entity(id);
        self.deck_mut(e).items = items.to_vec();
    }

    /// A copy of the whole game (the ECS world is copied unit by unit), to try an action without
    /// changing this game.
    pub(crate) fn test_clone(&self) -> Game {
        let mut world = World::new();
        let mut new_of: Vec<(Entity, Entity)> = Vec::new();
        for e in &self.units {
            let mut copy = world.spawn((self.unit(*e).clone(), Pos(self.pos(*e)), self.stats(*e), self.vitals(*e)));
            if let Some(deck) = self.deck(*e) {
                copy.insert(deck.clone());
            }
            if let Some(mutation) = self.world.get::<Mutation>(*e) {
                copy.insert(mutation.clone());
            }
            if let Some(upgrades) = self.world.get::<Upgrades>(*e) {
                copy.insert(upgrades.clone());
            }
            if let Some(perks) = self.world.get::<Perks>(*e) {
                copy.insert(perks.clone());
            }
            if let Some(model) = self.world.get::<Model>(*e) {
                copy.insert(*model);
            }
            if let Some(skill) = self.world.get::<Trait>(*e) {
                copy.insert(*skill);
            }
            if self.is_unaware(*e) {
                copy.insert(Dormant);
            }
            if self.is_turned(*e) {
                copy.insert(Turned);
            }
            if let Some(apex) = self.world.get::<Apex>(*e) {
                copy.insert(*apex);
            }
            new_of.push((*e, copy.id()));
        }
        let map_entity = |e: &Entity| new_of.iter().find(|(old, _)| old == e).expect("a living unit").1;
        Game {
            world,
            units: self.units.iter().map(map_entity).collect(),
            order: self.order.iter().map(map_entity).collect(),
            active: self.active,
            turn: self.turn,
            round: self.round,
            seed: self.seed,
            planet: self.planet,
            ship_upgrades: self.ship_upgrades.clone(),
            rng: self.rng.clone(),
            offer_rng: self.offer_rng.clone(),
            apex_rng: self.apex_rng.clone(),
            apex_alive: self.apex_alive,
            tracks: self.tracks.clone(),
            apex_seen_round: self.apex_seen_round,
            map: self.map.clone(),
            events: self.events.clone(),
            outcome: self.outcome,
            materials: self.materials,
            fog: self.fog.clone(),
            landing: self.landing.clone(),
            wrecks: self.wrecks.clone(),
            caches: self.caches.clone(),
            pods: self.pods.clone(),
            traps: self.traps.clone(),
            kills: self.kills,
            extracted: self.extracted.clone(),
            escaped: self.escaped.clone(),
            damage_taken: self.damage_taken,
            unit_reports: self.unit_reports.clone(),
            blight: self.blight,
            awake_enemy_at_turn_start: self.awake_enemy_at_turn_start,
            turn_started_off_landing: self.turn_started_off_landing,
            cues: self.cues.clone(),
            cue_sight: self.cue_sight.clone(),
            forced_rolls: self.forced_rolls.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Slice 7: mutation levels, bonuses, the late blight warning, the go route text.
    mod mutation_tests;

    /// Slice 8: the apex monster, extract at 0 AP, the new goal.
    mod apex_tests;

    /// Slice 15: the planets, their apex monsters, `(lethal)`, the names in the texts of the offers.
    mod mission_tests;

    /// The values of the Brassback.
    const APEX_HP: u32 = crate::mission::BRASSBACK.hp;
    const APEX_DAMAGE: u32 = crate::mission::BRASSBACK.damage;

    /// Slice 9: wrecks, `salvage`, harpoon, patch, the limits of aim.
    mod wreck_tests;

    /// Slice 10: complete mutation, turned pilots, the discard range, the start of the apex hunt.
    mod turned_tests;

    /// Slice 11: `repair`, the kill warning, the texts of Regrowth and the bonus levels.
    mod repair_tests;

    /// Slice 12: materials, mech upgrades, the stop of `go` at the start of the hunt, the open turn note.
    mod gear_tests;

    /// Slice 14: the mech models and the traits of the market in an expedition.
    mod market_tests;

    /// Slices 18 and 19: supply caches, `search`, surge, items, perks, `ActionInfo::warning`.
    mod cache_tests;

    /// Slice 23: blight pods, `absorb`, the sources of a new mutation level.
    mod pod_tests;

    /// Slice 20: steam traps, the carapace text of a new mutation level.
    mod trap_tests;

    /// Slice 21: the escape device and the report of the squad units.
    mod escape_tests;

    /// Slice 22: the card leap of the upgrade springs, the seismograph and the text fixes.
    mod leap_tests;

    /// Slice 24: the tracks of the apex.
    mod track_tests;

    /// Slice 26: `march`, the travel order for the whole squad.
    mod march_tests;

    /// Slice 25: `go` into unseen ground, the warnings of aim and salvage, the FAR SIGN text.
    mod go_tests;

    /// UI 3: the cues, the warning about the last AP on the landing zone, the route text.
    mod cue_tests;

    /// Slice 30: the Spitters, and `play aim` only with a target now.
    mod spitter_tests;

    const ORIGIN: Hex = Hex::new(0, 0);

    #[test]
    fn large_map_with_landing_zone_and_connected_area() {
        assert_eq!(Game::MAP_RADIUS, 12);
        let landing = Game::landing_zone();
        // The three start hexes and their neighbours.
        assert_eq!(landing.len(), 12);
        for h in Game::SQUAD_START {
            assert!(landing.contains(&h));
            assert!(h.neighbors().iter().all(|n| landing.contains(n)));
        }
        for seed in 1..=20 {
            let g = Game::new(seed);
            assert_eq!(g.map.iter().count(), 469, "seed {seed}");
            assert_eq!(g.snapshot()["tiles"].as_array().unwrap().len(), 469);
            // The landing zone is all plain, and the squad stands on it.
            for h in &landing {
                assert_eq!(g.map.get(*h), Some(Terrain::Plain), "seed {seed}: {h}");
                assert!(g.is_landing(*h));
            }
            for id in 1..=3 {
                assert!(g.is_landing(g.pos(g.test_entity(id))), "seed {seed}");
                assert_eq!(g.terrain_under(g.test_entity(id)), Terrain::Plain);
            }
            // One connected passable area: every passable hex is reachable from (0, 0).
            let reachable = g.map.bfs(ORIGIN, |h| g.map.is_passable(h));
            assert!(g.map.iter().filter(|(_, t)| t.passable()).all(|(h, _)| reachable.contains_key(&h)), "seed {seed}");
            // Generation is one roll per hex: the game map differs from the raw map only on the
            // landing zone (made plain) and on cut-off islands (made rock).
            let raw = HexMap::generate(Game::MAP_RADIUS, Planet::Rustmoor.terrain(), &mut Rng::new(seed));
            for ((h, t), (_, raw_t)) in g.map.iter().zip(raw.iter()) {
                if t != raw_t {
                    assert!(landing.contains(&h) || t == Terrain::Rock, "seed {seed}: {h} {raw_t:?} -> {t:?}");
                }
            }
            // The map is rich enough to matter: rock, scrub and ridges everywhere.
            for t in [Terrain::Rock, Terrain::Scrub, Terrain::Ridge] {
                assert!(g.map.iter().filter(|(_, x)| *x == t).count() > 20, "seed {seed}: {t:?}");
            }
        }
    }

    /// Makes the hex line from (0, 0) to `to` plain (hexes with units stay as they are), then puts
    /// unit `id` on `to`: in sight of Ada at (0, 0) when `to` is within `VISION_RANGE`.
    fn place_in_sight(g: &mut Game, id: u32, to: Hex) {
        for h in crate::vision::hex_line(ORIGIN, to) {
            if g.unit_at(h).is_none() {
                g.test_set_terrain(h, Terrain::Plain);
            }
        }
        g.test_place(id, to);
    }

    /// Makes the map plain and puts Blightling f [9] at (-5, 0): in sight of Ada at (0, 0), but
    /// outside `ALERT_RANGE` of the squad on its start hexes, so it stays dormant. A dormant enemy
    /// does not make a unit discard its hand (see `enemy_in_sight_far`).
    fn dormant_enemy_in_sight_far(g: &mut Game) {
        g.test_clear_map();
        g.test_place(9, Hex::new(-5, 0));
        assert!(g.enemy_in_sight() && g.is_dormant(g.test_entity(9)));
        assert!(!g.awake_enemy_in_sight());
    }

    /// `dormant_enemy_in_sight_far`, then Blightling f wakes (it hunts on its turn, the last of
    /// the round). With an awake enemy in sight, unplayed cards are discarded at the end of a turn.
    /// The flag of the active unit's turn start is not changed.
    fn enemy_in_sight_far(g: &mut Game) {
        dormant_enemy_in_sight_far(g);
        g.test_wake(9);
        assert!(g.awake_enemy_in_sight());
    }

    /// Why Ada discards her hand after `enemy_in_sight_far`.
    const F_IS_AWAKE: &str = "(Blightling f [9] is awake, 5 hexes away)";

    /// The turn-order line of a text view.
    fn turn_order_line(text: &str) -> &str {
        text.lines().find(|l| l.starts_with("Turn order (next to act first): ")).expect("a turn order line")
    }

    fn names_in_order(g: &Game) -> Vec<&str> {
        g.order.iter().map(|e| g.test_name(*e)).collect()
    }

    fn active_name(g: &Game) -> &str {
        g.test_name(g.active_unit())
    }

    #[test]
    fn same_seed_same_map() {
        let a = Game::new(7);
        let b = Game::new(7);
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.render_text(), b.render_text());
        let terrain = |g: &Game| g.map.iter().collect::<Vec<_>>();
        assert_eq!(terrain(&a), terrain(&b));
        assert_ne!(terrain(&a), terrain(&Game::new(8)));
        // The map comes first from the rng: the same as `generate_map` on a fresh rng.
        let map = Game::generate_map(Planet::Rustmoor, &mut Rng::new(7));
        assert_eq!(terrain(&a), map.iter().collect::<Vec<_>>());
    }

    #[test]
    fn six_enemies_spawn_far_apart_and_deterministically() {
        for seed in 1..=50 {
            let a = Game::new(seed);
            let b = Game::new(seed);
            // Positions at spawn: every enemy is dormant, so nobody has moved yet.
            // The apex and the Spitters are no Blightlings: they have their own spawn rules and rngs.
            let positions = |g: &Game| -> Vec<(u32, Hex)> {
                g.units
                    .iter()
                    .filter(|e| g.unit(**e).name.starts_with("Blightling "))
                    .map(|e| (g.unit(*e).id, g.pos(*e)))
                    .collect()
            };
            assert_eq!(positions(&a), positions(&b));
            assert_eq!(positions(&a).iter().map(|(id, _)| *id).collect::<Vec<_>>(), [4, 5, 6, 7, 8, 9]);
            assert_eq!(a.test_dormant_ids(), [4, 5, 6, 7, 8, 9, 11, 12], "seed {seed}");

            // Spawn hexes, checked directly with the spawn rule: drawn after the map.
            let mut rng = Rng::new(seed);
            let map = Game::generate_map(Planet::Rustmoor, &mut rng);
            let spots = pick_enemy_hexes(&map, &Game::SQUAD_START, 6, &mut rng);
            assert_eq!(positions(&a).iter().map(|(_, h)| *h).collect::<Vec<_>>(), spots, "seed {seed}");
            let reachable = map.bfs(ORIGIN, |h| map.is_passable(h));
            for (i, h) in spots.iter().enumerate() {
                assert!(map.is_passable(*h), "seed {seed}: {h} not passable");
                assert!(reachable.contains_key(h), "seed {seed}: {h} not reachable");
                assert!(h.distance(ORIGIN) >= Game::ENEMY_MIN_DISTANCE, "seed {seed}: {h} too close");
                // Every seed 1-50 has enough spaced candidates at distance 8-10 (no fallback).
                assert!(h.distance(ORIGIN) <= Game::ENEMY_MAX_DISTANCE, "seed {seed}: {h} too far");
                for other in &spots[..i] {
                    assert!(h.distance(*other) >= Game::ENEMY_SPACING, "seed {seed}: {h} too close to {other}");
                }
                // Far from the landing zone, so out of sight and out of alert range at the start.
                assert_eq!(a.sight(*h), Sight::Unseen, "seed {seed}: {h}");
            }
            // The decks are shuffled after the spawns: the same rng state as the game's.
            let mut deck = Deck::new(&cards::ADA_DECK);
            rng.shuffle(&mut deck.draw);
            let ada = a.test_deck(1);
            assert_eq!([ada.hand.as_slice(), ada.draw.as_slice()].concat(), deck.draw, "seed {seed}");
        }
        assert_eq!((Game::ENEMY_MIN_DISTANCE, Game::ENEMY_MAX_DISTANCE, Game::ENEMY_SPACING), (8, 10, 3));

        // Names, speeds and glyphs a-f.
        let g = Game::new(1);
        let enemies: Vec<(String, u32, char)> = (4..=9)
            .map(|id| {
                let e = g.test_entity(id);
                (g.unit(e).name.clone(), g.stats(e).speed, g.glyph(e))
            })
            .collect();
        let expected: Vec<(String, u32, char)> = [("a", 6), ("b", 5), ("c", 4), ("d", 3), ("e", 3), ("f", 2)]
            .into_iter()
            .map(|(l, s)| (format!("Blightling {l}"), s, l.chars().next().unwrap()))
            .collect();
        assert_eq!(enemies, expected);
        for id in 4..=9 {
            let s = g.stats(g.test_entity(id));
            assert_eq!((s.max_hp, s.damage, s.range, s.max_ap), (Game::ENEMY_MAX_HP, 4, 1, 3));
        }
    }

    #[test]
    fn enemy_spawn_fills_up_with_farthest_reachable_hexes() {
        let mut rng = Rng::new(3);
        let mut map = HexMap::generate(Game::MAP_RADIUS, Planet::Rustmoor.terrain(), &mut rng);
        let hexes: Vec<Hex> = map.iter().map(|(h, _)| h).collect();
        for h in hexes {
            // Only hexes up to distance 3 are open: no hex at distance >= 4 is a candidate.
            map.set(h, if h.distance(ORIGIN) <= 3 { Terrain::Plain } else { Terrain::Rock });
        }
        let squad = [ORIGIN, Hex::new(1, 0), Hex::new(0, 1)];
        let spots = pick_enemy_hexes(&map, &squad, 3, &mut rng);
        // The farthest reachable hexes (distance 3), lowest `Hex` first.
        assert_eq!(spots, [Hex::new(-3, 0), Hex::new(-3, 1), Hex::new(-3, 2)]);
    }

    #[test]
    fn turn_order_includes_enemies() {
        let g = Game::new(1);
        assert_eq!(
            names_in_order(&g),
            [
                "Blightling a",
                "Ada",
                "Blightling b",
                "Cog",
                "Blightling c",
                "Brassback",
                "Spitter s",
                "Brask",
                "Blightling d",
                "Blightling e",
                "Spitter t",
                "Blightling f"
            ]
        );
        let speeds: Vec<u32> = g.order.iter().map(|e| g.stats(*e).speed).collect();
        assert_eq!(speeds, [6, 5, 5, 4, 4, 4, 4, 3, 3, 3, 3, 2]);
        // The text shows hidden enemies as `unknown enemy`; the order keeps its size.
        // It starts at the active unit (`*`); the units that already acted come last, as `done`.
        let text = g.render_text();
        assert_eq!(
            turn_order_line(&text),
            "Turn order (next to act first): * Ada [1] > unknown enemy > Cog [3] > unknown enemy > unknown enemy > \
             unknown enemy > Brask [2] > unknown enemy > unknown enemy > unknown enemy > unknown enemy (acted: unknown \
             enemy; still to act: unknown enemy > Cog [3] > unknown enemy > unknown enemy > unknown enemy > Brask [2] > \
             unknown enemy > unknown enemy > unknown enemy > unknown enemy) | unknown enemy = a hidden enemy; it acts at \
             this place"
        );
        // The JSON keeps the order of the whole round.
        assert_eq!(
            g.snapshot()["turn_order"],
            serde_json::json!([null, 1, null, 3, null, null, null, 2, null, null, null, null])
        );
        // Later in the round: Cog is next, Ada is done.
        let mut g = g;
        g.test_act("end_turn");
        let text = g.render_text();
        let line = turn_order_line(&text);
        assert!(
            line.starts_with(
                "Turn order (next to act first): * Cog [3] > unknown enemy > unknown enemy > unknown enemy > Brask [2] > \
                 unknown enemy > unknown enemy > unknown enemy > unknown enemy (acted: unknown enemy > Ada [1] > unknown \
                 enemy; still to act: unknown enemy > unknown enemy > unknown enemy > Brask [2] > unknown enemy > unknown \
                 enemy > unknown enemy > unknown enemy) | "
            ),
            "{line}"
        );
        assert_eq!(text.matches("Turn order").count(), 1);
    }

    #[test]
    fn game_starts_on_squad_turn() {
        for seed in [1, 7, 42] {
            let g = Game::new(seed);
            assert_eq!(g.unit(g.active_unit()).faction, Faction::Squad);
            assert_eq!(active_name(&g), "Ada");
            // Blightling a (speed 6) had its turn before Ada, but it is dormant and out of sight:
            // nothing about it is logged.
            let texts = g.test_event_texts();
            assert!(!texts[1..].iter().any(|t| t.contains("Blightling")), "{texts:?}");
            assert!(texts[0].starts_with("The squad lands on the planet"), "{texts:?}");
            assert!(texts[0].ends_with("Destroy the Brassback and extract at the landing zone."), "{texts:?}");
            assert_eq!(g.outcome(), None);
            assert_eq!(g.round(), 1);
        }
    }

    #[test]
    fn end_turn_zeroes_ap() {
        let mut g = Game::new(1);
        let ada = g.active_unit();
        let msg = g.act(&Action::EndTurn).unwrap();
        assert_eq!(msg, "Ada ends the turn (3 AP unused, lost).");
        assert!(msg.contains("unused"));
        assert_eq!(g.vitals(ada).ap, 0);
        let snap = g.snapshot();
        let ada_view = snap["units"].as_array().unwrap().iter().find(|u| u["id"] == 1).unwrap();
        assert_eq!(ada_view["ap"], 0);
        assert!(g.render_text().contains("unused AP is lost at the end of a turn;"));
    }

    #[test]
    fn move_costs_ap_and_end_turn_passes() {
        let mut g = Game::new(1);
        let mv = g
            .legal_actions_raw()
            .into_iter()
            .find(|a| matches!(a, Action::Move { .. }))
            .expect("a move");
        g.act(&mv).unwrap();
        assert_eq!(g.vitals(g.active_unit()).ap, 2);
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(active_name(&g), "Cog");
    }

    #[test]
    fn move_description_names_the_target() {
        let g = Game::new(1);
        let info = g.legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move");
        assert!(info.description.starts_with("Move to the adjacent hex ("));
        assert!(info.description.ends_with(" (Plain)."), "{}", info.description);
    }

    #[test]
    fn new_round_after_all_units() {
        let mut g = Game::new(1);
        // Ada, Cog, Brask; the enemy turns between them run automatically.
        for _ in 0..3 {
            g.act(&Action::EndTurn).unwrap();
        }
        assert_eq!(g.round(), 2);
        assert_eq!(active_name(&g), "Ada");
    }

    #[test]
    fn illegal_action_is_rejected() {
        let mut g = Game::new(1);
        assert!(g.act(&Action::Move { to: Hex::new(5, 5) }).is_err());
    }

    #[test]
    fn attack_costs_ap_and_deals_damage() {
        let mut g = Game::new(1);
        g.test_place(4, Hex::new(-1, 0));
        let info = g.legal_actions().into_iter().find(|a| a.action == "attack 4").expect("attack 4 is legal");
        assert_eq!(info.ap_cost, 2);
        assert_eq!(
            info.description,
            "Attack Blightling a [4] at (-1, 0), distance 1, HP 12/12, 3 damage, 75% to hit (base 75)."
        );
        assert_eq!(info.hit_chance, Some(75));

        g.test_force_rolls(&[42]);
        let msg = g.act(&Action::Attack { target: 4 }).unwrap();
        assert_eq!(
            msg,
            "Ada attacks Blightling a [4]: 75% to hit (base 75), roll 42, HIT for 3 damage. Blightling a HP 9/12. AP left: 1."
        );
        assert_eq!(g.vitals(g.test_entity(1)).ap, 1);
        assert_eq!(g.vitals(g.test_entity(4)).hp, 9);
        // 1 AP is not enough for a second attack.
        assert!(g.act(&Action::Attack { target: 4 }).is_err());
    }

    #[test]
    fn blightling_stats() {
        let mut g = Game::test_without_apex(1);
        // Blightlings a, b and c in sight; d, e and f stay hidden.
        g.test_clear_map();
        g.test_place(4, Hex::new(-2, 0));
        g.test_place(5, Hex::new(0, -2));
        g.test_place(6, Hex::new(2, -2));
        assert_eq!((Game::ENEMY_MAX_HP, Game::ENEMY_DAMAGE), (12, 4));
        let text = g.render_text();
        let unit_line = |id: u32| {
            let line = text.lines().find(|l| l.starts_with(&format!("  [{id}] ")));
            line.unwrap_or_else(|| panic!("no UNITS line for {id}: {text}"))
        };
        let snap = g.snapshot();
        let units = snap["units"].as_array().expect("a units array");
        let unit_json = |id: u32| units.iter().find(|u| u["id"] == id).unwrap_or_else(|| panic!("no unit {id}: {units:?}"));

        for id in [4, 5, 6] {
            let e = g.test_entity(id);
            assert_eq!(g.unit(e).faction, Faction::Enemy);
            assert_eq!(g.stats(e).max_hp, Game::ENEMY_MAX_HP);
            assert_eq!(g.stats(e).damage, Game::ENEMY_DAMAGE);
            assert_eq!(g.vitals(e).hp, 12);
            let line = unit_line(id);
            assert!(line.contains("HP 12/12"), "{line}");
            assert!(line.contains("  damage 4  range 1"), "{line}");
            let json = unit_json(id);
            assert_eq!((json["hp"].as_u64(), json["max_hp"].as_u64(), json["damage"].as_u64()), (Some(12), Some(12), Some(4)));
        }
        // Out of sight: same stats, but no line and no JSON entry.
        for id in [7, 8, 9] {
            let e = g.test_entity(id);
            assert_eq!((g.stats(e).max_hp, g.stats(e).damage), (Game::ENEMY_MAX_HP, Game::ENEMY_DAMAGE));
            assert!(!text.lines().any(|l| l.starts_with(&format!("  [{id}] "))), "{text}");
            assert!(!units.iter().any(|u| u["id"] == id));
        }
        assert!(text.contains("  ? 3 more enemies out of sight ('unknown enemy' in the turn order)\n"), "{text}");

        // The squad is unchanged: 10 HP, 3 damage.
        assert_eq!(Game::SQUAD_DAMAGE, 3);
        for id in [1, 2, 3] {
            let e = g.test_entity(id);
            assert_eq!(g.unit(e).faction, Faction::Squad);
            assert_eq!((g.stats(e).max_hp, g.stats(e).damage), (10, Game::SQUAD_DAMAGE));
            assert_eq!(g.vitals(e).hp, 10);
            let line = unit_line(id);
            assert!(line.contains("HP 10/10"), "{line}");
            assert!(line.contains("  damage 3  range "), "{line}");
            let json = unit_json(id);
            assert_eq!((json["max_hp"].as_u64(), json["damage"].as_u64()), (Some(10), Some(3)));
        }
    }

    #[test]
    fn blightling_takes_four_attacks() {
        // Blightling a at full HP next to Ada (the active unit); every roll hits.
        let mut g = ada_next_to_blightling_a();
        assert_eq!(active_name(&g), "Ada");
        let a = g.test_entity(4);
        assert_eq!(g.vitals(a).hp, Game::ENEMY_MAX_HP);
        g.test_force_rolls(&[0, 0, 0, 0]);

        // Three hits of 3 damage: 12 -> 9 -> 6 -> 3, still alive.
        for hp in [9, 6, 3] {
            g.test_set_ap(1, 3);
            let msg = g.test_act("attack 4");
            assert_eq!(
                msg,
                format!(
                    "Ada attacks Blightling a [4]: 75% to hit (base 75), roll 0, HIT for 3 damage. Blightling a HP \
                     {hp}/12. AP left: 1."
                )
            );
            assert_eq!(g.vitals(a).hp, hp);
            assert_eq!(g.entity_by_id(4), Some(a));
            assert!(!g.test_event_texts().contains(&"Blightling a is destroyed."));
        }
        assert_eq!(g.outcome(), None);

        // The fourth hit destroys it.
        g.test_set_ap(1, 3);
        let msg = g.test_act("attack 4");
        assert!(msg.ends_with("HIT for 3 damage. Blightling a HP 0/12. AP left: 1."), "{msg}");
        let texts = g.test_event_texts();
        let i = texts.iter().position(|t| *t == msg).expect("the fourth attack is logged");
        assert_eq!(texts[i + 1], "Blightling a is destroyed.");
        assert!(g.entity_by_id(4).is_none());
        // Blightlings b and c are still alive.
        assert_eq!(g.outcome(), None);
    }

    /// Game seed 1 with Blightling a [4] at (-1, 0) on plain, next to Ada (0, 0) and next to no
    /// other squad unit (Brask (1, 0) and Cog (0, 1) are 2 hexes away).
    fn ada_next_to_blightling_a() -> Game {
        let mut g = Game::test_without_spitters(1);
        g.test_place(4, Hex::new(-1, 0));
        g
    }

    fn attack_4_description(g: &Game) -> String {
        g.legal_actions().into_iter().find(|a| a.action == "attack 4").expect("attack 4 is legal").description
    }

    #[test]
    fn hit_chance_base() {
        let g = ada_next_to_blightling_a();
        let hit = g.hit_chance(g.test_entity(1), g.test_entity(4));
        assert_eq!(
            hit,
            HitChance {
                chance: 75,
                base: BASE_HIT,
                cover: 0,
                flank: 0,
                height: 0,
                distance: 0,
                aim: 0,
                brace: 0,
                mutation: 0,
                lens: 0,
                gunner: 0
            }
        );
        let info = g.legal_actions().into_iter().find(|a| a.action == "attack 4").unwrap();
        assert_eq!(info.hit_chance, Some(75));
        assert!(info.description.contains("75% to hit (base 75)."), "{}", info.description);
        // Moves, aim, brace and end_turn have no hit chance; attacks and jabs have one.
        for a in g.legal_actions() {
            let strikes = a.action.starts_with("attack") || a.action.starts_with("play jab");
            assert_eq!(a.hit_chance.is_some(), strikes, "{}", a.action);
        }
    }

    #[test]
    fn hit_chance_cover() {
        let mut g = ada_next_to_blightling_a();
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Scrub);
        let hit = g.hit_chance(g.test_entity(1), g.test_entity(4));
        assert_eq!((hit.chance, hit.cover, hit.flank), (50, COVER_SCRUB, 0));
        let desc = attack_4_description(&g);
        assert!(desc.contains("50% to hit (base 75, cover -25)."), "{desc}");
        // Cover depends on the target's hex only: Ada on scrub does not change the chance.
        g.test_set_terrain(ORIGIN, Terrain::Scrub);
        assert_eq!(g.hit_chance(g.test_entity(1), g.test_entity(4)).chance, 50);
    }

    #[test]
    fn hit_chance_from_uses_the_given_hex() {
        // Ada (0, 0), Blightling a (2, 0), Brask (3, 0) on a plain map; b and c far away.
        let mut g = flank_setup();
        let (ada, brask, a, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(4), g.test_entity(5));
        // From its own hex, the same as `hit_chance`.
        assert_eq!(g.hit_chance_from(a, g.pos(a), brask), g.hit_chance(a, brask));
        assert_eq!(g.hit_chance_from(ada, ORIGIN, a), g.hit_chance(ada, a));

        // The hex sets the distance: a from (5, 0) is 2 hexes from Brask.
        assert_eq!(g.hit_chance_from(a, Hex::new(5, 0), brask).describe(), "65% to hit (base 75, distance -10)");
        // Ada from (-2, 0) is 4 hexes from a.
        assert_eq!(g.hit_chance_from(ada, Hex::new(-2, 0), a).distance, 3 * DISTANCE_PENALTY);

        // The hex sets the attacker's height, whatever the attacker stands on.
        g.test_set_terrain(Hex::new(4, -1), Terrain::Ridge);
        assert_eq!(g.hit_chance_from(a, Hex::new(4, -1), brask).height, HEIGHT_BONUS);
        assert_eq!(g.hit_chance(a, brask).height, 0);
        g.test_set_terrain(Hex::new(2, 0), Terrain::Ridge);
        assert_eq!(g.hit_chance_from(a, Hex::new(4, 0), brask).height, 0);
        assert_eq!(g.hit_chance(a, brask).height, HEIGHT_BONUS);
        g.test_set_terrain(Hex::new(2, 0), Terrain::Plain);

        // Flank excludes the attacker: a stands next to Brask, but its own attack from (4, 0) is
        // not flanked by itself. For b attacking from (4, 0), a does flank Brask.
        assert_eq!(g.hit_chance_from(a, Hex::new(4, 0), brask).flank, 0);
        assert_eq!(g.hit_chance_from(b, Hex::new(4, 0), brask).flank, FLANK_BONUS);
        assert_eq!(g.hit_chance_from(b, Hex::new(4, 0), brask).chance, clamp_hit(BASE_HIT + FLANK_BONUS));
        // Cover is the target's hex only.
        g.test_set_terrain(Hex::new(3, 0), Terrain::Scrub);
        assert_eq!(
            g.hit_chance_from(b, Hex::new(4, 0), brask).describe(),
            format!("{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+})", BASE_HIT + COVER_SCRUB + FLANK_BONUS)
        );
    }

    #[test]
    fn hit_chance_flank() {
        let mut g = ada_next_to_blightling_a();
        // Cog [3] next to the target as well.
        g.test_place(3, Hex::new(-1, 1));
        let hit = g.hit_chance(g.test_entity(1), g.test_entity(4));
        let flanked = clamp_hit(BASE_HIT + FLANK_BONUS);
        assert_eq!((hit.chance, hit.cover, hit.flank), (flanked, 0, FLANK_BONUS));
        assert!(attack_4_description(&g).contains(&format!("{flanked}% to hit (base 75, flank {FLANK_BONUS:+}).")));

        g.test_set_terrain(Hex::new(-1, 0), Terrain::Scrub);
        let in_cover = clamp_hit(BASE_HIT + COVER_SCRUB + FLANK_BONUS);
        assert_eq!(g.hit_chance(g.test_entity(1), g.test_entity(4)).chance, in_cover);
        assert!(
            attack_4_description(&g).contains(&format!("{in_cover}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}).")),
        );

        // An enemy of the target's own faction next to it does not flank. Blightling b next to
        // Blightling a does not change Ada's chance.
        g.test_place(5, Hex::new(-2, 0));
        assert_eq!(g.hit_chance(g.test_entity(1), g.test_entity(4)).chance, in_cover);

        // The same rule for enemies: Blightling b is next to Ada, so a's attack on Ada is flanked.
        let mut g = ada_next_to_blightling_a();
        g.test_place(5, Hex::new(0, -1));
        assert_eq!(g.hit_chance(g.test_entity(4), g.test_entity(1)).flank, FLANK_BONUS);
        assert_eq!(g.hit_chance(g.test_entity(4), g.test_entity(1)).chance, flanked);
    }

    #[test]
    fn hit_chance_clamped() {
        assert_eq!(clamp_hit(-1000), 5);
        assert_eq!(clamp_hit(4), 5);
        assert_eq!(clamp_hit(5), 5);
        assert_eq!(clamp_hit(50), 50);
        assert_eq!(clamp_hit(95), 95);
        assert_eq!(clamp_hit(96), 95);
        assert_eq!(clamp_hit(1000), 95);
        assert_eq!(HitChance::new(BASE_HIT, -500, 0, 0, 0, 0, 0).chance, 5);
        assert_eq!(HitChance::new(BASE_HIT, 0, 500, 0, 0, 0, 0).chance, 95);
        let raw = BASE_HIT + COVER_SCRUB + FLANK_BONUS;
        assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, 0, 0, 0, 0).chance, clamp_hit(raw));
        // Aim and brace add up with the rest, and the result is clamped as before.
        let all = HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, 0, 0, AIM_BONUS, BRACE_MODIFIER);
        assert_eq!(all.chance, clamp_hit(raw + AIM_BONUS + BRACE_MODIFIER));
        assert_eq!(
            all.describe(),
            format!("{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}, aim +20, brace -20)", all.chance)
        );
        const { assert!(BASE_HIT + FLANK_BONUS + AIM_BONUS > MAX_HIT) };
        assert_eq!(HitChance::new(BASE_HIT, 0, FLANK_BONUS, 0, 0, AIM_BONUS, 0).chance, 95);
        assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, 0, 0, 0, 0, BRACE_MODIFIER).describe(), "30% to hit (base 75, cover -25, brace -20)");
        // Height adds up and clamps like the rest.
        assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, 0, -HEIGHT_BONUS, 0, 0, BRACE_MODIFIER).chance, 15);
        assert_eq!(HitChance::new(BASE_HIT, 0, FLANK_BONUS, HEIGHT_BONUS, 0, 0, 0).chance, 95);
    }

    #[test]
    fn attack_hit_and_miss() {
        // A low roll hits.
        let mut g = ada_next_to_blightling_a();
        g.test_force_rolls(&[3]);
        let msg = g.act(&Action::Attack { target: 4 }).unwrap();
        assert!(msg.contains("HIT"), "{msg}");
        assert_eq!(g.vitals(g.test_entity(4)).hp, 9);
        assert_eq!(g.vitals(g.test_entity(1)).ap, 1);

        // A roll of 99 misses: no damage, but the 2 AP are spent.
        let mut g = ada_next_to_blightling_a();
        g.test_force_rolls(&[99]);
        let msg = g.act(&Action::Attack { target: 4 }).unwrap();
        assert_eq!(msg, "Ada attacks Blightling a [4]: 75% to hit (base 75), roll 99, MISS. AP left: 1.");
        assert!(g.test_event_texts().last().unwrap().contains("MISS"));
        assert_eq!(g.vitals(g.test_entity(4)).hp, 12);
        assert_eq!(g.vitals(g.test_entity(1)).ap, 1);

        // The edge: a hit needs roll < chance.
        for (roll, hits) in [(74, true), (75, false)] {
            let mut g = ada_next_to_blightling_a();
            g.test_force_rolls(&[roll]);
            let msg = g.act(&Action::Attack { target: 4 }).unwrap();
            assert_eq!(msg.contains("HIT"), hits, "{msg}");
            assert_eq!(g.vitals(g.test_entity(4)).hp, if hits { 9 } else { 12 });
        }

        // Without forced rolls the seeded rng decides, and the same seed gives the same roll.
        let roll_text = || {
            let mut g = ada_next_to_blightling_a();
            g.act(&Action::Attack { target: 4 }).unwrap()
        };
        assert_eq!(roll_text(), roll_text());
    }

    #[test]
    fn rejection_reasons() {
        let reject = |g: &mut Game, action: &str| -> String {
            let err = g.test_rejection(action);
            assert!(err.starts_with(&format!("'{action}' is not a legal action now: ")), "{err}");
            assert!(err.ends_with(". Call the actions tool for the list."), "{err}");
            err
        };

        // Attack with 1 AP.
        let mut g = ada_next_to_blightling_a();
        g.test_force_rolls(&[0]);
        g.act(&Action::Attack { target: 4 }).unwrap();
        let err = reject(&mut g, "attack 4");
        assert!(err.contains("Ada has 1 AP, an attack needs 2"), "{err}");

        let mut g = Game::new(1);
        // An enemy out of sight: the same text as an unknown id, so nothing about it leaks.
        assert_eq!(g.sight(g.pos(g.test_entity(6))), Sight::Unseen);
        assert_eq!(
            reject(&mut g, "attack 6"),
            "'attack 6' is not a legal action now: no living unit in sight has id 6. Call the actions tool for the list."
        );
        // Attack on a target in sight, but out of Ada's range.
        place_in_sight(&mut g, 6, Hex::new(-5, 0));
        let err = reject(&mut g, "attack 6");
        assert!(err.contains("Blightling c [6] is out of range (distance 5, Ada's range 4)"), "{err}");
        // Attack on an own unit.
        assert_eq!(
            reject(&mut g, "attack 2"),
            "'attack 2' is not a legal action now: Brask [2] is on your side. Call the actions tool for the list."
        );
        // Unknown id.
        assert!(reject(&mut g, "attack 99").contains("no living unit in sight has id 99"));
        // Move off the map.
        assert!(reject(&mut g, "move 9 9").contains("(9, 9) is off the map"));
        // Move to a hex that is not adjacent.
        let err = reject(&mut g, "move 2 -2");
        assert!(err.contains("(2, -2) is not adjacent to Ada at (0, 0) (distance 2)"), "{err}");
        // Move onto rock.
        let spot = ORIGIN
            .neighbors()
            .into_iter()
            .find(|h| g.unit_at(*h).is_none())
            .expect("a free neighbor of Ada");
        g.test_set_terrain(spot, Terrain::Rock);
        assert!(reject(&mut g, &format!("move {} {}", spot.q, spot.r)).contains(&format!("{spot} is rock")));
        // Move onto a unit.
        assert!(reject(&mut g, "move 1 0").contains("(1, 0) is occupied by Brask"));
        // Move with 0 AP.
        g.test_set_ap(1, 0);
        assert!(reject(&mut g, "move 1 0").contains("Ada has 0 AP, a move needs 1"));
        // Nothing changed through the rejections.
        assert_eq!(g.vitals(g.test_entity(2)).hp, 10);
        assert_eq!(g.vitals(g.test_entity(6)).hp, 12);

        // The game-over error stays as it was.
        let mut g = Game::new(1);
        g.test_damage(2, 99);
        g.test_damage(3, 99);
        g.test_act("extract");
        assert_eq!(g.act(&Action::EndTurn), Err("The game is over: retreat.".to_string()));
    }

    #[test]
    fn rules_line_in_render() {
        let text = Game::new(1).render_text();
        let rules = text.lines().find(|l| l.starts_with("RULES:")).expect("a RULES line");
        assert!(rules.contains("an enemy within the attacker's range"), "{rules}");
        assert!(rules.contains("move = 1 AP to an adjacent passable free hex"), "{rules}");
        assert!(rules.contains("hit chance applies"), "{rules}");
        assert!(
            rules.contains(
                "card = 1 AP, play with 'play <card> [target]'; one-use item (see SUPPLY CACHES) = 1 AP, play it like a \
                 card; a unit draws up to 2 cards at the start of its turn; \
                 at the end of it the unit discards all unplayed cards if an awake enemy in sight is 6 hexes or less \
                 from it, otherwise it keeps them; a dormant enemy and a roaming apex are not awake;"
            ),
            "{rules}"
        );
        assert!(
            rules.ends_with(
                "unused AP is lost at the end of a turn; a squad unit's turn ends automatically when its AP reaches 0; \
                 exception: on a landing-zone hex it goes on at 0 AP when the unit started this turn outside the \
                 landing zone or the Brassback is dead (then use extract or end_turn); speed only sets the turn order; \
                 every unit has 3 AP (Steam Heart and the perk boiler each give 1 more) and an enemy moves up to 3 \
                 hexes per turn (a turned pilot with Steam Heart or boiler: 1 more for each)."
            ),
            "{rules}"
        );
        assert!(rules.contains("extract = 0 AP, squad only, on a landing-zone hex (L): the unit leaves the map for good;"));
        assert!(!text.contains("Rule: "));
        assert!(text.contains(
            "Goal: destroy the Brassback, then extract every living squad unit at the landing zone (L) with 'extract'. \
             The run ends when no squad unit is left on the map: VICTORY when the Brassback is dead and at least 1 \
             squad unit extracted, DEFEAT when all squad units are destroyed or turned, RETREAT (not a win) in all \
             other cases (at least 1 unit extracted or escaped). An escape does not count for VICTORY. Kills of other \
             enemies are optional: they give mutation.\n"
        ));
        let apex = text.lines().find(|l| l.starts_with("APEX: ")).expect("an APEX line");
        for part in ["the Brassback [10] (map 'A')", "within 4 hexes of it or when it is damaged", "does 2, 3 damage at mutation level 0, 1."] {
            assert!(apex.contains(part), "{part}: {apex}");
        }
        assert!(text.contains("\" scrub (cover: -25% to hit a unit on it)"));
        // The fog and alert rules, built from the constants.
        let vision = text.lines().find(|l| l.starts_with("VISION: ")).expect("a VISION line");
        assert!(vision.contains("at most 5 hexes from it and no rock (#) or ridge (^) lies strictly between them"), "{vision}");
        assert!(vision.contains("A squad unit can attack or jab only an enemy in sight."), "{vision}");
        let dormant = text.lines().find(|l| l.starts_with("DORMANT: ")).expect("a DORMANT line");
        assert!(dormant.contains("when a squad unit comes within 4 hexes of it"), "{dormant}");
        assert!(dormant.contains("or when it is damaged"), "{dormant}");
    }

    #[test]
    fn attack_not_adjacent_is_rejected() {
        let mut g = Game::new(1);
        let c = g.test_entity(6);
        assert!(g.pos(c).distance(ORIGIN) >= Game::ENEMY_MIN_DISTANCE);
        assert!(g.act(&Action::Attack { target: 6 }).is_err());
        assert!(g.act(&Action::Attack { target: 99 }).is_err());
        assert_eq!(g.vitals(g.active_unit()).ap, 3);
        assert_eq!(g.vitals(c).hp, 12);
    }

    #[test]
    fn attack_own_faction_is_rejected() {
        let mut g = Game::new(1);
        // Brask [2] stands next to Ada at (1, 0).
        assert_eq!(g.pos(g.test_entity(2)), Hex::new(1, 0));
        assert!(!g.legal_actions_raw().contains(&Action::Attack { target: 2 }));
        assert!(g.act(&Action::Attack { target: 2 }).is_err());
        assert_eq!(g.vitals(g.test_entity(2)).hp, 10);
        assert_eq!(g.vitals(g.active_unit()).ap, 3);
    }

    #[test]
    fn dead_unit_removed_from_order_and_map() {
        let mut g = Game::test_without_apex(1);
        assert_eq!(active_name(&g), "Ada");

        // Blightling a acts before Ada in the order: removing it must keep Ada active.
        g.test_place(4, Hex::new(-1, 0));
        g.test_set_hp(4, 3);
        g.test_force_rolls(&[0]);
        g.act(&Action::Attack { target: 4 }).unwrap();
        assert!(g.test_event_texts().contains(&"Blightling a is destroyed."));
        assert_eq!(active_name(&g), "Ada");
        assert_eq!(
            names_in_order(&g),
            ["Ada", "Blightling b", "Cog", "Blightling c", "Brask", "Blightling d", "Blightling e", "Blightling f"]
        );
        assert_eq!(g.unit_at(Hex::new(-1, 0)), None);
        assert_eq!(g.units.len(), 8);
        assert_eq!(g.kills(), 1);
        assert!(g.snapshot()["units"].as_array().unwrap().iter().all(|u| u["id"] != 4));
        assert_eq!(g.snapshot()["kills"], 1);
        let text = g.render_text();
        assert!(!text.contains("Blightling a"));
        let line = "\nENEMIES: 5 remain (goal: destroy the Brassback, then extract) | in sight: 0 | extracted: none\n";
        assert!(text.contains(line), "{text}");

        // Blightling c acts after Cog: it dies before its turn, so its turn is skipped.
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(active_name(&g), "Cog");
        let cog_pos = g.pos(g.active_unit());
        let spot = cog_pos.add(Hex::new(-1, 0));
        g.test_place(6, spot);
        g.test_set_hp(6, 2);
        g.test_force_rolls(&[0]);
        g.act(&Action::Attack { target: 6 }).unwrap();
        assert!(g.test_event_texts().contains(&"Blightling c is destroyed."));
        assert_eq!(g.unit_at(spot), None);
        assert_eq!(names_in_order(&g), ["Ada", "Blightling b", "Cog", "Brask", "Blightling d", "Blightling e", "Blightling f"]);

        g.act(&Action::EndTurn).unwrap();
        assert_eq!(active_name(&g), "Brask");
        assert!(!g.test_event_texts().iter().any(|t| t.contains("Blightling c's turn")));
        assert_eq!(g.outcome(), None);
        assert_eq!(g.kills(), 2);
    }

    /// Destroys Blightlings a, b and c outside the rules. This is not enough for a victory.
    fn three_kills(g: &mut Game) {
        for id in [4, 5, 6] {
            g.test_damage(id, 99);
        }
        assert_eq!(g.kills(), 3);
    }

    /// Destroys the apex outside the rules (also in a game of `Game::test_without_apex`).
    fn kill_apex(g: &mut Game) {
        if g.apex().is_some() {
            g.test_damage(APEX_ID, 99);
        }
        g.apex_alive = false;
    }

    #[test]
    fn extract_only_on_the_landing_zone() {
        let mut g = Game::new(1);
        g.test_clear_map();
        // Ada starts on (0, 0), a landing-zone hex: extract is listed right before end_turn.
        let raw = g.legal_actions_raw();
        assert_eq!(raw[raw.len() - 2..], [Action::Extract, Action::EndTurn]);
        let info = info_for(&g, "extract");
        assert_eq!((info.ap_cost, info.hit_chance), (0, None));
        assert_eq!(
            info.description,
            "Extract Ada at the landing zone: Ada leaves the map for good and the next unit acts. When no squad unit \
             is left on the map, the run ends: VICTORY if the Brassback is dead, otherwise RETREAT. The Brassback is \
             alive (RETREAT (not a win) if the run ended now)."
        );
        // Every landing-zone hex allows it; other hexes do not.
        for h in Game::landing_zone() {
            if g.unit_at(h).is_none() {
                g.test_place(1, h);
                assert!(g.legal_actions_raw().contains(&Action::Extract), "{h}");
            }
        }
        g.test_place(1, Hex::new(-3, 0));
        assert!(!g.legal_actions_raw().contains(&Action::Extract));
        assert_eq!(
            g.test_rejection("extract"),
            "'extract' is not a legal action now: Ada at (-3, 0) is not on the landing zone (L hexes on the map; the \
             nearest is 2 hexes away). Call the actions tool for the list."
        );
        assert_eq!(g.pos(g.test_entity(1)), Hex::new(-3, 0));
        // Enemies never extract, even on the landing zone.
        g.test_place(4, Hex::new(1, 1));
        g.test_make_active(4);
        assert!(!g.legal_actions_raw().contains(&Action::Extract));
        assert_eq!(g.illegal_reason(&Action::Extract), "Blightling a cannot extract");
        assert_ne!(ai::choose_action(&g), Action::Extract);
    }

    #[test]
    fn extract_removes_the_unit_and_passes_the_turn() {
        let mut g = Game::test_without_spitters(1);
        let first = g.events().len();
        let msg = g.test_act("extract");
        assert_eq!(msg, "Ada extracts at (0, 0) and leaves the planet. Extracted: Ada. The Brassback is alive.");
        assert!(g.entity_by_id(1).is_none());
        assert_eq!(g.unit_at(ORIGIN), None);
        assert!(!names_in_order(&g).contains(&"Ada"));
        assert_eq!(names_in_order(&g).len(), 9);
        // Blightling b (dormant) passes; Cog is next.
        assert_eq!(active_name(&g), "Cog");
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts[..2], [msg.as_str(), "Round 1: Cog's turn (3 AP)."]);
        assert_eq!(g.outcome(), None);
        // Gone from every view; the landing zone shows `L` again.
        let snap = g.snapshot();
        assert_eq!(snap["extracted"], serde_json::json!([1]));
        assert!(snap["units"].as_array().unwrap().iter().all(|u| u["id"] != 1));
        assert!(!snap["turn_order"].as_array().unwrap().contains(&serde_json::json!(1)));
        let text = g.render_text();
        assert!(!text.contains("  [1] Ada"), "{text}");
        assert!(text.contains("| extracted: Ada\n"), "{text}");
        assert_eq!(g.map_glyph(ORIGIN), 'L');
        // A new round: Ada does not come back.
        g.test_act("end_turn"); // Cog
        g.test_act("end_turn"); // Brask; round 2 starts.
        assert_eq!((g.round(), active_name(&g)), (2, "Cog"));
        // The parse round trip.
        assert_eq!(Action::parse("extract"), Ok(Action::Extract));
        assert_eq!(Action::Extract.to_string(), "extract");
        assert_eq!(Action::parse(&Action::Extract.to_string()), Ok(Action::Extract));
        assert!(Action::parse("extract 1").unwrap_err().contains("extract takes no arguments"));
        let json = serde_json::to_value(Action::Extract).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "extract" }));
        assert_eq!(serde_json::from_value::<Action>(json).unwrap(), Action::Extract);
        assert_eq!(Action::Extract.ap_cost(), 0);
    }

    #[test]
    fn victory_needs_a_dead_apex_and_extraction() {
        let mut g = Game::new(1);
        kill_apex(&mut g);
        // The kill alone does not end the game.
        assert_eq!(g.outcome(), None);
        assert!(g.test_event_texts().ends_with(&[
            "The Brassback is destroyed. Return to the landing zone.",
            "The squad collects 2 apex parts. Squad materials: minerals 0, bio material 0, apex parts 2."
        ]));
        assert!(g.render_text().contains("\nENEMIES: 8 remain (the Brassback is dead: extract to win) | in sight: 0"));
        assert!(
            info_for(&g, "extract").description.ends_with("The Brassback is dead (VICTORY if the run ended now).")
        );
        g.test_act("extract"); // Ada
        g.test_act("extract"); // Cog
        assert_eq!(g.outcome(), None);
        g.test_act("extract"); // Brask
        assert_eq!(g.outcome(), Some(Outcome::Victory));
        assert_eq!(
            g.test_event_texts().last(),
            Some(&"VICTORY: the Brassback is destroyed and 3 squad units extracted. Materials carried home: minerals 0, bio material 0, apex parts 2.")
        );
        assert!(g.legal_actions().is_empty());
        assert_eq!(g.act(&Action::EndTurn), Err("The game is over: victory.".to_string()));
        let text = g.render_text();
        assert!(text.starts_with("GAME OVER: VICTORY | round 1 | the Brassback is destroyed and 3 squad"), "{text}");
        assert!(!text.lines().any(|l| l.starts_with("THREATS")), "{text}");
        let snap = g.snapshot();
        assert_eq!(snap["outcome"], "victory");
        assert!(snap["active_unit"].is_null());
        assert_eq!(snap["extracted"], serde_json::json!([1, 3, 2]));
        assert_eq!(snap["threats"], serde_json::json!([]));

        // Units that died count as neither: one extracted unit is enough.
        let mut g = Game::new(1);
        kill_apex(&mut g);
        g.test_damage(2, 99);
        g.test_damage(3, 99);
        assert_eq!(g.outcome(), None);
        g.test_act("extract");
        assert_eq!(g.outcome(), Some(Outcome::Victory));
        assert_eq!(
            g.test_event_texts().last(),
            Some(&"VICTORY: the Brassback is destroyed and 1 squad unit extracted. Materials carried home: minerals 0, bio material 0, apex parts 2.")
        );
    }

    #[test]
    fn retreat_when_the_apex_is_alive() {
        // Three Blightling kills alone do not give a victory.
        let mut g = Game::new(1);
        three_kills(&mut g);
        for _ in 0..3 {
            g.test_act("extract");
        }
        assert_eq!(g.outcome(), Some(Outcome::Retreat));
        assert_eq!(Outcome::Retreat.to_string(), "retreat");
        assert_eq!(
            g.test_event_texts().last(),
            Some(
                &"RETREAT: 3 squad units extracted, but the Brassback is alive. A retreat is not a win. Materials \
                  carried home: minerals 0, bio material 3, apex parts 0."
            )
        );
        assert_eq!(g.act(&Action::EndTurn), Err("The game is over: retreat.".to_string()));
        assert!(g.render_text().starts_with("GAME OVER: RETREAT | round 1 | 3 squad units extracted, but the Brassback"));
        assert_eq!(g.snapshot()["outcome"], "retreat");
    }

    #[test]
    fn defeat_when_all_squad_dead() {
        for seed in [1, 2, 3, 7, 42] {
            let mut g = Game::new(seed);
            // Hunting enemies from the start, so they come to the squad.
            for id in 4..=9 {
                g.test_wake(id);
            }
            // Kills do not help: without an extracted unit, the loss of the squad is a defeat.
            if seed == 1 {
                three_kills(&mut g);
                kill_apex(&mut g);
            }
            assert!(g.snapshot()["outcome"].is_null());
            let mut turns = 0;
            while g.outcome().is_none() {
                g.act(&Action::EndTurn).unwrap();
                turns += 1;
                assert!(turns < 1000, "seed {seed}: no outcome after {turns} end_turn actions");
            }
            assert_eq!(g.outcome(), Some(Outcome::Defeat), "seed {seed}");
            assert!(g.units.iter().all(|e| g.unit(*e).faction == Faction::Enemy));
            assert!(g.legal_actions().is_empty());
            assert_eq!(g.act(&Action::EndTurn), Err("The game is over: defeat.".to_string()));
            assert!(g.render_text().starts_with("GAME OVER: DEFEAT"));
            assert_eq!(g.snapshot()["outcome"], "defeat");
            let texts = g.test_event_texts();
            for name in ["Ada", "Brask", "Cog"] {
                assert!(texts.contains(&format!("{name} is destroyed.").as_str()), "seed {seed}: {name}");
            }
        }
    }

    #[test]
    fn replay_is_deterministic() {
        // Seed 99 with an extra ridge next to Ada, so the script climbs at least once. All enemies
        // hunt from the start, so the fight comes to the squad.
        let setup = || {
            let mut g = Game::new(99);
            let here = g.pos(g.test_entity(1));
            let spot = here
                .neighbors()
                .into_iter()
                .find(|h| g.map.is_passable(*h) && g.unit_at(*h).is_none())
                .expect("a free neighbor of Ada");
            g.test_set_terrain(spot, Terrain::Ridge);
            for id in 4..=9 {
                g.test_wake(id);
            }
            g
        };
        // A fixed policy: attack when possible; then climb when possible; on even steps play a
        // card when possible; otherwise cycle through the legal actions (never an extract).
        let mut a = setup();
        let mut script = Vec::new();
        for step in 0..300usize {
            if a.outcome().is_some() {
                break;
            }
            let legal: Vec<Action> = a.legal_actions_raw().into_iter().filter(|x| *x != Action::Extract).collect();
            let find = |pred: fn(&Action) -> bool| legal.iter().find(|x| pred(x)).cloned();
            let action = find(|x| matches!(x, Action::Attack { .. }))
                .or_else(|| find(|x| matches!(x, Action::Climb { .. })))
                .or_else(|| if step % 2 == 0 { find(|x| matches!(x, Action::Play { .. })) } else { None })
                .unwrap_or_else(|| legal[step % legal.len()].clone());
            a.act(&action).unwrap();
            script.push(action);
        }
        assert!(script.len() > 20);
        // Cards and climbs are part of the replay.
        assert!(script.iter().any(|x| matches!(x, Action::Play { .. })), "{script:?}");
        assert!(script.iter().any(|x| matches!(x, Action::Climb { .. })), "{script:?}");
        assert!(a.events().iter().any(|e| e.text.contains(" climbs onto the ridge at ")));
        // Rolls are involved: both hits and misses happened.
        assert!(a.events().iter().any(|e| e.text.contains(", HIT for ")));
        assert!(a.events().iter().any(|e| e.text.contains(", MISS.")));

        let mut b = setup();
        for action in &script {
            b.act(action).unwrap();
        }
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.events(), b.events());
        assert_eq!(a.render_text(), b.render_text());
    }

    /// A scripted expedition: mine an adjacent rock when possible, then attack when possible; in
    /// rounds 1-3 walk away from (0, 0) (the legal move that ends farthest from it, first in list
    /// order on a tie), later walk back toward it and extract on the landing zone. Ends the turn
    /// when no move gets farther (or closer).
    fn expedition_policy(g: &Game) -> Action {
        let legal = g.legal_actions_raw();
        if let Some(a) = legal.iter().find(|a| matches!(a, Action::Mine { .. } | Action::Attack { .. })) {
            return a.clone();
        }
        let outbound = g.round() <= 3;
        if !outbound && legal.contains(&Action::Extract) {
            return Action::Extract;
        }
        let d = g.pos(g.active_unit()).distance(ORIGIN);
        let moves = legal.iter().filter_map(|a| match a {
            Action::Move { to } => Some(*to),
            _ => None,
        });
        let to = if outbound {
            moves.filter(|to| to.distance(ORIGIN) > d).min_by_key(|to| Reverse(to.distance(ORIGIN)))
        } else {
            moves.filter(|to| to.distance(ORIGIN) < d).min_by_key(|to| to.distance(ORIGIN))
        };
        to.map_or(Action::EndTurn, |to| Action::Move { to })
    }

    #[test]
    fn replay_under_fog_with_moves_mine_and_extract() {
        // Seed 5 without the apex (dormant enemies, fog), plus a rock next to Ada on the landing zone.
        let setup = || {
            let mut g = Game::test_without_apex(5);
            g.test_set_terrain(Hex::new(0, -1), Terrain::Rock);
            g
        };
        let mut a = setup();
        let mut script = Vec::new();
        let mut mined_under_fog = false;
        for _ in 0..400 {
            if a.outcome().is_some() {
                break;
            }
            let action = expedition_policy(&a);
            if matches!(action, Action::Mine { .. }) {
                let hidden = a.units.iter().filter(|e| a.unit(**e).faction == Faction::Enemy && !a.in_sight(**e)).count();
                mined_under_fog |= hidden > 0;
            }
            a.act(&action).unwrap_or_else(|e| panic!("{action}: {e}"));
            script.push(action);
        }
        assert!(mined_under_fog, "{script:?}");
        assert!(script.iter().any(|x| matches!(x, Action::Move { .. })), "{script:?}");
        assert!(script.contains(&Action::Extract), "{script:?}");
        assert!(a.extracted().len() >= 2, "{:?}", a.extracted());
        // The squad walked out of the starting view and back: some hexes are only remembered.
        let snap = a.snapshot();
        let tiles = snap["tiles"].as_array().unwrap();
        assert!(tiles.iter().any(|t| t["visibility"] == "remembered"));

        let mut b = setup();
        for action in &script {
            b.act(action).unwrap();
        }
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.events(), b.events());
        assert_eq!(a.render_text(), b.render_text());
        assert_eq!(a.rng.clone().next_u64(), b.rng.clone().next_u64());
    }

    /// How soon a simple squad meets the enemy: each squad unit attacks when it can, else steps
    /// (move, or climb onto a ridge) along a shortest path toward the nearest enemy (positions read
    /// directly, fog ignored), else ends its turn. Returns the round in which the first enemy woke,
    /// or `None` if none woke within `max_round` rounds.
    fn rounds_to_first_wake(seed: u64, max_round: u32) -> Option<u32> {
        let mut g = Game::new(seed);
        loop {
            if g.test_dormant_ids().len() < Game::ENEMIES.len() + SPITTERS.len() {
                return Some(g.round());
            }
            if g.outcome().is_some() || g.round() > max_round {
                return None;
            }
            let me = g.active_unit();
            let here = g.pos(me);
            let legal = g.legal_actions_raw();
            let action = legal.iter().find(|a| matches!(a, Action::Attack { .. })).cloned().unwrap_or_else(|| {
                let occupied: BTreeSet<Hex> = g.units.iter().map(|e| g.pos(*e)).collect();
                let nearest = g
                    .units
                    .iter()
                    .filter(|e| g.unit(**e).faction == Faction::Enemy)
                    .map(|e| g.pos(*e))
                    .min_by_key(|h| (h.distance(here), *h));
                let targets: Vec<Hex> = nearest.into_iter().collect();
                ai::first_step_toward(&g.map, here, &occupied, &targets)
                    .map(|to| if g.map.is_high(to) && !g.map.is_high(here) { Action::Climb { to } } else { Action::Move { to } })
                    .filter(|a| legal.contains(a))
                    .unwrap_or(Action::EndTurn)
            });
            g.act(&action).unwrap();
        }
    }

    #[test]
    fn scripted_squad_reaches_an_enemy() {
        let rounds: Vec<(u64, Option<u32>)> = (1..=20).map(|seed| (seed, rounds_to_first_wake(seed, 12))).collect();
        let woke = rounds.iter().filter(|(_, r)| r.is_some()).count();
        println!("first enemy woken within 12 rounds in {woke} of 20 seeds: {rounds:?}");
        // The map is not too large to ever reach an enemy.
        assert!(woke >= 15, "{rounds:?}");
    }

    // ----- Fog of war and dormant enemies -----

    /// The JSON tile of hex `h`.
    fn tile_json(g: &Game, h: Hex) -> serde_json::Value {
        let snap = g.snapshot();
        snap["tiles"].as_array().unwrap().iter().find(|t| t["q"] == h.q && t["r"] == h.r).cloned().expect("a tile")
    }

    #[test]
    fn fog_hides_enemies_out_of_sight() {
        let mut g = Game::test_without_apex(1);
        g.test_clear_map();
        // Blightling a 7 hexes west of Ada: out of sight (range 5) and out of alert range.
        let far = Hex::new(-7, 0);
        g.test_place(4, far);
        let a = g.test_entity(4);
        assert_eq!(g.sight(far), Sight::Unseen);
        assert!(g.is_dormant(a));

        let text = g.render_text();
        assert!(!map_cells(&text).contains('a'), "{text}");
        assert!(!text.contains("Blightling a"), "{text}");
        // Six hidden enemies in the order, then the note.
        let order = turn_order_line(&text);
        assert_eq!(order.split("; still to act: ").next().unwrap().matches("unknown enemy").count(), 6, "{order}");
        let line = "\nENEMIES: 6 remain (goal: destroy the Brassback, then extract) | in sight: 0 | extracted: none\n";
        assert!(text.contains(line), "{text}");
        assert!(text.contains("  No enemy in sight.\n"), "{text}");
        assert!(text.contains("  ? 6 more enemies out of sight ('unknown enemy' in the turn order)\n"), "{text}");
        assert!(!action_texts(&g).iter().any(|t| t.ends_with(" 4")), "{:?}", action_texts(&g));
        let snap = g.snapshot();
        assert!(snap["units"].as_array().unwrap().iter().all(|u| u["id"].as_u64() <= Some(3)));
        assert_eq!(snap["threats"], serde_json::json!([]));
        assert_eq!(snap["turn_order"].as_array().unwrap().iter().filter(|x| x.is_null()).count(), 6);
        assert_eq!((snap["enemies_remaining"].as_u64(), snap["hidden_enemies"].as_u64()), (Some(6), Some(6)));
        assert!(!snap.to_string().contains("\"id\":4"), "{snap}");
        let tile = tile_json(&g, far);
        assert_eq!(tile["visibility"], "unseen");
        assert!(tile.get("terrain").is_none(), "{tile}");

        // Ada walks west: a is 5 hexes away, in sight, still outside alert range (dormant).
        g.test_place(1, Hex::new(-2, 0));
        assert_eq!(g.sight(far), Sight::Visible);
        assert!(g.is_dormant(a));
        let text = g.render_text();
        assert_eq!(map_cells(&text).matches('a').count(), 1, "{text}");
        assert!(text.contains("  [4] Blightling a Enemy"), "{text}");
        assert!(threat_line(&text, "Blightling a [4]").contains(": dormant, does nothing on its turn;"), "{text}");
        // Blightling a acted before Ada this round: it is listed as done.
        let order = turn_order_line(&text);
        assert!(order.starts_with("Turn order (next to act first): * Ada [1] > "), "{order}");
        assert!(order.contains(" (acted: Blightling a [4]; still to act: "), "{order}");
        assert_eq!(order.split("; still to act: ").next().unwrap().matches("unknown enemy").count(), 5, "{order}");
        assert!(
            text.contains(
                "\nENEMIES: 6 remain: 1 in sight, 5 out of sight (goal: destroy the Brassback, then extract) | in sight: \
                 1 | extracted: none\n"
            ),
            "{text}"
        );
        let snap = g.snapshot();
        let unit = snap["units"].as_array().unwrap().iter().find(|u| u["id"] == 4).cloned().expect("a in units");
        assert_eq!((unit["pos"]["q"].as_i64(), unit["pos"]["r"].as_i64()), (Some(-7), Some(0)), "{unit}");
        assert_eq!(snap["turn_order"][0], 4);
        assert_eq!((snap["enemies_remaining"].as_u64(), snap["hidden_enemies"].as_u64()), (Some(6), Some(5)));
        assert_eq!(threat_json(&g, 4)["dormant"], true);
        assert_eq!(tile_json(&g, far)["visibility"], "visible");

        // Ada walks back: the hex is remembered, a is hidden again.
        g.test_place(1, ORIGIN);
        assert_eq!(g.sight(far), Sight::Remembered);
        assert_eq!(g.map_glyph(far), Terrain::Plain.remembered_glyph());
        let text = g.render_text();
        assert!(!text.contains("Blightling a"), "{text}");
        assert!(!map_cells(&text).contains('a'), "{text}");
        let tile = tile_json(&g, far);
        assert_eq!((tile["visibility"].as_str(), tile["terrain"].as_str()), (Some("remembered"), Some("plain")));
        assert!(!g.snapshot().to_string().contains("\"id\":4"));
        // The landing zone is always marked.
        assert_eq!(tile_json(&g, ORIGIN)["landing"], true);
        assert!(tile_json(&g, far).get("landing").is_none());
    }

    #[test]
    fn hidden_enemy_moves_are_not_logged() {
        // Blightling a hunts from 10 hexes away: its round-2 turn (3 steps) stays out of sight.
        let mut g = Game::new(1);
        g.test_clear_map();
        g.test_place(4, Hex::new(-10, 0));
        g.test_wake(4);
        let first = g.events().len();
        while g.round() < 2 || active_name(&g) != "Ada" {
            g.act(&Action::EndTurn).unwrap();
        }
        let a = g.test_entity(4);
        assert_eq!(g.pos(a), Hex::new(-7, 0));
        assert!(!g.in_sight(a));
        assert!(!g.events()[first..].iter().any(|e| e.text.contains("Blightling a")), "{:?}", g.test_event_texts());

        // Its next turn ends in sight: those moves are logged.
        let first = g.events().len();
        while g.round() < 3 || active_name(&g) != "Ada" {
            g.act(&Action::EndTurn).unwrap();
        }
        assert!(g.in_sight(a));
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert!(texts.iter().any(|t| t.starts_with("Blightling a moves to (-4, 0).")), "{texts:?}");
    }

    #[test]
    fn dormant_enemy_does_nothing_until_the_squad_comes_near() {
        let mut g = Game::new(1);
        g.test_clear_map();
        // Blightling b 5 hexes from Ada and Cog, 6 from Brask: in sight, outside ALERT_RANGE.
        let spot = Hex::new(-5, 0);
        g.test_place(5, spot);
        let b = g.test_entity(5);
        assert!(g.is_dormant(b) && g.in_sight(b));
        let first = g.events().len();
        while g.round() < 4 {
            g.act(&Action::EndTurn).unwrap();
        }
        // Three rounds: no move, no AP, nothing logged.
        assert_eq!(g.pos(b), spot);
        assert_eq!(g.vitals(b).ap, 0);
        assert!(g.is_dormant(b));
        assert!(!g.events()[first..].iter().any(|e| e.text.contains("Blightling")), "{:?}", g.test_event_texts());

        // Ada steps to distance 4 (= ALERT_RANGE): b wakes at once.
        assert_eq!(active_name(&g), "Ada");
        g.test_act("move -1 0");
        assert!(!g.is_dormant(b));
        // Only the event of a newer track of the Brassback can come after it.
        let last = g.test_event_texts().into_iter().rfind(|t| !t.contains(" finds tracks "));
        assert_eq!(last, Some("Blightling b [5] at (-5, 0) notices the squad and starts hunting."));
        assert_eq!(g.statuses(b), ["hunting"]);
        assert!(!threat_line(&g.render_text(), "Blightling b [5]").contains("dormant"));

        // Ada walks back out of alert range: b keeps hunting and comes closer on its turn.
        g.test_act("move 0 0");
        assert_eq!(spot.distance(ORIGIN), Game::ALERT_RANGE + 1);
        g.act(&Action::EndTurn).unwrap(); // Ada; then b acts.
        assert!(!g.is_dormant(b));
        assert_eq!(g.pos(b).distance(ORIGIN), 2, "3 steps toward the squad");
        assert!(g.test_event_texts().iter().any(|t| t.starts_with("Blightling b moves to ")));
    }

    #[test]
    fn dormant_enemy_wakes_when_damaged() {
        let mut g = Game::test_without_spitters(1);
        g.test_clear_map();
        // Distance 4 from Ada: within her range; dormant again after the alert woke it.
        g.test_place(5, Hex::new(-4, 0));
        let b = g.test_entity(5);
        assert!(!g.is_dormant(b));
        g.test_set_dormant(5);
        assert_eq!(g.test_dormant_ids(), [4, 5, 6, 7, 8, 9]);
        g.test_force_rolls(&[0]);
        let msg = g.test_act("attack 5");
        assert!(msg.contains("HIT for 3 damage"), "{msg}");
        assert!(!g.is_dormant(b));
        assert!(g.test_event_texts().contains(&"Blightling b [5] at (-4, 0) is hit and starts hunting."));
        assert_eq!(g.test_dormant_ids(), [4, 6, 7, 8, 9]);
        // Waking uses no rng: the dormant rule is independent of the seed's rolls.
        let mut g2 = Game::new(1);
        let rng_before = g2.rng.clone();
        g2.test_clear_map();
        g2.test_place(5, Hex::new(-4, 0));
        assert_eq!(rng_before.clone().next_u64(), g2.rng.clone().next_u64());
    }

    #[test]
    fn parse_roundtrip() {
        let texts = [
            "move 1 -1",
            "climb 1 -1",
            "attack 4",
            "end_turn",
            "play aim",
            "play brace",
            "play jab 4",
            "play harpoon 10",
            "play patch 2",
            "salvage",
            "absorb",
            "repair",
            "extract",
        ];
        for s in texts {
            assert_eq!(Action::parse(s).unwrap().to_string(), s);
        }
        assert_eq!(Action::parse("move (1, -1)").unwrap(), Action::Move { to: Hex::new(1, -1) });
        assert_eq!(Action::parse("climb 1 -1").unwrap(), Action::Climb { to: Hex::new(1, -1) });
        assert_eq!(Action::parse("climb (1, -1)").unwrap(), Action::Climb { to: Hex::new(1, -1) });
        assert_eq!(Action::Climb { to: ORIGIN }.ap_cost(), Action::CLIMB_AP);
        assert_eq!(Action::CLIMB_AP, 2);
        assert_eq!(Action::parse("attack [4]").unwrap(), Action::Attack { target: 4 });
        assert!(Action::parse("attack a").is_err());
        for s in ["fly 1 2", "fly 1 1"] {
            let err = Action::parse(s).unwrap_err();
            assert!(
                err.contains(
                    "move, climb, mine, flank, go, march, attack, play, salvage, search, absorb, repair, mutate, extract, escape, \
                     end_turn"
                ),
                "{err}"
            );
            assert!(err.contains("'climb 1 -1'"), "{err}");
            assert!(err.contains("'mine 1 -1'"), "{err}");
        }
        // A climb needs two coordinates; the error gives an example.
        for s in ["climb 1", "climb", "climb 1 2 3"] {
            let err = Action::parse(s).unwrap_err();
            assert!(err.contains("Use 'climb <q> <r>'") && err.contains("e.g. 'climb 1 -1'"), "{s}: {err}");
        }
        let err = Action::parse("climb x 1").unwrap_err();
        assert!(err.starts_with("bad q value: x. Use 'climb <q> <r>'"), "{err}");

        assert_eq!(Action::parse("play aim").unwrap(), Action::Play { card: Card::Aim, target: None });
        assert_eq!(Action::parse("play brace").unwrap(), Action::Play { card: Card::Brace, target: None });
        assert_eq!(Action::parse("play jab [4]").unwrap(), Action::Play { card: Card::Jab, target: Some(4) });
        // Jab without a target parses; act rejects it with a reason.
        assert_eq!(Action::parse("play jab").unwrap(), Action::Play { card: Card::Jab, target: None });
        let err = Action::parse("play fly").unwrap_err();
        assert!(err.contains("aim, brace, jab"), "{err}");
        assert!(Action::parse("play").unwrap_err().contains("aim, brace, jab"));
        assert!(Action::parse("play jab x").unwrap_err().contains("bad unit id"));
        assert!(Action::parse("play aim 4").unwrap_err().contains("aim takes no target"));
        assert!(Action::parse("play jab 4 5").is_err());

        // The JSON form round-trips too.
        let jab = Action::Play { card: Card::Jab, target: Some(4) };
        let json = serde_json::to_value(&jab).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "play", "card": "jab", "target": 4 }));
        assert_eq!(serde_json::from_value::<Action>(json).unwrap(), jab);
        let climb = Action::Climb { to: Hex::new(1, -1) };
        let json = serde_json::to_value(&climb).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "climb", "to": { "q": 1, "r": -1 } }));
        assert_eq!(serde_json::from_value::<Action>(json).unwrap(), climb);
    }

    // ----- Cards -----

    const AIM: Action = Action::Play { card: Card::Aim, target: None };
    const BRACE: Action = Action::Play { card: Card::Brace, target: None };

    /// (hand, draw pile, discard pile) sizes of squad unit `id`.
    fn pile_sizes(g: &Game, id: u32) -> (usize, usize, usize) {
        let d = g.test_deck(id);
        (d.hand.len(), d.draw.len(), d.discard.len())
    }

    fn sorted(cards: &[Card]) -> Vec<Card> {
        let mut v = cards.to_vec();
        v.sort();
        v
    }

    fn jab_4_info(g: &Game) -> ActionInfo {
        g.legal_actions().into_iter().find(|a| a.action == "play jab 4").expect("play jab 4 is legal")
    }

    #[test]
    fn starting_decks() {
        for seed in [1, 2, 3, 7, 42] {
            let g = Game::new(seed);
            for (id, deck) in [(1, cards::ADA_DECK), (2, cards::BRASK_DECK), (3, cards::COG_DECK)] {
                let d = g.test_deck(id);
                assert_eq!(d.all_cards(), sorted(&deck), "seed {seed}, unit {id}");
                assert_eq!(d.all_cards().len(), 6);
                assert!(d.discard.is_empty() && !d.aimed && !d.braced, "seed {seed}, unit {id}");
            }
            // Ada drew at the start of her first turn; Brask and Cog have not had a turn yet.
            assert_eq!(pile_sizes(&g, 1), (HAND_SIZE, 4, 0), "seed {seed}");
            assert_eq!(pile_sizes(&g, 2), (0, 6, 0), "seed {seed}");
            assert_eq!(pile_sizes(&g, 3), (0, 6, 0), "seed {seed}");
            for id in [4, 5, 6] {
                assert!(g.deck(g.test_entity(id)).is_none(), "seed {seed}: enemy {id} has a deck");
            }
        }
        // The given mix: Ada aim x3, jab x2, brace x1; Brask brace x3, jab x2, aim x1; Cog 2 of each.
        use Card::{Aim, Brace, Jab};
        assert_eq!(sorted(&cards::ADA_DECK), [Aim, Aim, Aim, Brace, Jab, Jab]);
        assert_eq!(sorted(&cards::BRASK_DECK), [Aim, Brace, Brace, Brace, Jab, Jab]);
        assert_eq!(sorted(&cards::COG_DECK), [Aim, Aim, Brace, Brace, Jab, Jab]);
    }

    #[test]
    fn deck_shuffle_deterministic() {
        // Decks of the living squad units.
        let decks = |g: &Game| -> Vec<Deck> {
            (1..=3).filter_map(|id| g.entity_by_id(id)).filter_map(|e| g.deck(e).cloned()).collect()
        };
        for seed in [1, 2, 3, 7, 42] {
            assert_eq!(decks(&Game::new(seed)), decks(&Game::new(seed)), "seed {seed}");
        }
        // The shuffle is real: Ada's hand order differs between some of the seeds 1, 2 and 3.
        let hands: Vec<Vec<Card>> = [1, 2, 3].into_iter().map(|s| Game::new(s).test_deck(1).hand.clone()).collect();
        assert!(hands.iter().any(|h| *h != hands[0]), "{hands:?}");

        // The same actions give the same piles later on, reshuffles included.
        // Policy: play a card when possible, else end the turn.
        // A dormant enemy in sight, so unplayed cards are discarded and the piles cycle.
        let play = |seed: u64| {
            let mut g = Game::new(seed);
            enemy_in_sight_far(&mut g);
            for _ in 0..80 {
                if g.outcome().is_some() {
                    break;
                }
                let legal = g.legal_actions_raw();
                let action = legal.iter().find(|a| matches!(a, Action::Play { .. })).unwrap_or(&Action::EndTurn).clone();
                g.act(&action).unwrap();
            }
            (decks(&g), g.events().to_vec())
        };
        let first = play(3);
        assert_eq!(first, play(3));
        assert!(first.1.iter().any(|e| e.text.contains("discarded cards into a new draw pile")));
    }

    #[test]
    fn draw_at_turn_start() {
        // Blightling a next to Ada, so a jab is possible too.
        let mut g = ada_next_to_blightling_a();
        assert_eq!(pile_sizes(&g, 1), (2, 4, 0));
        let hand = card_keys(&g.test_deck(1).hand);
        assert!(g.test_event_texts().contains(&format!("Ada draws {hand}. Hand: {hand}.").as_str()));

        let play = g.legal_actions_raw().into_iter().find(|a| matches!(a, Action::Play { .. })).expect("a card to play");
        let Action::Play { card, .. } = play else { unreachable!() };
        let kept = {
            let mut hand = g.test_deck(1).hand.clone();
            hand.remove(hand.iter().position(|c| *c == card).unwrap());
            hand[0]
        };
        g.act(&play).unwrap();
        let next_draws = g.test_deck(1).draw[..2].to_vec();
        g.act(&Action::EndTurn).unwrap();
        // The unplayed card went to the discard pile at the end of the turn, after the played one.
        assert_eq!(pile_sizes(&g, 1), (0, 4, 2));
        assert_eq!(g.test_deck(1).discard, [card, kept]);
        let discard_event = format!("Ada discards the unplayed hand (Blightling a [4] is awake, 1 hex away): {kept}.");
        assert!(g.test_event_texts().contains(&discard_event.as_str()), "{:?}", g.test_event_texts());

        // Cog and Brask end their turns; round 2 starts with Blightling a, then Ada.
        g.act(&Action::EndTurn).unwrap();
        g.act(&Action::EndTurn).unwrap();
        assert_eq!((g.round(), active_name(&g)), (2, "Ada"));
        assert_eq!(pile_sizes(&g, 1), (2, 2, 2));
        // A fresh hand of 2: the next two cards of the draw pile.
        let d = g.test_deck(1);
        assert_eq!(d.hand, next_draws);
        let hand = card_keys(&d.hand);
        let expected = format!("Ada draws {hand}. Hand: {hand}.");
        assert!(g.events().iter().any(|e| e.round == 2 && e.text == expected), "{:?}", g.test_event_texts());
        // Cog and Brask drew at the start of their first turns and discarded the unplayed
        // cards at the end of them.
        assert_eq!(pile_sizes(&g, 3), (0, 4, 2));
        assert_eq!(pile_sizes(&g, 2), (0, 4, 2));
        assert!(g.test_event_texts().iter().any(|t| t.starts_with("Cog draws ")));
        assert!(g.test_event_texts().iter().any(|t| t.starts_with("Cog discards the unplayed hand (Blightling ")));
    }

    #[test]
    fn reshuffle_when_draw_pile_empty() {
        let mut g = Game::new(1);
        // Cog acts after Ada: an empty draw pile and 3 discarded cards.
        g.test_set_piles(3, &[], &[], &[Card::Aim, Card::Jab, Card::Brace]);
        let first = g.events().len();
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(active_name(&g), "Cog");
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        let shuffle = texts.iter().position(|t| *t == "Cog shuffles 3 discarded cards into a new draw pile.");
        let shuffle = shuffle.unwrap_or_else(|| panic!("no shuffle event: {texts:?}"));
        assert_eq!(pile_sizes(&g, 3), (2, 1, 0));
        let d = g.test_deck(3);
        assert_eq!(d.all_cards(), [Card::Aim, Card::Brace, Card::Jab]);
        let hand = card_keys(&d.hand);
        // The draw event comes right after the shuffle event.
        assert_eq!(texts[shuffle + 1], format!("Cog draws {hand}. Hand: {hand}."));

        // Both piles empty: nothing is drawn and no draw event is logged.
        g.test_set_piles(2, &[], &[], &[]);
        let first = g.events().len();
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b; then Brask.
        assert_eq!(active_name(&g), "Brask");
        assert_eq!(pile_sizes(&g, 2), (0, 0, 0));
        assert!(
            !g.events()[first..].iter().any(|e| e.text.starts_with("Brask draws") || e.text.starts_with("Brask shuffles"))
        );
    }

    #[test]
    fn play_aim() {
        let mut g = ada_next_to_blightling_a();
        g.test_set_hand(1, &[Card::Aim, Card::Aim]);
        let (ada, a) = (g.test_entity(1), g.test_entity(4));
        let info = g.legal_actions().into_iter().find(|i| i.action == "play aim").expect("play aim is legal");
        assert_eq!((info.ap_cost, info.hit_chance), (1, None));
        assert_eq!(info.description, Card::Aim.rules_text());

        let msg = g.test_act("play aim");
        assert_eq!(msg, "Ada plays Aim: +20 to hit on the next attack, jab or harpoon of Ada this turn. AP left: 2.");
        assert_eq!(g.test_event_texts().last(), Some(&msg.as_str()));
        assert_eq!(g.vitals(ada).ap, 2);
        let hit = g.hit_chance(ada, a);
        assert_eq!((hit.aim, hit.chance), (AIM_BONUS, 95));
        let desc = attack_4_description(&g);
        assert!(desc.contains("95% to hit (base 75, aim +20)."), "{desc}");
        assert!(g.test_deck(1).aimed);
        assert_eq!((g.test_deck(1).hand.as_slice(), g.test_deck(1).discard.as_slice()), (&[Card::Aim][..], &[Card::Aim][..]));
        assert!(g.render_text().contains("status: aimed\n"));

        // A second aim while aimed: not listed and rejected.
        assert!(!g.legal_actions_raw().contains(&AIM));
        let err = g.test_rejection("play aim");
        assert!(err.contains("Ada is already aimed"), "{err}");

        // One attack uses up the aim.
        g.test_force_rolls(&[0]);
        let msg = g.test_act("attack 4");
        assert!(msg.contains("95% to hit (base 75, aim +20), roll 0, HIT for 3 damage."), "{msg}");
        assert!(!g.test_deck(1).aimed);
        assert_eq!(g.hit_chance(ada, a).aim, 0);

        // An aim that was not used is gone after end_turn.
        let mut g = ada_next_to_blightling_a();
        g.test_set_hand(1, &[Card::Aim, Card::Jab]);
        g.test_act("play aim");
        g.test_act("end_turn");
        assert!(!g.test_deck(1).aimed);
        assert_eq!(g.hit_chance(g.test_entity(1), g.test_entity(4)).aim, 0);
    }

    #[test]
    fn play_brace() {
        let mut g = Game::new(1);
        // Blightling b next to Ada only (Brask and Cog are 2 hexes away, Blightling a is not next to
        // Ada). Rock on (-1, 1), so b cannot step next to Cog instead.
        g.test_place(5, Hex::new(-1, 0));
        g.test_set_terrain(Hex::new(-1, 1), Terrain::Rock);
        g.test_set_hand(1, &[Card::Brace, Card::Jab]);
        let (ada, b) = (g.test_entity(1), g.test_entity(5));
        assert_eq!(g.hit_chance(b, ada).chance, 75);
        assert_eq!(
            jab_info_description(&g, 5),
            "Jab Blightling b [5] at (-1, 0), distance 1, HP 12/12, 1 damage, 75% to hit (base 75)."
        );

        let msg = g.test_act("play brace");
        assert_eq!(msg, "Ada plays Brace: attacks on Ada get -20 to hit until Ada's next turn. AP left: 2.");
        assert!(g.test_deck(1).braced);
        assert!(!g.legal_actions_raw().contains(&BRACE));
        let hit = g.hit_chance(b, ada);
        assert_eq!((hit.brace, hit.chance), (BRACE_MODIFIER, 55));
        // Brace changes only attacks on Ada: Ada's own jab is unchanged.
        assert_eq!(g.hit_chance(ada, b).brace, 0);
        assert!(g.render_text().contains("status: braced\n"));
        assert_eq!(g.snapshot()["units"][0]["statuses"], serde_json::json!(["braced"]));

        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada; then Blightling b attacks Ada.
        // Brace lasts past the end of Ada's turn.
        assert!(g.test_deck(1).braced);
        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Ada [1]: ")).expect("b attacks Ada");
        assert_eq!(*attack, "Blightling b attacks Ada [1]: 55% to hit (base 75, brace -20), roll 99, MISS. AP left: 1.");
        assert!(g.test_deck(1).braced);

        // Cog, Brask, round 2: Ada's turn starts and the brace ends.
        g.act(&Action::EndTurn).unwrap();
        g.act(&Action::EndTurn).unwrap();
        assert_eq!((g.round(), active_name(&g)), (2, "Ada"));
        assert!(!g.test_deck(1).braced);
        assert_eq!(g.hit_chance(b, ada).brace, 0);
        assert!(g.legal_actions_raw().contains(&BRACE) || !g.test_deck(1).hand.contains(&Card::Brace));
    }

    fn jab_info_description(g: &Game, target: u32) -> String {
        let action = format!("play jab {target}");
        g.legal_actions().into_iter().find(|a| a.action == action).expect("the jab is legal").description
    }

    #[test]
    fn play_jab() {
        // A low roll hits for 1 damage.
        let mut g = ada_next_to_blightling_a();
        g.test_set_hand(1, &[Card::Jab, Card::Jab]);
        let a = g.test_entity(4);
        let info = jab_4_info(&g);
        assert_eq!(info.ap_cost, 1);
        assert_eq!(
            info.description,
            "Jab Blightling a [4] at (-1, 0), distance 1, HP 12/12, 1 damage, 75% to hit (base 75)."
        );
        assert_eq!(info.hit_chance, Some(75));
        // Two jab cards, one target: listed once.
        assert_eq!(g.legal_actions().iter().filter(|i| i.action.starts_with("play jab")).count(), 1);
        g.test_force_rolls(&[42]);
        let msg = g.test_act("play jab 4");
        assert_eq!(
            msg,
            "Ada jabs Blightling a [4]: 75% to hit (base 75), roll 42, HIT for 1 damage. Blightling a HP 11/12. AP left: 2."
        );
        assert!(msg.contains("jabs") && msg.contains("HIT for 1 damage"));
        assert_eq!(g.vitals(a).hp, 11);

        // Roll 99 misses: no damage, but the AP is spent.
        g.test_force_rolls(&[99]);
        let msg = g.test_act("play jab 4");
        assert!(msg.contains("roll 99, MISS. AP left: 1."), "{msg}");
        assert_eq!(g.vitals(a).hp, 11);
        assert_eq!(g.vitals(g.test_entity(1)).ap, 1);
        assert_eq!(pile_sizes(&g, 1), (0, 4, 2));
        assert!(!g.legal_actions_raw().iter().any(|x| matches!(x, Action::Play { .. })));

        // A jab after aim gets aim +20 and uses up the aim.
        let mut g = ada_next_to_blightling_a();
        g.test_set_hand(1, &[Card::Aim, Card::Jab]);
        g.test_act("play aim");
        assert!(jab_4_info(&g).description.contains("95% to hit (base 75, aim +20)."));
        g.test_force_rolls(&[0]);
        let msg = g.test_act("play jab 4");
        assert!(msg.starts_with("Ada jabs Blightling a [4]: 95% to hit (base 75, aim +20), roll 0, HIT"), "{msg}");
        assert!(!g.test_deck(1).aimed);

        // A jab can kill a target with 1 HP.
        let mut g = ada_next_to_blightling_a();
        g.test_set_hand(1, &[Card::Jab]);
        g.test_set_hp(4, 1);
        g.test_force_rolls(&[0]);
        let msg = g.test_act("play jab 4");
        assert!(msg.ends_with("HIT for 1 damage. Blightling a HP 0/12. AP left: 2."), "{msg}");
        assert!(g.test_event_texts().contains(&"Blightling a is destroyed."));
        assert!(g.entity_by_id(4).is_none());
        assert_eq!(active_name(&g), "Ada");
    }

    #[test]
    fn play_actions_listed_in_card_order() {
        let mut g = ada_next_to_blightling_a();
        // Blightling b next to Ada too: one jab for each adjacent enemy, by id.
        g.test_place(5, Hex::new(0, -1));
        // Three cards in hand (more than a normal hand) to see all kinds at once.
        g.test_set_hand(1, &[Card::Jab, Card::Brace, Card::Aim]);
        let plays: Vec<String> = g
            .legal_actions_raw()
            .iter()
            .filter(|a| matches!(a, Action::Play { .. }))
            .map(|a| a.to_string())
            .collect();
        assert_eq!(plays, ["play aim", "play brace", "play jab 4", "play jab 5"]);
        // Plays come after attacks and before end_turn.
        let all: Vec<String> = g.legal_actions_raw().iter().map(|a| a.to_string()).collect();
        assert_eq!(all.last().map(String::as_str), Some("end_turn"));
        assert!(all.iter().position(|a| a == "attack 5") < all.iter().position(|a| a == "play aim"));
        // With 0 AP no card can be played; extract (0 AP, Ada is on the landing zone) and end_turn are left.
        g.test_set_ap(1, 0);
        assert_eq!(g.legal_actions_raw(), [Action::Extract, Action::EndTurn]);
    }

    #[test]
    fn play_rejections() {
        let reject = |g: &mut Game, action: &str| -> String {
            let err = g.test_rejection(action);
            assert!(err.starts_with(&format!("'{action}' is not a legal action now: ")), "{err}");
            err
        };
        let mut g = ada_next_to_blightling_a();
        // Blightling c in sight, 4 hexes away.
        place_in_sight(&mut g, 6, Hex::new(4, -4));
        g.test_set_hand(1, &[Card::Aim, Card::Brace]);
        let err = reject(&mut g, "play jab 4");
        assert!(err.contains("Ada has no 'jab' card in hand (hand: aim, brace)"), "{err}");

        g.test_set_hand(1, &[Card::Jab]);
        assert!(reject(&mut g, "play jab").contains("jab needs a target: 'play jab <unit id>'"));
        let err = reject(&mut g, "play jab 6");
        assert!(err.contains("Blightling c [6] is not adjacent (distance 4)"), "{err}");
        assert!(reject(&mut g, "play jab 99").contains("no living unit in sight has id 99"));
        // An enemy out of sight is no target either, with the same text.
        assert!(reject(&mut g, "play jab 7").contains("no living unit in sight has id 7"));
        // On your side returns alone, even without a jab card in hand.
        g.test_set_hand(1, &[Card::Brace, Card::Brace]);
        assert_eq!(
            reject(&mut g, "play jab 2"),
            "'play jab 2' is not a legal action now: Brask [2] is on your side. Call the actions tool for the list."
        );
        // Aim and Brace take no target (only reachable through JSON).
        let err = g.act(&Action::Play { card: Card::Brace, target: Some(4) }).unwrap_err();
        assert!(err.contains("brace takes no target"), "{err}");

        g.test_act("play brace");
        assert!(reject(&mut g, "play brace").contains("Ada is already braced"));

        g.test_set_ap(1, 0);
        g.test_set_hand(1, &[Card::Aim]);
        assert!(reject(&mut g, "play aim").contains("Ada has 0 AP, a card needs 1"));
        // All failed checks at once.
        g.test_set_hand(1, &[]);
        let err = reject(&mut g, "play jab 6");
        assert!(
            err.contains("Ada has no 'jab' card in hand (hand: empty); Ada has 0 AP, a card needs 1; Blightling c [6] is not adjacent"),
            "{err}"
        );

        // Nothing changed through the rejections.
        assert_eq!(g.vitals(g.test_entity(4)).hp, 12);
        assert_eq!(g.vitals(g.test_entity(2)).hp, 10);
    }

    #[test]
    fn rejection_lists_all_reasons() {
        let mut g = Game::new(1);
        place_in_sight(&mut g, 6, Hex::new(-5, 0));
        g.test_set_ap(1, 1);
        let err = g.test_rejection("attack 6");
        assert!(err.contains("an attack needs 2"), "{err}");
        assert!(err.contains("out of range"), "{err}");
        assert!(err.contains("Ada has 1 AP, an attack needs 2; Blightling c [6] is out of range (distance "), "{err}");

        // Moves list every failed check too.
        g.test_set_ap(1, 0);
        let err = g.test_rejection("move 1 0");
        assert!(err.contains(": Ada has 0 AP, a move needs 1; (1, 0) is occupied by Brask."), "{err}");

        // Checks that make the others meaningless return alone.
        let alone = |g: &mut Game, action: &str, reason: &str| {
            assert_eq!(
                g.test_rejection(action),
                format!("'{action}' is not a legal action now: {reason}. Call the actions tool for the list.")
            );
        };
        alone(&mut g, "move 9 9", "(9, 9) is off the map");
        alone(&mut g, "attack 99", "no living unit in sight has id 99");
        alone(&mut g, "attack 7", "no living unit in sight has id 7");
        alone(&mut g, "attack 2", "Brask [2] is on your side");
    }

    #[test]
    fn enemy_attack_event_shows_breakdown() {
        // Blightling b next to Ada and Brask, both on scrub (equal hit chances), so the lower HP
        // picks Brask.
        let mut g = Game::new(1);
        // Blightling a (at (1, 1) after its round-1 turn) would flank Brask: move it away.
        g.test_place(4, Hex::new(0, -5));
        g.test_place(5, Hex::new(1, -1));
        g.test_set_hp(2, 4);
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        g.test_set_terrain(ORIGIN, Terrain::Scrub);
        let b = g.test_entity(5);
        assert_eq!(g.hit_chance(b, g.test_entity(1)).chance, g.hit_chance(b, g.test_entity(2)).chance);
        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Brask [2]: ")).expect("b attacks Brask");
        assert!(attack.contains("(base 75, cover -25"), "{attack}");
        assert!(attack.contains("MISS"), "{attack}");
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2));
        assert_eq!(*attack, format!("Blightling b attacks Brask [2]: {}, roll 99, MISS. AP left: 1.", hit.describe()));
    }

    #[test]
    fn render_shows_cards() {
        let g = Game::new(1);
        let text = g.render_text();
        let rules = text.lines().find(|l| l.starts_with("RULES:")).expect("a RULES line");
        assert!(rules.contains("card = 1 AP, play with 'play <card> [target]'"), "{rules}");
        assert!(rules.contains("a unit draws up to 2 cards at the start of its turn"), "{rules}");
        assert!(rules.contains("a squad unit's turn ends automatically when its AP reaches 0; exception: on a landing-zone hex"));
        assert!(rules.ends_with(&format!("(then use extract or end_turn); {SPEED_RULE}.")), "{rules}");
        let cards_line = text.lines().find(|l| l.starts_with("CARDS: ")).expect("a CARDS line");
        for c in Card::ALL {
            assert!(cards_line.contains(&c.rules_text()), "{cards_line}");
        }
        assert!(cards_line.ends_with(DECK_CYCLE_TEXT), "{cards_line}");

        // A hand line right under each squad unit, none under enemies.
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.iter().filter(|l| l.starts_with("      hand: ")).count(), 3);
        for (id, name) in [(1, "Ada"), (2, "Brask"), (3, "Cog")] {
            let i = lines.iter().position(|l| l.starts_with(&format!("  [{id}] {name} "))).expect("unit line");
            let d = g.test_deck(id);
            let expected = format!(
                "      hand: {} | draw pile {} | discard 0 | status: none",
                card_keys(&d.hand),
                d.draw.len()
            );
            assert_eq!(lines[i + 1], expected);
        }
        assert!(text.contains("      hand: empty | draw pile 6 | discard 0 | status: none\n"));
        // The active unit's piles are in the ROUND line too.
        let d = g.test_deck(1);
        assert_eq!(
            lines[0],
            format!(
                "ROUND 1 | active unit: Ada [1] | AP 3/3 | piles: draw {}, discard 0 | KILLS 0 | APEX roaming | BLIGHT \
                 0/15 (starts to rise in round 6, then rises each round; mutation of a squad unit = blight + 2 per own kill + 3 \
                 per absorbed pod; a unit turns into an enemy at mutation 15)",
                d.draw.len()
            )
        );
        assert_eq!(g.active_piles(), Some((4, 0)));

        // An enemy in sight: no hand line, its status (dormant or hunting) at the end of its line.
        let mut g = Game::new(1);
        place_in_sight(&mut g, 4, Hex::new(-5, 0));
        let text = g.render_text();
        let lines: Vec<&str> = text.lines().collect();
        let i = lines.iter().position(|l| l.starts_with("  [4] Blightling a")).expect("enemy line");
        assert!(lines[i].ends_with("range 1  dormant"), "{}", lines[i]);
        assert!(!lines[i + 1].contains("hand:"));

        // JSON: cards for squad units (without the draw order), null for enemies.
        let snap = g.snapshot();
        for u in snap["units"].as_array().unwrap() {
            if u["faction"] == "squad" {
                let cards = u["cards"].as_object().expect("cards for a squad unit");
                let mut keys: Vec<&str> = cards.keys().map(String::as_str).collect();
                keys.sort_unstable();
                assert_eq!(keys, ["discard_pile", "draw_pile", "hand"]);
                assert!(u["cards"]["hand"].is_array());
                assert_eq!(u["statuses"], serde_json::json!([]));
            } else {
                assert!(u["cards"].is_null(), "{u}");
                assert_eq!(u["statuses"], serde_json::json!(["dormant"]));
            }
        }
        let ada = &snap["units"][0];
        let hand: Vec<&str> = g.test_deck(1).hand.iter().map(|c| c.key()).collect();
        assert_eq!(ada["cards"]["hand"], serde_json::json!(hand));
        assert_eq!((ada["cards"]["draw_pile"].as_u64(), ada["cards"]["discard_pile"].as_u64()), (Some(4), Some(0)));

        // Both statuses at once.
        let mut g = ada_next_to_blightling_a();
        g.test_set_hand(1, &[Card::Aim, Card::Brace]);
        g.test_act("play aim");
        g.test_act("play brace");
        assert!(g.render_text().contains("      hand: empty | draw pile 4 | discard 2 | status: aimed, braced\n"));
        assert_eq!(g.snapshot()["units"][0]["statuses"], serde_json::json!(["aimed", "braced"]));
    }

    #[test]
    fn map_shows_enemy_letters() {
        let mut g = Game::test_without_apex(1);
        // All six Blightlings in sight around the squad.
        g.test_clear_map();
        let spots = [(-3, 0), (-2, -1), (0, -3), (3, -3), (3, 1), (-2, 4)];
        for (id, (q, r)) in (4..=9).zip(spots) {
            g.test_place(id, Hex::new(q, r));
        }
        let text = g.render_text();
        assert!(text.contains("a-f enemies in sight (a = id 4, b = id 5, ... f = id 9)"), "{text}");
        for (id, glyph) in (4..=9).zip('a'..='f') {
            assert_eq!(g.glyph(g.test_entity(id)), glyph);
        }
        assert_eq!(g.glyph(g.test_entity(2)), '2');
        // Only the hex cells of each map row, without the "r=" and "(q ..)" labels.
        let cells = map_cells(&text);
        for c in ['a', 'b', 'c', 'd', 'e', 'f', '1', '2', '3'] {
            assert_eq!(cells.matches(c).count(), 1, "glyph {c} must be on the map once");
        }
        assert!(text.contains("[5] Blightling b Enemy"));
        assert!(text.contains("[9] Blightling f Enemy"));
        assert!(text.contains("HP 12/12"));
        // The turn order names them all.
        let order = turn_order_line(&text);
        assert!(!order.contains("unknown enemy"), "{order}");
        assert!(order.contains("Blightling f [9]"), "{order}");
    }

    /// The hex cells of the text map, row by row, without the "r=" and "(q ..)" labels.
    fn map_cells(text: &str) -> String {
        text.lines()
            .filter(|l| l.starts_with("  r="))
            .filter_map(|l| l.split(" | ").nth(1))
            .map(|l| l.split("  (").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join("\n")
    }

    // ----- High ground -----

    /// The ridge next to Ada in `ada_next_to_ridge`.
    const RIDGE: Hex = Hex::new(1, -1);

    /// Game seed 1 with Ada [1] active at (0, 0) on plain with 3 AP, and a free ridge at (1, -1)
    /// next to her.
    fn ada_next_to_ridge() -> Game {
        let mut g = Game::test_without_spitters(1);
        assert_eq!(active_name(&g), "Ada");
        assert_eq!(g.unit_at(RIDGE), None, "{RIDGE} must be free");
        g.test_set_terrain(RIDGE, Terrain::Ridge);
        g
    }

    fn action_texts(g: &Game) -> Vec<String> {
        g.legal_actions_raw().iter().map(Action::to_string).collect()
    }

    #[test]
    fn climb_onto_ridge() {
        let mut g = ada_next_to_ridge();
        let ada = g.test_entity(1);
        // Along the ridge: (2, -2). Down from there: (1, -2).
        let (along, down) = (Hex::new(2, -2), Hex::new(1, -2));
        for h in [along, down] {
            assert_eq!(g.unit_at(h), None, "{h} must be free");
        }
        g.test_set_terrain(along, Terrain::Ridge);
        g.test_set_terrain(down, Terrain::Plain);

        let msg = g.test_act("climb 1 -1");
        assert_eq!(msg, "Ada climbs onto the ridge at (1, -1). AP left: 1.");
        assert!(g.test_event_texts().iter().any(|t| t.starts_with("Ada climbs onto the ridge at ")));
        // From the ridge the squad sees a newer track of the Brassback: this event comes after the climb.
        assert_eq!(g.test_event_texts().iter().rfind(|t| !t.contains(" finds tracks ")), Some(&msg.as_str()));
        assert_eq!((g.pos(ada), g.vitals(ada).ap), (RIDGE, 1));
        assert_eq!(g.terrain_under(ada), Terrain::Ridge);

        // Along the ridge: a normal move for 1 AP.
        assert!(g.legal_actions_raw().contains(&Action::Move { to: along }));
        let msg = g.test_act("move 2 -2");
        assert_eq!(msg, "Ada moves to (2, -2). AP left: 0.");
        assert_eq!((g.pos(ada), g.vitals(ada).ap), (along, 0));

        // Down to plain: a normal move for 1 AP. The move above used Ada's last AP, so her turn
        // ended automatically: make her active again.
        assert_eq!(active_name(&g), "Cog");
        g.test_make_active(1);
        g.test_set_ap(1, 1);
        let msg = g.test_act("move 1 -2");
        assert_eq!(msg, "Ada moves to (1, -2). AP left: 0.");
        assert_eq!((g.pos(ada), g.vitals(ada).ap), (down, 0));
        assert_eq!(g.terrain_under(ada), Terrain::Plain);
    }

    #[test]
    fn move_onto_ridge_rejected() {
        let mut g = ada_next_to_ridge();
        assert!(!g.legal_actions_raw().contains(&Action::Move { to: RIDGE }));
        let err = g.test_rejection("move 1 -1");
        assert!(err.contains("climb onto it with 'climb"), "{err}");
        assert_eq!(
            err,
            "'move 1 -1' is not a legal action now: (1, -1) is a ridge: climb onto it with 'climb 1 -1' (2 AP). \
             Call the actions tool for the list."
        );
        // Other failed checks are listed too.
        g.test_set_ap(1, 0);
        let err = g.test_rejection("move 1 -1");
        assert!(err.contains(": Ada has 0 AP, a move needs 1; (1, -1) is a ridge: climb onto it"), "{err}");
        // Nothing changed.
        assert_eq!(g.pos(g.test_entity(1)), ORIGIN);
    }

    #[test]
    fn climb_rejections() {
        let reject = |g: &mut Game, action: &str| -> String {
            let err = g.test_rejection(action);
            assert!(err.starts_with(&format!("'{action}' is not a legal action now: ")), "{err}");
            assert!(err.ends_with(". Call the actions tool for the list."), "{err}");
            err
        };
        let mut g = ada_next_to_ridge();

        // Too little AP.
        g.test_set_ap(1, 1);
        let err = reject(&mut g, "climb 1 -1");
        assert!(err.contains(": Ada has 1 AP, a climb needs 2."), "{err}");
        assert!(err.contains("a climb needs 2"), "{err}");
        // Too little AP and not adjacent: both reasons.
        let far = Hex::new(3, -3);
        assert_eq!(g.unit_at(far), None);
        g.test_set_terrain(far, Terrain::Ridge);
        let err = reject(&mut g, "climb 3 -3");
        // The hex is out of sight: nothing about its terrain.
        let hidden = g.hidden_hex_reason(far).expect("(3, -3) is out of sight");
        assert!(
            err.contains(&format!(
                ": Ada has 1 AP, a climb needs 2; (3, -3) is not adjacent to Ada at (0, 0) (distance 3); {hidden}."
            )),
            "{err}"
        );
        assert!(!err.contains("ridge"), "{err}");
        assert!(err.contains("not adjacent"), "{err}");
        g.test_set_ap(1, 3);

        // Not a ridge: the name of the terrain and the right action.
        let low = Hex::new(0, -1);
        assert_eq!(g.unit_at(low), None);
        g.test_set_terrain(low, Terrain::Plain);
        assert_eq!(
            reject(&mut g, "climb 0 -1"),
            "'climb 0 -1' is not a legal action now: (0, -1) is not a ridge (plain): use 'move 0 -1'. \
             Call the actions tool for the list."
        );
        g.test_set_terrain(low, Terrain::Scrub);
        assert!(reject(&mut g, "climb 0 -1").contains("(0, -1) is not a ridge (scrub): use 'move 0 -1'"));
        // Rock: only the rock reason.
        g.test_set_terrain(low, Terrain::Rock);
        let err = reject(&mut g, "climb 0 -1");
        assert!(err.contains(": (0, -1) is rock."), "{err}");
        assert!(!err.contains("not a ridge"), "{err}");
        // A ridge with a unit on it: Brask stands at (1, 0).
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        let err = reject(&mut g, "climb 1 0");
        assert!(err.contains(": (1, 0) is occupied by Brask."), "{err}");
        assert!(err.contains("is occupied by"), "{err}");
        // Off the map returns alone, even with other problems.
        g.test_set_ap(1, 0);
        assert_eq!(
            reject(&mut g, "climb 9 9"),
            "'climb 9 9' is not a legal action now: (9, 9) is off the map. Call the actions tool for the list."
        );
        g.test_set_ap(1, 3);

        // Already on a ridge: walking along the ridge is a move.
        g.test_set_terrain(ORIGIN, Terrain::Ridge);
        let err = reject(&mut g, "climb 1 -1");
        assert!(err.contains(": Ada already stands on a ridge: use 'move 1 -1'."), "{err}");
        assert!(err.contains("already stands on a ridge"), "{err}");

        // Nothing changed through the rejections.
        assert_eq!(g.pos(g.test_entity(1)), ORIGIN);
        assert_eq!(g.vitals(g.test_entity(1)).ap, 3);
    }

    #[test]
    fn legal_actions_list_climb() {
        let mut g = ada_next_to_ridge();
        let texts = action_texts(&g);
        assert!(texts.contains(&"climb 1 -1".to_string()), "{texts:?}");
        assert!(!texts.contains(&"move 1 -1".to_string()), "{texts:?}");
        // Order: moves, climbs, mines, flanks, attacks, card plays, end_turn.
        let rank = |a: &Action| match a {
            Action::Move { .. } => 0,
            Action::Climb { .. } => 1,
            Action::Mine { .. } => 2,
            Action::Flank { .. } => 3,
            Action::Attack { .. } => 4,
            Action::Play { .. } | Action::PlaceTrap { .. } | Action::Leap { .. } => 5,
            Action::Salvage | Action::Search | Action::Absorb => 6,
            Action::Repair => 7,
            Action::Escape | Action::Extract => 8,
            Action::EndTurn => 9,
            Action::Mutate { .. } => unreachable!("no unit has an offer in round 1"),
            Action::Go { .. } | Action::March { .. } => unreachable!("go and march are never listed"),
        };
        let ranks: Vec<u8> = g.legal_actions_raw().iter().map(rank).collect();
        assert!(ranks.is_sorted(), "{texts:?}");
        assert!(ranks.contains(&0), "{texts:?}");
        let info = g.legal_actions().into_iter().find(|i| i.action == "climb 1 -1").expect("climb 1 -1 is listed");
        assert_eq!((info.ap_cost, info.hit_chance), (2, None));
        assert_eq!(
            info.description,
            "Climb onto the ridge at (1, -1): high ground, +15 to hit units below, -15 for units below to hit this \
             unit."
        );

        // A ridge with a unit on it is no climb.
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        assert!(!action_texts(&g).contains(&"climb 1 0".to_string()));

        // 1 AP: no climb, and the ridge is no move either.
        g.test_set_ap(1, 1);
        let texts = action_texts(&g);
        assert!(!texts.iter().any(|t| t.starts_with("climb")), "{texts:?}");
        assert!(!texts.contains(&"move 1 -1".to_string()), "{texts:?}");

        // On a ridge: the adjacent ridge is a move, and there is no climb.
        g.test_set_ap(1, 3);
        g.test_set_terrain(ORIGIN, Terrain::Ridge);
        let texts = action_texts(&g);
        assert!(texts.contains(&"move 1 -1".to_string()), "{texts:?}");
        assert!(!texts.iter().any(|t| t.starts_with("climb")), "{texts:?}");
    }

    #[test]
    fn hit_chance_height() {
        // Ada on a ridge, Blightling a below her on plain.
        let mut g = ada_next_to_blightling_a();
        let (ada, a) = (g.test_entity(1), g.test_entity(4));
        g.test_set_terrain(ORIGIN, Terrain::Ridge);
        let hit = g.hit_chance(ada, a);
        assert_eq!((hit.height, hit.chance), (15, 90));
        assert_eq!(hit.height, HEIGHT_BONUS);
        assert!(hit.describe().contains("height +15"), "{}", hit.describe());
        let desc = attack_4_description(&g);
        assert!(desc.contains("90% to hit (base 75, height +15)."), "{desc}");
        // Jabs use the same hit chance.
        g.test_set_hand(1, &[Card::Jab]);
        assert!(jab_4_info(&g).description.contains("90% to hit (base 75, height +15)."));

        // Reversed: Blightling a below attacks Ada on the ridge.
        let up = g.hit_chance(a, ada);
        assert_eq!((up.height, up.chance), (-15, 60));
        assert_eq!(up.describe(), "60% to hit (base 75, height -15)");

        // Both on ridges: no height modifier.
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Ridge);
        assert_eq!(g.hit_chance(ada, a).height, 0);
        assert_eq!(g.hit_chance(a, ada).height, 0);
        assert_eq!(g.hit_chance(ada, a).describe(), "75% to hit (base 75)");

        // Order of all parts: base, cover, flank, height, aim, brace.
        let raw = BASE_HIT + COVER_SCRUB + FLANK_BONUS + HEIGHT_BONUS + AIM_BONUS;
        let all = HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, HEIGHT_BONUS, 0, AIM_BONUS, 0);
        assert_eq!(
            all.describe(),
            format!("{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}, height +15, aim +20)", clamp_hit(raw))
        );
        let all = HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, HEIGHT_BONUS, 0, AIM_BONUS, BRACE_MODIFIER);
        assert_eq!(
            all.describe(),
            format!(
                "{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}, height +15, aim +20, brace -20)",
                clamp_hit(raw + BRACE_MODIFIER)
            )
        );

        // The same order in a game: Ada aimed on a ridge; a on scrub below, flanked by Cog.
        let mut g = ada_next_to_blightling_a();
        g.test_set_terrain(ORIGIN, Terrain::Ridge);
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Scrub);
        g.test_place(3, Hex::new(-1, 1));
        g.test_set_hand(1, &[Card::Aim]);
        g.test_act("play aim");
        let desc = attack_4_description(&g);
        let expected = format!("{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}, height +15, aim +20).", clamp_hit(raw));
        assert!(desc.contains(&expected), "{desc}");
    }

    #[test]
    fn render_shows_rules() {
        let mut g = Game::new(1);
        // Ada on scrub, Brask on a ridge, Cog on plain.
        g.test_set_terrain(ORIGIN, Terrain::Scrub);
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        let text = g.render_text();
        let lines: Vec<&str> = text.lines().collect();

        let rules = lines.iter().position(|l| l.starts_with("RULES: ")).expect("a RULES line");
        assert!(
            lines[rules].contains(
                "climb = 2 AP onto an adjacent free ridge (^); moving along or down a ridge is a normal move"
            ),
            "{}",
            lines[rules]
        );
        // HIT CHANCE right after RULES, then CARDS.
        assert_eq!(
            lines[rules + 1],
            "HIT CHANCE: base 75; cover -25 if the target stands on scrub; flank +10 if another unit of the \
             attacker's side stands next to the target (flank works for both sides: an enemy next to your unit gives \
             +10 to another enemy that attacks this unit); height +15 if the attacker stands on a ridge and the target \
             does not, -15 if the target stands on a ridge and the attacker does not; distance -10 per hex beyond \
             the first; aim +20; brace -20; mutation +10 if the attacker has Lens Eye; lens +5 if the mech of the \
             attacker has the lens upgrade (from the ship); gunner +5 if the pilot of the attacker has the trait \
             gunner (from the ship); clamped to 5..95; a hit needs a roll (0 to 99) below the chance; the same rules \
             apply to enemy attacks on the squad."
        );
        assert!(
            lines[rules + 1].ends_with(
                "clamped to 5..95; a hit needs a roll (0 to 99) below the chance; the same rules apply to enemy \
                 attacks on the squad."
            ),
            "{}",
            lines[rules + 1]
        );
        assert!(
            lines[rules + 1].contains(&format!("flank {FLANK_BONUS:+} if another unit"))
                && lines[rules + 1].contains("height +15")
        );
        let cards_line = lines[rules + 2];
        assert!(cards_line.starts_with("CARDS: "), "{cards_line}");
        assert!(cards_line.contains("discard pile is shuffled into a new draw pile"), "{cards_line}");
        assert!(
            cards_line.ends_with(
                "At the end of its turn a unit discards all unplayed cards if an awake enemy in sight is 6 hexes or \
                 less from it; otherwise it keeps them and next turn only draws up to \
                 the hand size. A dormant enemy and a roaming apex are not awake. It also keeps them when an enemy came near or woke during its turn and too few AP \
                 are left for an attack. A played card goes to the discard pile. When the draw pile is empty, the \
                 discard pile is shuffled into a new draw pile."
            ),
            "{cards_line}"
        );
        let legend = lines.iter().find(|l| l.starts_with("Legend: ")).expect("a legend");
        assert!(legend.contains("^ ridge (high ground, enter with climb)"), "{legend}");

        // Every UNITS line shows the terrain under the unit. Only the squad is in sight.
        let unit_lines: Vec<&str> = lines.iter().copied().filter(|l| l.starts_with("  [")).collect();
        assert_eq!(unit_lines.len(), 3);
        for (line, e) in unit_lines.iter().zip(&g.units) {
            // Hex (Display) ignores width flags, so format it first.
            let pos = g.pos(*e).to_string();
            let expected = format!("at {pos:<8} on {:<5}  HP", g.terrain_under(*e).name());
            assert!(line.contains(&expected), "{line} lacks {expected}");
        }
        assert!(unit_lines[0].contains("at (0, 0)   on scrub  HP"), "{}", unit_lines[0]);
        assert!(unit_lines[1].contains("at (1, 0)   on ridge  HP"), "{}", unit_lines[1]);
        assert!(unit_lines[2].contains("at (0, 1)   on plain  HP"), "{}", unit_lines[2]);

        // JSON: a terrain field for each unit.
        let snap = g.snapshot();
        let units = snap["units"].as_array().unwrap();
        assert_eq!(units.len(), 3);
        for (u, e) in units.iter().zip(&g.units) {
            assert_eq!(u["terrain"], g.terrain_under(*e).name(), "{u}");
        }
        assert_eq!((units[0]["terrain"].as_str(), units[1]["terrain"].as_str()), (Some("scrub"), Some("ridge")));
    }

    // ----- Distance -----

    /// Game seed 1 on a plain map with only Blightling b [5] left of the enemies, placed at `at`
    /// (it wakes when `at` is within `ALERT_RANGE` of the squad). Ada [1] is active at (0, 0) with
    /// 3 AP; Brask stands at (1, 0), Cog at (0, 1). Turn order: Ada, Blightling b, Cog, Brask.
    fn ada_with_only_b_at(at: Hex) -> Game {
        let mut g = Game::test_without_spitters(1);
        g.test_damage(4, 99);
        g.test_damage(6, 99);
        for id in [7, 8, 9] {
            g.test_remove(id);
        }
        g.test_clear_map();
        g.test_place(5, at);
        assert_eq!(active_name(&g), "Ada");
        assert_eq!(g.vitals(g.test_entity(1)).ap, 3);
        g
    }

    fn info_for(g: &Game, action: &str) -> ActionInfo {
        g.legal_actions()
            .into_iter()
            .find(|a| a.action == action)
            .unwrap_or_else(|| panic!("'{action}' is not listed: {:?}", action_texts(g)))
    }

    #[test]
    fn hit_chance_distance() {
        // Distances 1, 2, 3 and 4 along the row r = 0 (no squad unit next to the target).
        for (d, expected) in [(1, 0), (2, -10), (3, -20), (4, -30)] {
            assert_eq!(distance_modifier(d), expected);
            assert_eq!(expected, DISTANCE_PENALTY * (d - 1));
            let g = ada_with_only_b_at(Hex::new(-d, 0));
            let hit = g.hit_chance(g.test_entity(1), g.test_entity(5));
            assert_eq!((hit.distance, hit.chance), (expected, (BASE_HIT + expected) as u32), "distance {d}");
            // Adjacent: no distance part in the text.
            assert_eq!(hit.describe().contains("distance"), d > 1, "{}", hit.describe());
        }

        // The order of all parts: base, cover, flank, height, distance, aim, brace.
        let all = HitChance::new(BASE_HIT, -25, FLANK_BONUS, 15, -20, 20, 0);
        assert_eq!(all.distance, -20);
        let raw = BASE_HIT - 25 + FLANK_BONUS + 15 - 20 + 20;
        assert_eq!(
            all.describe(),
            format!("{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}, height +15, distance -20, aim +20)", clamp_hit(raw))
        );
        assert!(
            all.describe()
                .ends_with(&format!("(base 75, cover -25, flank {FLANK_BONUS:+}, height +15, distance -20, aim +20)"))
        );
        let all = HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, HEIGHT_BONUS, -30, AIM_BONUS, BRACE_MODIFIER);
        let raw = BASE_HIT + COVER_SCRUB + FLANK_BONUS + HEIGHT_BONUS - 30 + AIM_BONUS + BRACE_MODIFIER;
        assert_eq!(
            all.describe(),
            format!(
                "{}% to hit (base 75, cover -25, flank {FLANK_BONUS:+}, height +15, distance -30, aim +20, brace -20)",
                clamp_hit(raw)
            )
        );

        // Clamping still holds: a raw value below 5 gives 5.
        let low = HitChance::new(BASE_HIT, COVER_SCRUB, 0, -HEIGHT_BONUS, distance_modifier(4), 0, BRACE_MODIFIER);
        assert_eq!(BASE_HIT + COVER_SCRUB - HEIGHT_BONUS + distance_modifier(4) + BRACE_MODIFIER, -15);
        assert_eq!(low.chance, 5);
        assert_eq!(HitChance::new(BASE_HIT, 0, 0, 0, -71, 0, 0).chance, 5);
        assert_eq!(HitChance::new(BASE_HIT, 0, 0, 0, -70, 0, 0).chance, 5);
        assert_eq!(HitChance::new(BASE_HIT, 0, 0, 0, -60, 0, 0).chance, 15);
    }

    #[test]
    fn ada_ranged_attack() {
        // Blightling b at distance 3 from Ada.
        let mut g = ada_with_only_b_at(Hex::new(-3, 0));
        let (ada, b) = (g.test_entity(1), g.test_entity(5));
        assert_eq!((g.stats(ada).range, Model::Strider.stats().range), (4, 4));
        assert!(g.legal_actions_raw().contains(&Action::Attack { target: 5 }));
        let info = info_for(&g, "attack 5");
        assert!(info.description.contains("distance 3"), "{}", info.description);
        assert!(info.description.contains("distance -20"), "{}", info.description);
        assert_eq!(
            info.description,
            "Attack Blightling b [5] at (-3, 0), distance 3, HP 12/12, 3 damage, 55% to hit (base 75, distance -20)."
        );
        assert_eq!((info.ap_cost, info.hit_chance), (2, Some(55)));

        g.test_force_rolls(&[0]);
        let msg = g.test_act("attack 5");
        assert_eq!(
            msg,
            "Ada attacks Blightling b [5]: 55% to hit (base 75, distance -20), roll 0, HIT for 3 damage. \
             Blightling b HP 9/12. AP left: 1."
        );
        assert!(g.test_event_texts().last().unwrap().contains("distance -20"));
        assert_eq!((g.vitals(b).hp, g.vitals(ada).ap), (9, 1));
        // Nobody moved: the attack works from where Ada stands.
        assert_eq!(g.pos(ada), ORIGIN);

        // Distance 4 (Ada's full range): legal, with distance -30.
        let g = ada_with_only_b_at(Hex::new(-4, 0));
        assert!(g.legal_actions_raw().contains(&Action::Attack { target: 5 }));
        let info = info_for(&g, "attack 5");
        assert!(info.description.contains("distance 4, "), "{}", info.description);
        assert!(info.description.contains("45% to hit (base 75, distance -30)."), "{}", info.description);
        assert_eq!(info.hit_chance, Some(45));

        // Distance 5: out of range, not listed and rejected.
        let mut g = ada_with_only_b_at(Hex::new(-5, 0));
        assert!(!g.legal_actions_raw().iter().any(|a| matches!(a, Action::Attack { .. })));
        let err = g.test_rejection("attack 5");
        assert!(err.contains("out of range (distance 5, Ada's range 4)"), "{err}");
        assert_eq!(
            err,
            "'attack 5' is not a legal action now: Blightling b [5] is out of range (distance 5, Ada's range 4). \
             Call the actions tool for the list."
        );
        // Too little AP and out of range: both reasons.
        g.test_set_ap(1, 1);
        let err = g.test_rejection("attack 5");
        assert!(err.contains(": Ada has 1 AP, an attack needs 2; Blightling b [5] is out of range (distance 5"), "{err}");
        assert_eq!(g.vitals(g.test_entity(5)).hp, 12);

        // Terrain and units in between do not block the attack: rock at (-1, 0), Brask at (-2, 0).
        let mut g = ada_with_only_b_at(Hex::new(-3, 0));
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
        g.test_place(2, Hex::new(-2, 0));
        assert!(g.legal_actions_raw().contains(&Action::Attack { target: 5 }));
        // Brask now stands next to b, so it is flanked.
        let expected =
            format!("{}% to hit (base 75, flank {FLANK_BONUS:+}, distance -20).", clamp_hit(BASE_HIT + FLANK_BONUS - 20));
        assert!(info_for(&g, "attack 5").description.contains(&expected));
    }

    #[test]
    fn foes_in_range_sorted_by_id() {
        let mut g = Game::new(1);
        g.test_clear_map();
        // Blightling c adjacent, a at distance 4, b at distance 3: listed by id.
        g.test_place(6, Hex::new(-1, 0));
        g.test_place(4, Hex::new(0, -4));
        g.test_place(5, Hex::new(-3, 3));
        let attacks: Vec<String> =
            action_texts(&g).into_iter().filter(|a| a.starts_with("attack")).collect();
        assert_eq!(attacks, ["attack 4", "attack 5", "attack 6"]);
        assert_eq!(g.foes_in_range(g.test_entity(1), 1), [6]);
        assert_eq!(g.foes_in_range(g.test_entity(1), 3), [5, 6]);
    }

    #[test]
    fn melee_range_one() {
        let mut g = ada_with_only_b_at(Hex::new(0, 3));
        // Cog's turn, before b acts.
        g.test_make_active(3);
        assert_eq!(active_name(&g), "Cog");
        let cog = g.test_entity(3);
        assert_eq!(g.stats(cog).range, 1);
        assert_eq!(g.stats(g.test_entity(2)).range, 1);
        assert_eq!(g.pos(cog).distance(g.pos(g.test_entity(5))), 2);
        assert!(!action_texts(&g).iter().any(|a| a.starts_with("attack")), "{:?}", action_texts(&g));
        let err = g.test_rejection("attack 5");
        assert!(err.contains("is not adjacent (distance 2)"), "{err}");
        assert_eq!(
            err,
            "'attack 5' is not a legal action now: Blightling b [5] is not adjacent (distance 2). \
             Call the actions tool for the list."
        );
        assert!(!err.contains("out of range"), "{err}");
        assert_eq!(g.vitals(g.test_entity(5)).hp, 12);
        assert_eq!(g.vitals(cog).ap, 3);
    }

    #[test]
    fn jab_stays_adjacent() {
        let mut g = ada_with_only_b_at(Hex::new(-2, 0));
        g.test_set_hand(1, &[Card::Jab, Card::Aim]);
        let texts = action_texts(&g);
        assert!(texts.contains(&"attack 5".to_string()), "{texts:?}");
        assert!(!texts.contains(&"play jab 5".to_string()), "{texts:?}");
        assert!(!texts.iter().any(|a| a.starts_with("play jab")), "{texts:?}");
        let err = g.test_rejection("play jab 5");
        assert!(err.contains("not adjacent"), "{err}");
        assert!(err.contains("Blightling b [5] is not adjacent (distance 2)"), "{err}");
        assert!(!err.contains("out of range"), "{err}");
        // The card stays in the hand.
        assert_eq!(g.test_deck(1).hand, [Card::Jab, Card::Aim]);

        // Adjacent: the jab is listed, with distance 1 in its description.
        let mut g = ada_with_only_b_at(Hex::new(-1, 0));
        g.test_set_hand(1, &[Card::Jab]);
        assert!(jab_info_description(&g, 5).contains(", distance 1, HP 12/12, 1 damage, 75% to hit (base 75)."));
    }

    #[test]
    fn ranged_from_ridge() {
        // Ada on a ridge, Blightling b on plain at distance 3.
        let mut g = ada_with_only_b_at(Hex::new(-3, 0));
        g.test_set_terrain(ORIGIN, Terrain::Ridge);
        let (ada, b) = (g.test_entity(1), g.test_entity(5));
        let hit = g.hit_chance(ada, b);
        assert_eq!((hit.height, hit.distance, hit.flank, hit.chance), (HEIGHT_BONUS, -20, 0, 70));
        let desc = info_for(&g, "attack 5").description;
        assert!(desc.contains("height +15") && desc.contains("distance -20"), "{desc}");
        assert!(desc.contains("70% to hit (base 75, height +15, distance -20)."), "{desc}");

        // Cog next to the target adds flank, even though Ada is not next to it.
        g.test_place(3, Hex::new(-3, 1));
        let hit = g.hit_chance(ada, b);
        let flanked = clamp_hit(BASE_HIT + FLANK_BONUS + HEIGHT_BONUS - 20);
        assert_eq!((hit.flank, hit.chance), (FLANK_BONUS, flanked));
        let desc = info_for(&g, "attack 5").description;
        assert!(desc.contains(&format!("flank {FLANK_BONUS:+}")), "{desc}");
        let expected = format!("{flanked}% to hit (base 75, flank {FLANK_BONUS:+}, height +15, distance -20).");
        assert!(desc.contains(&expected), "{desc}");

        // Aim adds up at range too, and the attack uses it.
        g.test_set_hand(1, &[Card::Aim]);
        g.test_act("play aim");
        let aimed = clamp_hit(BASE_HIT + FLANK_BONUS + HEIGHT_BONUS - 20 + AIM_BONUS);
        g.test_force_rolls(&[aimed - 1]);
        let msg = g.test_act("attack 5");
        let expected = format!(
            "{aimed}% to hit (base 75, flank {FLANK_BONUS:+}, height +15, distance -20, aim +20), roll {}, HIT",
            aimed - 1
        );
        assert!(msg.contains(&expected), "{msg}");
    }

    #[test]
    fn render_shows_range() {
        let mut g = Game::new(1);
        // Blightlings a, b and c in sight.
        for (id, h) in [(4, Hex::new(-5, 0)), (5, Hex::new(0, -5)), (6, Hex::new(5, -5))] {
            place_in_sight(&mut g, id, h);
        }
        let text = g.render_text();
        let lines: Vec<&str> = text.lines().collect();
        let unit_line =
            |id: u32| lines.iter().copied().find(|l| l.starts_with(&format!("  [{id}] "))).expect("a UNITS line");
        assert!(unit_line(1).contains("  damage 3  range 4"), "{}", unit_line(1));
        for id in [2, 3] {
            assert!(unit_line(id).contains("  damage 3  range 1"), "{}", unit_line(id));
        }
        for id in [4, 5, 6] {
            assert!(unit_line(id).contains("  damage 4  range 1"), "{}", unit_line(id));
        }

        let rules = lines.iter().find(|l| l.starts_with("RULES:")).expect("a RULES line");
        assert!(rules.contains("within the attacker's range"), "{rules}");
        assert!(rules.contains("jab is adjacent only"), "{rules}");
        assert!(
            rules.contains(
                "attack = 2 AP, an enemy within the attacker's range (see 'range' in UNITS; range 1 = adjacent \
                 only) and in sight; terrain and units do not block attacks; jab is adjacent only"
            ),
            "{rules}"
        );
        assert!(!rules.contains("an adjacent enemy only"), "{rules}");
        let hit = lines.iter().find(|l| l.starts_with("HIT CHANCE:")).expect("a HIT CHANCE line");
        assert!(hit.contains("distance -10 per hex beyond the first"), "{hit}");
        // After the height clause, before aim.
        let at = |s: &str| hit.find(s).unwrap_or_else(|| panic!("{s} missing: {hit}"));
        assert!(at("height +15") < at("distance -10") && at("distance -10") < at("aim +20"), "{hit}");

        // JSON: a range field for each unit.
        let snap = g.snapshot();
        let units = snap["units"].as_array().unwrap();
        assert_eq!(units.len(), 6);
        for u in units {
            let expected = if u["id"] == 1 { 4 } else { 1 };
            assert_eq!(u["range"].as_u64(), Some(expected), "{u}");
        }
    }

    // ----- Mine -----

    /// The rock next to Ada in the mine tests.
    const ROCK: Hex = Hex::new(1, -1);
    /// The seed of the mine tests. The landing zone is always plain, so the tests put rock next
    /// to Ada at (0, 0) themselves.
    const MINE_SEED: u64 = 8;

    fn reject_with_frame(g: &mut Game, action: &str) -> String {
        let err = g.test_rejection(action);
        assert!(err.starts_with(&format!("'{action}' is not a legal action now: ")), "{err}");
        assert!(err.ends_with(". Call the actions tool for the list."), "{err}");
        err
    }

    #[test]
    fn parse_mine() {
        let mine = Action::Mine { at: Hex::new(1, -1) };
        for s in ["mine 1 -1", "mine (1, -1)", "mine [1, -1]"] {
            assert_eq!(Action::parse(s).unwrap(), mine, "{s}");
        }
        // Round trip through Display.
        assert_eq!(mine.to_string(), "mine 1 -1");
        assert_eq!(Action::parse(&mine.to_string()).unwrap(), mine);
        assert_eq!(Action::Mine { at: Hex::new(-3, 2) }.to_string(), "mine -3 2");
        assert_eq!(mine.ap_cost(), 1);
        assert_eq!(Action::MINE_AP, 1);

        // Missing coordinates: an error with the help text.
        for s in ["mine", "mine 1", "mine 1 2 3"] {
            let err = Action::parse(s).unwrap_err();
            assert!(err.contains("mine <q> <r>"), "{s}: {err}");
            assert!(err.contains("e.g. 'mine 1 -1'"), "{s}: {err}");
        }
        assert_eq!(
            Action::parse("mine").unwrap_err(),
            "'mine' needs two coordinates. Use 'mine <q> <r>' with the absolute coordinates of an adjacent rock, \
             e.g. 'mine 1 -1'."
        );
        let err = Action::parse("mine x 1").unwrap_err();
        assert!(err.starts_with("bad q value: x. Use 'mine <q> <r>'"), "{err}");

        // The JSON form round-trips too.
        let json = serde_json::to_value(&mine).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "mine", "at": { "q": 1, "r": -1 } }));
        assert_eq!(serde_json::from_value::<Action>(json).unwrap(), mine);
    }

    #[test]
    fn mine_rock() {
        // A plain map with rock at (1, -1) and a ridge at (0, -1) next to Ada. Blightling b at
        // (2, -2) is next to the rock and at distance 2 from Ada (within her range), but the rock
        // hides it from her.
        let b_at = Hex::new(2, -2);
        let mut g = ada_with_only_b_at(b_at);
        g.test_set_terrain(ROCK, Terrain::Rock);
        g.test_set_terrain(Hex::new(0, -1), Terrain::Ridge);
        // Rock on (2, -1), next to Brask (1, 0): without it, b would step there to attack Brask at
        // 75% instead of Ada on the mined rock at 50%. (2, -1) is not next to Ada at (0, 0).
        g.test_set_terrain(Hex::new(2, -1), Terrain::Rock);
        let ada = g.test_entity(1);
        // Seen before the rocks were set, hidden now: no attack, no unit line.
        assert_eq!(g.sight(b_at), Sight::Remembered);
        assert!(!action_texts(&g).contains(&"attack 5".to_string()));
        assert!(!g.render_text().contains("Blightling b"));

        // Listed after the climbs; the rock is no move.
        let texts = action_texts(&g);
        let at = |s: &str| texts.iter().position(|t| t == s).unwrap_or_else(|| panic!("'{s}' missing: {texts:?}"));
        assert!(at("climb 0 -1") < at("mine 1 -1"), "{texts:?}");
        assert!(g.legal_actions_raw().contains(&Action::Mine { at: ROCK }));
        assert!(!texts.contains(&"move 1 -1".to_string()), "{texts:?}");
        // Only the one adjacent rock is listed.
        assert_eq!(texts.iter().filter(|t| t.starts_with("mine")).count(), 1, "{texts:?}");
        let info = info_for(&g, "mine 1 -1");
        assert_eq!((info.ap_cost, info.hit_chance), (1, None));
        assert_eq!(
            info.description,
            "Mine the rock at (1, -1): it becomes scrub (passable, cover -25 for a unit on it), +1 squad mineral."
        );

        // Mining uses no rng: the next value is the same before and after.
        let mut rng_before = g.rng.clone();
        let msg = g.test_act("mine 1 -1");
        assert_eq!(rng_before.next_u64(), g.rng.clone().next_u64());
        assert_eq!(
            msg,
            "Ada mines the rock at (1, -1): it breaks into scrub (passable, cover -25). Squad minerals: 1. AP left: 2."
        );
        assert!(msg.contains("breaks into scrub") && !msg.contains("rubble"), "{msg}");
        // The rock no longer blocks the line: b is in sight and in range now.
        assert_eq!(g.sight(b_at), Sight::Visible);
        assert!(action_texts(&g).contains(&"attack 5".to_string()));
        assert!(g.render_text().contains("  [5] Blightling b"));
        // b woke when it was placed 2 hexes from Ada; coming into sight logs nothing new.
        let texts = g.test_event_texts();
        assert_eq!(texts.last(), Some(&msg.as_str()));
        assert!(!texts.iter().any(|t| t.contains("rubble")));
        assert_eq!(g.map.get(ROCK), Some(Terrain::Scrub));
        assert_eq!(g.vitals(ada).ap, 2);
        assert_eq!(g.minerals(), 1);
        assert_eq!(g.snapshot()["minerals"], 1);
        // Ada stays where she is, and no rock is left to mine.
        assert_eq!(g.pos(ada), ORIGIN);
        assert!(!g.legal_actions_raw().iter().any(|a| matches!(a, Action::Mine { .. })));

        // The mined hex is passable.
        assert!(g.legal_actions_raw().contains(&Action::Move { to: ROCK }));
        assert_eq!(g.test_act("move 1 -1"), "Ada moves to (1, -1). AP left: 1.");
        assert_eq!(g.terrain_under(ada), Terrain::Scrub);

        // An enemy attack on Ada on the scrub shows cover. b attacks from where it stands.
        let b = g.test_entity(5);
        let plan = ai::plan_attack(&g, b, g.stats(b).max_ap).expect("a plan");
        assert_eq!((plan.move_to, plan.target), (None, ada));
        g.test_force_rolls(&[99]);
        g.test_act("end_turn"); // Ada; then Blightling b attacks Ada, the only squad unit next to it.
        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Ada [1]: ")).expect("b attacks Ada");
        assert!(attack.contains("cover -25"), "{attack}");
        assert_eq!(*attack, "Blightling b attacks Ada [1]: 50% to hit (base 75, cover -25), roll 99, MISS. AP left: 1.");
        // The count stays for the whole squad.
        assert_eq!(g.minerals(), 1);
    }

    #[test]
    fn mine_rejections() {
        let mut g = ada_with_only_b_at(Hex::new(-4, 0));
        g.test_set_terrain(ROCK, Terrain::Rock);

        // Not rock: the name of the terrain.
        assert_eq!(
            reject_with_frame(&mut g, "mine -1 0"),
            "'mine -1 0' is not a legal action now: (-1, 0) is not rock (plain). Call the actions tool for the list."
        );
        for t in [Terrain::Scrub, Terrain::Ridge] {
            g.test_set_terrain(Hex::new(-1, 0), t);
            let err = reject_with_frame(&mut g, "mine -1 0");
            assert!(err.contains(&format!("(-1, 0) is not rock ({})", t.name())), "{err}");
        }

        // Rock at distance 2: only the distance reason.
        let far = Hex::new(2, -2);
        assert_eq!(g.unit_at(far), None);
        g.test_set_terrain(far, Terrain::Rock);
        let err = reject_with_frame(&mut g, "mine 2 -2");
        assert!(err.contains("is not adjacent"), "{err}");
        assert!(err.contains(": (2, -2) is not adjacent to Ada at (0, 0) (distance 2)."), "{err}");
        assert!(!err.contains("not rock"), "{err}");

        // 0 AP.
        g.test_set_ap(1, 0);
        assert!(!g.legal_actions_raw().iter().any(|a| matches!(a, Action::Mine { .. })));
        let err = reject_with_frame(&mut g, "mine 1 -1");
        assert!(err.contains("mining needs 1"), "{err}");
        assert_eq!(err, "'mine 1 -1' is not a legal action now: Ada has 0 AP, mining needs 1. Call the actions tool for the list.");

        // All other failed checks are listed together.
        let err = reject_with_frame(&mut g, "mine -2 1");
        assert!(
            err.contains(
                ": Ada has 0 AP, mining needs 1; (-2, 1) is not adjacent to Ada at (0, 0) (distance 2); \
                 (-2, 1) is not rock (plain)."
            ),
            "{err}"
        );

        // Off the map returns alone, even with other problems.
        let err = reject_with_frame(&mut g, "mine 9 9");
        assert!(err.contains("is off the map"), "{err}");
        assert_eq!(err, "'mine 9 9' is not a legal action now: (9, 9) is off the map. Call the actions tool for the list.");

        // Nothing changed through the rejections.
        assert_eq!(g.map.get(ROCK), Some(Terrain::Rock));
        assert_eq!(g.map.get(far), Some(Terrain::Rock));
        assert_eq!(g.minerals(), 0);
        assert_eq!(g.pos(g.test_entity(1)), ORIGIN);
        assert_eq!(g.snapshot()["minerals"], 0);
    }

    #[test]
    fn enemies_never_mine() {
        // Blightling a alone on a plain map at (-4, 0), with rock on every side but one.
        let start = Hex::new(-4, 0);
        let open = Hex::new(-3, 0);
        let mut g = Game::new(1);
        g.test_damage(5, 99);
        g.test_damage(6, 99);
        g.test_clear_map();
        g.test_place(4, start);
        for n in start.neighbors() {
            if n != open {
                g.test_set_terrain(n, Terrain::Rock);
            }
        }
        g.test_make_active(4);
        assert_eq!(active_name(&g), "Blightling a");
        assert_eq!(g.vitals(g.test_entity(4)).ap, 3);

        let legal = g.legal_actions_raw();
        assert!(!legal.iter().any(|a| matches!(a, Action::Mine { .. })), "{legal:?}");
        assert_eq!(legal, [Action::Move { to: open }, Action::EndTurn]);
        let choice = ai::choose_action(&g);
        assert!(!matches!(choice, Action::Mine { .. }), "{choice}");
        assert_eq!(choice, Action::Move { to: open });
        // The reason returns alone, whatever else is wrong; off the map still comes first.
        let rock = start.add(Hex::new(-1, 0));
        assert_eq!(g.illegal_reason(&Action::Mine { at: rock }), "Blightling a cannot mine");
        assert_eq!(g.illegal_reason(&Action::Mine { at: Hex::new(2, 2) }), "Blightling a cannot mine");
        assert_eq!(g.illegal_reason(&Action::Mine { at: Hex::new(9, 9) }), "(9, 9) is off the map");

        // Walled in by rock on all sides: the AI ends the turn instead of mining.
        g.test_set_terrain(open, Terrain::Rock);
        assert_eq!(g.legal_actions_raw(), [Action::EndTurn]);
        assert_eq!(ai::choose_action(&g), Action::EndTurn);

        // Whole games on maps with rock: the AI never picks a mine and no enemy mines. All enemies
        // hunt from the start, so they come to the squad.
        for seed in [2, MINE_SEED, 34] {
            let mut g = Game::new(seed);
            for id in 4..=9 {
                g.test_wake(id);
            }
            let mut steps = 0;
            while g.outcome().is_none() {
                let action = if g.unit(g.active_unit()).faction == Faction::Enemy {
                    assert!(!g.legal_actions_raw().iter().any(|a| matches!(a, Action::Mine { .. })));
                    let a = ai::choose_action(&g);
                    assert!(!matches!(a, Action::Mine { .. }), "seed {seed}: {a}");
                    a
                } else {
                    Action::EndTurn
                };
                g.apply(&action);
                steps += 1;
                assert!(steps < 5000, "seed {seed}: no outcome");
            }
            assert!(!g.events().iter().any(|e| e.text.contains(" mines ")), "seed {seed}");
            assert_eq!(g.minerals(), 0);
        }
    }

    #[test]
    fn render_shows_mine() {
        let mut g = Game::new(MINE_SEED);
        g.test_set_terrain(ROCK, Terrain::Rock);
        let text = g.render_text();
        let lines: Vec<&str> = text.lines().collect();
        let rules = lines.iter().find(|l| l.starts_with("RULES:")).expect("a RULES line");
        assert!(rules.contains("mine = 1 AP"), "{rules}");
        assert!(
            rules.contains(
                "moving along or down a ridge is a normal move; mine = 1 AP, squad only, turns an adjacent rock (#) \
                 into scrub (\") and gives the squad 1 mineral; flank = 1 AP"
            ),
            "{rules}"
        );
        assert!(text.contains("SQUAD MATERIALS: minerals 0,"), "{text}");
        let minerals = lines
            .iter()
            .position(|l| *l == "SQUAD MATERIALS: minerals 0, bio material 0, apex parts 0 (not used in this fight; they go to the ship when at least 1 unit extracts; an escape alone or a DEFEAT loses them)")
            .expect("a SQUAD MATERIALS line");
        // After the UNITS list, before the map.
        let units = lines.iter().position(|l| l.starts_with("UNITS (")).expect("UNITS");
        let map = lines.iter().position(|l| l.starts_with("MAP ")).expect("MAP");
        assert!(units < minerals && minerals < map, "{text}");
        let snap = g.snapshot();
        assert_eq!(snap["minerals"], 0);
        assert_eq!(snap["minerals"].as_u64(), Some(0));

        // After a mine: the count, and scrub on the map.
        let rocks = |g: &Game| g.map.iter().filter(|(_, t)| *t == Terrain::Rock).count();
        let before = rocks(&g);
        g.test_act("mine 1 -1");
        let text = g.render_text();
        assert!(text.contains("SQUAD MATERIALS: minerals 1, bio material 0, apex parts 0 (not used in this fight; they go to the ship when at least 1 unit extracts; an escape alone or a DEFEAT loses them)\n"), "{text}");
        assert_eq!(g.snapshot()["minerals"], 1);
        assert_eq!(rocks(&g), before - 1);
        assert_eq!(g.map.get(ROCK), Some(Terrain::Scrub));
        let tile = g.snapshot()["tiles"].as_array().unwrap().iter().find(|t| t["q"] == 1 && t["r"] == -1).cloned();
        assert_eq!(tile.expect("a tile")["terrain"], "scrub");
    }

    #[test]
    fn replay_with_mine_is_deterministic() {
        // Rock on two hexes next to Ada; all enemies hunt from the start.
        let setup = || {
            let mut g = Game::new(MINE_SEED);
            g.test_set_terrain(ROCK, Terrain::Rock);
            g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
            for id in 4..=9 {
                g.test_wake(id);
            }
            g
        };
        let start = setup();
        assert_eq!(start.pos(start.active_unit()), ORIGIN);
        assert!(start.legal_actions_raw().contains(&Action::Mine { at: ROCK }));
        assert!(start.legal_actions_raw().contains(&Action::Mine { at: Hex::new(-1, 0) }));

        // A fixed policy: mine when possible; then attack; on even steps play a card when
        // possible; otherwise cycle through the legal actions (never an extract).
        let mut a = setup();
        let mut script = Vec::new();
        for step in 0..300usize {
            if a.outcome().is_some() {
                break;
            }
            let legal: Vec<Action> = a.legal_actions_raw().into_iter().filter(|x| *x != Action::Extract).collect();
            let find = |pred: fn(&Action) -> bool| legal.iter().find(|x| pred(x)).cloned();
            let action = find(|x| matches!(x, Action::Mine { .. }))
                .or_else(|| find(|x| matches!(x, Action::Attack { .. })))
                .or_else(|| if step % 2 == 0 { find(|x| matches!(x, Action::Play { .. })) } else { None })
                .unwrap_or_else(|| legal[step % legal.len()].clone());
            a.act(&action).unwrap();
            script.push(action);
        }
        assert!(script.len() > 20);
        let mines = script.iter().filter(|x| matches!(x, Action::Mine { .. })).count();
        assert!(mines >= 2, "{script:?}");
        assert_eq!(a.minerals() as usize, mines);
        assert_eq!(a.events().iter().filter(|e| e.text.contains(" breaks into scrub ")).count(), mines);
        assert!(a.events().iter().any(|e| e.text.contains(", HIT for ") || e.text.contains(", MISS.")));

        let mut b = setup();
        for action in &script {
            b.act(action).unwrap();
        }
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.events(), b.events());
        assert_eq!(a.render_text(), b.render_text());
    }

    // ----- End-of-turn discard -----

    #[test]
    fn unplayed_hand_discarded_at_end_turn() {
        use Card::{Aim, Brace, Jab};
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        g.test_set_piles(1, &[Jab, Jab, Aim, Aim], &[Brace, Brace], &[]);
        let first = g.events().len();
        let msg = g.act(&Action::EndTurn).unwrap();
        assert_eq!(msg, "Ada ends the turn (3 AP unused, lost).");
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts[0], "Ada ends the turn (3 AP unused, lost).");
        assert_eq!(texts[1], format!("Ada discards the unplayed hand {F_IS_AWAKE}: brace, brace."));
        assert_eq!(pile_sizes(&g, 1), (0, 4, 2));
        assert_eq!(g.test_deck(1).discard, [Brace, Brace]);
        // The discard happens before the next unit's turn starts.
        assert_eq!(texts[2], "Round 1: Cog's turn (3 AP).");

        // Cog, Brask and the enemies end their turns; round 2 reaches Ada.
        let first = g.events().len();
        while active_name(&g) != "Ada" {
            g.act(&Action::EndTurn).unwrap();
            assert_eq!(g.outcome(), None);
        }
        assert_eq!(g.round(), 2);
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert!(texts.contains(&"Ada draws jab, jab. Hand: jab, jab."), "{texts:?}");
        assert_eq!(g.test_deck(1).hand, [Jab, Jab]);
        assert_eq!(pile_sizes(&g, 1), (2, 2, 2));
        // No reshuffle was needed.
        assert!(!texts.iter().any(|t| t.starts_with("Ada shuffles")), "{texts:?}");
    }

    /// The cards of a `<name> draws <cards>. Hand: <cards>.` event.
    fn drawn_cards(text: &str, name: &str) -> Option<Vec<String>> {
        let rest = text.strip_prefix(&format!("{name} draws "))?;
        let (cards, _) = rest.split_once(". Hand: ")?;
        Some(cards.split(", ").map(str::to_string).collect())
    }

    #[test]
    fn every_turn_draws_full_hand() {
        let starting = [(1, cards::ADA_DECK), (2, cards::BRASK_DECK), (3, cards::COG_DECK)];
        for seed in 1..=20 {
            // With an enemy in sight every turn ends with a discard, so every turn draws a full hand.
            let mut g = Game::new(seed);
            enemy_in_sight_far(&mut g);
            let mut squad_turns = 0;
            while g.outcome().is_none() && g.round() <= 6 {
                // A squad unit's turn has just started.
                let me = g.active_unit();
                let name = g.test_name(me).to_string();
                assert_eq!(g.unit(me).faction, Faction::Squad);
                let start = format!("Round {}: {name}'s turn (3 AP).", g.round());
                let at = g.events().iter().rposition(|e| e.text == start).expect("a turn start event");
                let drawn: Vec<Vec<String>> =
                    g.events()[at + 1..].iter().filter_map(|e| drawn_cards(&e.text, &name)).collect();
                assert_eq!(drawn.len(), 1, "seed {seed}, {name}: {:?}", &g.test_event_texts()[at..]);
                assert_eq!(drawn[0].len(), HAND_SIZE, "seed {seed}, {name}: {:?}", drawn[0]);
                let hand_keys: Vec<String> = g.deck(me).unwrap().hand.iter().map(|c| c.key().to_string()).collect();
                assert_eq!(drawn[0], hand_keys, "seed {seed}, {name}");

                for (id, deck) in starting {
                    let Some(e) = g.entity_by_id(id) else { continue };
                    let d = g.deck(e).unwrap();
                    // No card is lost or duplicated.
                    assert_eq!(d.all_cards(), sorted(&deck), "seed {seed}, unit {id}");
                    // Only the active unit holds cards: the others discarded theirs.
                    let expected = if e == me { HAND_SIZE } else { 0 };
                    assert_eq!(d.hand.len(), expected, "seed {seed}, unit {id}, active {name}");
                }
                squad_turns += 1;
                g.act(&Action::EndTurn).unwrap();
            }
            assert!(squad_turns >= 6, "seed {seed}: only {squad_turns} squad turns");
            assert!(
                g.events().iter().any(|e| e.text.contains(" discarded cards into a new draw pile.")),
                "seed {seed}: no reshuffle"
            );
        }
    }

    #[test]
    fn brace_survives_discard() {
        let mut g = Game::new(1);
        // Blightling b next to Ada only, as in `play_brace`.
        g.test_place(5, Hex::new(-1, 0));
        g.test_set_terrain(Hex::new(-1, 1), Terrain::Rock);
        g.test_set_hand(1, &[Card::Brace, Card::Jab]);
        let (ada, b) = (g.test_entity(1), g.test_entity(5));
        g.test_act("play brace");
        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada; then Blightling b attacks Ada.
        let discard = "Ada discards the unplayed hand (Blightling b [5] is awake, 1 hex away): jab.";
        assert!(g.test_event_texts().contains(&discard));
        let d = g.test_deck(1);
        assert!(d.braced);
        assert!(d.hand.is_empty());
        assert_eq!(d.discard, [Card::Brace, Card::Jab]);
        assert_eq!(g.hit_chance(b, ada).brace, BRACE_MODIFIER);

        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Ada [1]: ")).expect("b attacks Ada");
        assert!(attack.contains("brace -20"), "{attack}");
        assert!(g.test_deck(1).braced);
    }

    #[test]
    fn end_turn_description_lists_discards() {
        let mut g = Game::new(1);
        let end_turn = |g: &Game| info_for(g, "end_turn").description;

        // No enemy in sight: the hand is kept.
        g.test_set_ap(1, 1);
        g.test_set_hand(1, &[Card::Brace]);
        assert_eq!(
            end_turn(&g),
            "End the turn of the active unit (1 AP unused, lost; no awake enemy in sight within 6 hexes, unplayed cards \
             kept: brace)."
        );

        // An enemy came near during the turn and 1 AP is left: the hand is kept.
        enemy_in_sight_far(&mut g);
        g.test_set_ap(1, 1);
        g.test_set_hand(1, &[Card::Brace]);
        assert_eq!(
            end_turn(&g),
            "End the turn of the active unit (1 AP unused, lost; no awake enemy in sight was within 6 hexes at the \
             start of the turn, unplayed cards kept: brace)."
        );

        // An enemy in sight since the turn start: AP left and cards in hand.
        g.test_set_awake_enemy_at_turn_start(true);
        assert_eq!(end_turn(&g), "End the turn of the active unit (1 AP unused, lost; unplayed cards discarded: brace).");

        // 0 AP and cards in hand.
        g.test_set_ap(1, 0);
        g.test_set_hand(1, &[Card::Brace, Card::Jab]);
        assert_eq!(end_turn(&g), "End the turn of the active unit (unplayed cards discarded: brace, jab).");

        // Empty hand: as before.
        g.test_set_hand(1, &[]);
        assert_eq!(end_turn(&g), "End the turn of the active unit.");
        g.test_set_ap(1, 3);
        assert_eq!(end_turn(&g), "End the turn of the active unit (3 AP unused, lost).");
    }

    #[test]
    fn render_shows_discard_rule() {
        let text = Game::new(1).render_text();
        let rules = text.lines().find(|l| l.starts_with("RULES:")).expect("a RULES line");
        assert!(
            rules.contains(&format!(
                "a unit draws up to {HAND_SIZE} cards at the start of its turn; at the end of it the unit discards all \
                 unplayed cards if an awake enemy in sight is {DISCARD_RANGE} hexes or less from it, otherwise it keeps \
                 them;"
            )),
            "{rules}"
        );
        let cards_line = text.lines().find(|l| l.starts_with("CARDS: ")).expect("a CARDS line");
        assert!(cards_line.contains(DECK_CYCLE_TEXT), "{cards_line}");
        assert!(
            cards_line.contains("At the end of its turn a unit discards all unplayed cards if an awake enemy in sight is 6"),
            "{cards_line}"
        );
        assert!(!cards_line.contains("stay in the hand"), "{cards_line}");
    }

    // ----- Flank -----

    /// Game seed 1 on a plain map. Ada [1] is active with 3 AP at (0, 0); Blightling a [4] stands
    /// at (2, 0) with Brask [2] next to it at (3, 0). Cog [3] at (-2, 4), Blightling b [5] at
    /// (-5, 0) and Blightling c [6] at (0, -5) are far away. Ada may flank onto (2, -1) and (1, 1).
    fn flank_setup() -> Game {
        let mut g = Game::test_without_apex(1);
        g.test_clear_map();
        g.test_make_active(1);
        g.test_place(1, ORIGIN);
        g.test_place(4, Hex::new(2, 0));
        g.test_place(2, Hex::new(3, 0));
        g.test_place(3, Hex::new(-2, 4));
        // Blightling c starts on (-5, 0) in seed 1, so it moves away before b moves there.
        g.test_place(6, Hex::new(0, -5));
        g.test_place(5, Hex::new(-5, 0));
        assert_eq!(active_name(&g), "Ada");
        assert_eq!(g.vitals(g.test_entity(1)).ap, 3);
        g
    }

    /// The listed flank actions, in order.
    fn flank_texts(g: &Game) -> Vec<String> {
        action_texts(g).into_iter().filter(|t| t.starts_with("flank ")).collect()
    }

    const FLANK_2_M1_DESCRIPTION: &str = "Flank: dash 2 hexes via (1, 0) to (2, -1) and end next to Blightling a [4] \
                                          (already next to it: Brask [2]). Squad attacks on a flanked enemy get flank \
                                          +10.";

    #[test]
    fn parse_flank() {
        let flank = Action::Flank { to: Hex::new(2, -1) };
        for s in ["flank 2 -1", "flank (2, -1)", "flank [2, -1]"] {
            assert_eq!(Action::parse(s).unwrap(), flank, "{s}");
        }
        // Round trip through Display.
        assert_eq!(flank.to_string(), "flank 2 -1");
        assert_eq!(Action::parse(&flank.to_string()).unwrap(), flank);
        assert_eq!(Action::Flank { to: Hex::new(-3, 2) }.to_string(), "flank -3 2");
        assert_eq!(flank.ap_cost(), 1);
        assert_eq!(Action::FLANK_AP, 1);

        // The JSON form round-trips too.
        let json = serde_json::to_value(&flank).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "flank", "to": { "q": 2, "r": -1 } }));
        assert_eq!(serde_json::from_value::<Action>(json).unwrap(), flank);

        // The wrong number of arguments: an error with the help text.
        for s in ["flank", "flank 1", "flank 1 2 3"] {
            let err = Action::parse(s).unwrap_err();
            assert!(err.starts_with(&format!("'{s}' needs two coordinates. ")), "{s}: {err}");
            assert!(err.contains("flank <q> <r>"), "{s}: {err}");
            assert!(err.contains("e.g. 'flank 2 -1'"), "{s}: {err}");
        }
        assert_eq!(
            Action::parse("flank").unwrap_err(),
            "'flank' needs two coordinates. Use 'flank <q> <r>' with the absolute coordinates of a free hex 2 steps \
             away next to an enemy that another squad unit stands next to, e.g. 'flank 2 -1'."
        );
        let err = Action::parse("flank x 1").unwrap_err();
        assert!(err.starts_with("bad q value: x. Use 'flank <q> <r>'"), "{err}");

        // The unknown-action message names the verb and an example.
        let err = Action::parse("fly 1 2").unwrap_err();
        let verbs =
            "Valid verbs: move, climb, mine, flank, go, march, attack, play, salvage, search, absorb, repair, mutate, extract, escape, \
             end_turn.";
        assert!(err.contains(verbs), "{err}");
        assert!(err.contains("'mine 1 -1', 'flank 2 -1', 'attack 4'"), "{err}");
    }

    #[test]
    fn flank_listed() {
        let mut g = flank_setup();
        // A rock next to Ada, so a mine is listed too. It is on no flank path.
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
        assert_eq!(flank_texts(&g), ["flank 2 -1", "flank 1 1"]);

        // After the mines, before the attacks.
        let raw = g.legal_actions_raw();
        let is_flank = |a: &Action| matches!(a, Action::Flank { .. });
        let first = raw.iter().position(is_flank).expect("a flank");
        let last = raw.iter().rposition(is_flank).expect("a flank");
        assert_eq!(&raw[first..=last], [Action::Flank { to: Hex::new(2, -1) }, Action::Flank { to: Hex::new(1, 1) }]);
        assert_eq!(raw[first - 1], Action::Mine { at: Hex::new(-1, 0) });
        assert_eq!(raw[last + 1], Action::Attack { target: 4 });
        assert!(
            raw[..first].iter().all(|a| matches!(a, Action::Move { .. } | Action::Climb { .. } | Action::Mine { .. })),
            "{raw:?}"
        );

        for text in ["flank 2 -1", "flank 1 1"] {
            let info = info_for(&g, text);
            assert_eq!((info.ap_cost, info.hit_chance), (1, None), "{text}");
        }
        assert_eq!(info_for(&g, "flank 2 -1").description, FLANK_2_M1_DESCRIPTION);
        assert_eq!(
            info_for(&g, "flank 1 1").description,
            "Flank: dash 2 hexes via (1, 0) to (1, 1) and end next to Blightling a [4] (already next to it: Brask \
             [2]). Squad attacks on a flanked enemy get flank +10."
        );
        assert!(FLANK_2_M1_DESCRIPTION.contains(&format!("flank {FLANK_BONUS:+}.")));
        // Neither the moves nor the attack changed: Ada can still step onto (1, 0) or shoot a.
        assert!(action_texts(&g).contains(&"move 1 0".to_string()));
    }

    #[test]
    fn flank_moves_and_sets_up_attack() {
        let mut g = flank_setup();
        let ada = g.test_entity(1);
        // From (0, 0), at distance 2: Brask already flanks a, but the distance costs 10.
        let expected = format!(
            "{}% to hit (base 75, flank {FLANK_BONUS:+}, distance -10).",
            clamp_hit(BASE_HIT + FLANK_BONUS + DISTANCE_PENALTY)
        );
        assert!(info_for(&g, "attack 4").description.contains(&expected));

        // A flank uses no rng: the next value is the same before and after.
        let mut rng_before = g.rng.clone();
        let msg = g.test_act("flank 2 -1");
        assert_eq!(rng_before.next_u64(), g.rng.clone().next_u64());
        assert_eq!(msg, "Ada flanks Blightling a [4]: dashes via (1, 0) to (2, -1). AP left: 2.");
        assert_eq!(*g.test_event_texts().last().unwrap(), msg);
        assert_eq!(g.pos(ada), Hex::new(2, -1));
        assert_eq!(g.vitals(ada).ap, 2);
        assert_eq!(active_name(&g), "Ada");

        // Now next to a, with Brask on the other side.
        let info = info_for(&g, "attack 4");
        let flanked = clamp_hit(BASE_HIT + FLANK_BONUS);
        assert!(
            info.description.contains(&format!("{flanked}% to hit (base 75, flank {FLANK_BONUS:+}).")),
            "{}",
            info.description
        );
        assert_eq!(info.hit_chance, Some(flanked));

        // The flank used no roll: the first forced roll goes to the attack.
        g.test_force_rolls(&[50]);
        let msg = g.test_act("attack 4");
        assert!(msg.contains("roll 50"), "{msg}");
        assert_eq!(
            msg,
            format!(
                "Ada attacks Blightling a [4]: {flanked}% to hit (base 75, flank {FLANK_BONUS:+}), roll 50, HIT for 3 \
                 damage. Blightling a HP 9/12. AP left: 0."
            )
        );
        // The attack used Ada's last AP: her turn ended automatically right after it.
        let texts = g.test_event_texts();
        let i = texts.iter().rposition(|t| *t == msg).expect("the attack is logged");
        assert_eq!(texts[i + 1], "Ada ends the turn (all AP used).");
    }

    #[test]
    fn flank_via_avoids_blocks() {
        let via = |g: &Game, text: &str| -> String {
            let desc = info_for(g, text).description;
            let rest = desc.strip_prefix("Flank: dash 2 hexes via ").unwrap_or_else(|| panic!("{desc}"));
            rest[..rest.find(" to ").expect("to")].to_string()
        };

        // Rock on (1, 0): the next free hex next to the destination, in neighbor order.
        let mut g = flank_setup();
        g.test_set_terrain(Hex::new(1, 0), Terrain::Rock);
        assert_eq!(flank_texts(&g), ["flank 2 -1", "flank 1 1"]);
        assert_eq!(via(&g, "flank 2 -1"), "(1, -1)");
        assert_eq!(via(&g, "flank 1 1"), "(0, 1)");

        // A ridge on (1, 0) blocks the way too.
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        assert_eq!(via(&g, "flank 2 -1"), "(1, -1)");
        assert_eq!(
            g.test_act("flank 2 -1"),
            "Ada flanks Blightling a [4]: dashes via (1, -1) to (2, -1). AP left: 2."
        );

        // So does a unit on (1, 0).
        let mut g = flank_setup();
        g.test_place(3, Hex::new(1, 0));
        assert_eq!(via(&g, "flank 2 -1"), "(1, -1)");

        // No free way at all: no flank is listed, and the reason names the blocked way.
        let mut g = flank_setup();
        for h in [Hex::new(1, 0), Hex::new(1, -1), Hex::new(0, 1)] {
            g.test_set_terrain(h, Terrain::Rock);
        }
        assert!(flank_texts(&g).is_empty(), "{:?}", action_texts(&g));
        let err = reject_with_frame(&mut g, "flank 2 -1");
        assert!(err.contains("no free hex without rock or ridge between (0, 0) and (2, -1)"), "{err}");
        assert_eq!(
            err,
            "'flank 2 -1' is not a legal action now: no free hex without rock or ridge between (0, 0) and (2, -1). \
             Call the actions tool for the list."
        );
        assert_eq!(g.pos(g.test_entity(1)), ORIGIN);
    }

    #[test]
    fn flank_rejections() {
        let mut g = flank_setup();

        // Distance 1: use move.
        let err = reject_with_frame(&mut g, "flank 1 0");
        assert!(err.contains("(1, 0) is not 2 hexes from Ada at (0, 0) (distance 1)"), "{err}");
        assert_eq!(
            err,
            "'flank 1 0' is not a legal action now: (1, 0) is not 2 hexes from Ada at (0, 0) (distance 1). Call the \
             actions tool for the list."
        );

        // Rock and ridge at the end.
        let to = Hex::new(2, -1);
        g.test_set_terrain(to, Terrain::Rock);
        let err = reject_with_frame(&mut g, "flank 2 -1");
        assert!(err.contains("is rock"), "{err}");
        assert_eq!(err, "'flank 2 -1' is not a legal action now: (2, -1) is rock. Call the actions tool for the list.");
        g.test_set_terrain(to, Terrain::Ridge);
        let err = reject_with_frame(&mut g, "flank 2 -1");
        assert!(err.contains("a flank cannot end on a ridge"), "{err}");
        assert_eq!(
            err,
            "'flank 2 -1' is not a legal action now: (2, -1) is a ridge: a flank cannot end on a ridge. Call the \
             actions tool for the list."
        );
        g.test_set_terrain(to, Terrain::Plain);

        // Occupied.
        g.test_place(3, to);
        let err = reject_with_frame(&mut g, "flank 2 -1");
        assert!(err.contains("(2, -1) is occupied by Cog"), "{err}");
        assert_eq!(
            err,
            "'flank 2 -1' is not a legal action now: (2, -1) is occupied by Cog. Call the actions tool for the list."
        );
        g.test_place(3, Hex::new(-2, 4));

        // Off the map returns alone.
        assert_eq!(
            reject_with_frame(&mut g, "flank 9 9"),
            "'flank 9 9' is not a legal action now: (9, 9) is off the map. Call the actions tool for the list."
        );

        // 0 AP: nothing is listed. Other failed checks are joined with "; ".
        g.test_set_ap(1, 0);
        assert!(flank_texts(&g).is_empty());
        let err = reject_with_frame(&mut g, "flank 2 -1");
        assert!(err.contains("Ada has 0 AP, a flank needs 1"), "{err}");
        assert_eq!(
            err,
            "'flank 2 -1' is not a legal action now: Ada has 0 AP, a flank needs 1. Call the actions tool for the list."
        );
        let err = reject_with_frame(&mut g, "flank 1 0");
        assert!(
            err.contains(": Ada has 0 AP, a flank needs 1; (1, 0) is not 2 hexes from Ada at (0, 0) (distance 1)."),
            "{err}"
        );
        g.test_set_ap(1, 3);

        // Brask moved away from a: a is no flanked enemy any more.
        g.test_place(2, Hex::new(-3, 3));
        assert!(flank_texts(&g).is_empty(), "{:?}", action_texts(&g));
        let err = reject_with_frame(&mut g, "flank 2 -1");
        assert!(err.contains("no enemy next to (2, -1) has another squad unit next to it"), "{err}");
        assert_eq!(
            err,
            "'flank 2 -1' is not a legal action now: no enemy next to (2, -1) has another squad unit next to it. Call \
             the actions tool for the list."
        );

        // The moving unit does not count: Ada next to a, Brask far away.
        g.test_place(1, Hex::new(1, 0));
        assert_eq!(g.hit_chance(g.test_entity(1), g.test_entity(4)).flank, 0);
        let flank = Action::Flank { to: Hex::new(3, -1) };
        assert!(!g.legal_actions_raw().contains(&flank));
        assert!(flank_texts(&g).is_empty(), "{:?}", action_texts(&g));
        let err = reject_with_frame(&mut g, "flank 3 -1");
        assert!(err.contains("no enemy next to (3, -1) has another squad unit next to it"), "{err}");

        // Nothing changed through the rejections.
        let ada = g.test_entity(1);
        assert_eq!((g.pos(ada), g.vitals(ada).ap), (Hex::new(1, 0), 3));
        assert!(!g.test_event_texts().iter().any(|t| t.contains(" flanks ")));
    }

    #[test]
    fn flank_lists_every_flanked_enemy() {
        let mut g = flank_setup();
        // b next to (2, -1) and to Ada; Cog next to b.
        g.test_place(5, Hex::new(1, -1));
        g.test_place(3, Hex::new(0, -1));
        let texts = flank_texts(&g);
        assert_eq!(texts.iter().filter(|t| *t == "flank 2 -1").count(), 1, "{texts:?}");
        // b's other free neighbors at distance 2 have no way through: (1, -1) and (0, -1) are taken.
        assert_eq!(texts, ["flank 2 -1", "flank 1 1"]);
        let desc = info_for(&g, "flank 2 -1").description;
        assert!(
            desc.contains(
                "Blightling a [4] (already next to it: Brask [2]) and Blightling b [5] (already next to it: Cog [3])"
            ),
            "{desc}"
        );
        // Only a is next to (1, 1).
        assert!(info_for(&g, "flank 1 1").description.contains("end next to Blightling a [4] (already next to it: Brask [2])."));

        let msg = g.test_act("flank 2 -1");
        assert!(msg.starts_with("Ada flanks Blightling a [4] and Blightling b [5]"), "{msg}");
        assert_eq!(msg, "Ada flanks Blightling a [4] and Blightling b [5]: dashes via (1, 0) to (2, -1). AP left: 2.");
        assert_eq!(*g.test_event_texts().last().unwrap(), msg);

        // Several squad units next to the same enemy are listed by id.
        let mut g = flank_setup();
        g.test_place(3, Hex::new(2, 1));
        let desc = info_for(&g, "flank 2 -1").description;
        assert!(desc.contains("Blightling a [4] (already next to it: Brask [2], Cog [3])."), "{desc}");
    }

    #[test]
    fn enemies_never_flank() {
        // Blightling b next to Brask: without the squad-only rule, a could flank Brask onto (4, 0).
        let mut g = flank_setup();
        g.test_place(5, Hex::new(4, -1));
        g.test_make_active(4);
        assert_eq!(active_name(&g), "Blightling a");
        let legal = g.legal_actions_raw();
        assert!(!legal.iter().any(|a| matches!(a, Action::Flank { .. })), "{legal:?}");
        assert!(!matches!(ai::choose_action(&g), Action::Flank { .. }));
        assert_eq!(g.illegal_reason(&Action::Flank { to: Hex::new(4, 0) }), "Blightling a cannot flank");
        assert_eq!(g.illegal_reason(&Action::Flank { to: Hex::new(-4, 4) }), "Blightling a cannot flank");
        assert_eq!(g.illegal_reason(&Action::Flank { to: Hex::new(9, 9) }), "(9, 9) is off the map");

        // Whole games: enemies never get or pick a flank, and no event says one flanks.
        for seed in 1..=20 {
            let mut g = Game::new(seed);
            let mut steps = 0;
            while g.outcome().is_none() && g.round() <= 6 {
                let action = if g.unit(g.active_unit()).faction == Faction::Enemy {
                    let legal = g.legal_actions_raw();
                    assert!(!legal.iter().any(|a| matches!(a, Action::Flank { .. })), "seed {seed}: {legal:?}");
                    let a = ai::choose_action(&g);
                    assert!(!matches!(a, Action::Flank { .. }), "seed {seed}: {a}");
                    a
                } else {
                    Action::EndTurn
                };
                g.apply(&action);
                steps += 1;
                assert!(steps < 5000, "seed {seed}: too many steps");
            }
            assert!(!g.events().iter().any(|e| e.text.contains(" flanks ")), "seed {seed}");
        }
    }

    #[test]
    fn render_shows_flank() {
        let text = Game::new(1).render_text();
        let rules = text.lines().find(|l| l.starts_with("RULES:")).expect("a RULES line");
        assert!(rules.contains("flank = 1 AP, squad only, dash exactly 2 hexes"), "{rules}");
        assert!(
            rules.contains(
                "gives the squad 1 mineral; flank = 1 AP, squad only, dash exactly 2 hexes (through a free hex; no rock \
                 or ridge on the way or at the end) onto a free hex next to an enemy that another squad unit already \
                 stands next to; attack = 2 AP"
            ),
            "{rules}"
        );
    }

    // ----- Threats -----

    /// The THREATS line of `enemy` (for example `Blightling a [4]`) in a text view.
    fn threat_line(text: &str, enemy: &str) -> String {
        let prefix = format!("  {enemy} at ");
        let line = text.lines().find(|l| l.starts_with(&prefix));
        line.unwrap_or_else(|| panic!("no THREATS line for {enemy}: {text}")).to_string()
    }

    /// The `threats` entry of enemy `id` in the JSON state.
    fn threat_json(g: &Game, id: u32) -> serde_json::Value {
        let snap = g.snapshot();
        let threats = snap["threats"].as_array().expect("a threats array");
        threats.iter().find(|t| t["enemy"] == id).cloned().unwrap_or_else(|| panic!("no threat for {id}: {threats:?}"))
    }

    const THREATS_HEADER: &str = "THREATS (each enemy's attack on its next turn if no unit moves first; an enemy \
                                  attacks the squad unit in its range with the highest hit chance, tie: lowest HP, \
                                  then lowest id; with AP for both, it first moves 1 hex (never a climb) when that \
                                  gives a higher hit chance, or the same chance on a lower-HP unit; (lethal) = one \
                                  hit takes all HP of the unit; enemy move = 1 AP, enemy attack = 2 AP)";

    #[test]
    fn threats_single_target() {
        let g = flank_setup();
        let text = g.render_text();
        let lines: Vec<&str> = text.lines().collect();
        let a_line = "  Blightling a [4] at (2, 0): will attack Brask [2]: 75% to hit (base 75), 4 damage.";
        // b and c are 5 hexes from Ada: in sight, but still dormant.
        let b_line = "  Blightling b [5] at (-5, 0): dormant, does nothing on its turn; it wakes when a squad unit comes \
                      within 4 hexes or when it is damaged.";
        let c_line = "  Blightling c [6] at (0, -5): dormant, does nothing on its turn; it wakes when a squad unit comes \
                      within 4 hexes or when it is damaged.";
        assert!(lines.contains(&a_line), "{text}");
        assert!(lines.contains(&b_line), "{text}");
        assert!(text.contains("THREATS (each enemy's attack on its next turn"), "{text}");

        // The header is built from the constant.
        let header = lines.iter().position(|l| l.starts_with("THREATS (")).expect("a THREATS header");
        assert_eq!(lines[header], THREATS_HEADER);
        assert!(lines[header].ends_with(&format!("enemy attack = {} AP)", Action::ATTACK_AP)));

        // Right after SQUAD MATERIALS: the header, one line per enemy by id, the SIGNS or FAR SIGN line
        // of the hidden enemies, the TRACKS line, the WRECKS, CACHES and PODS lines, a blank line, MAP.
        let minerals = lines.iter().position(|l| l.starts_with("SQUAD MATERIALS:")).expect("SQUAD MATERIALS");
        let map = lines.iter().position(|l| l.starts_with("MAP ")).expect("MAP");
        assert!(minerals < header && header < map, "{text}");
        assert_eq!(header, minerals + 1, "{text}");
        assert_eq!(lines[header + 1..header + 4], [a_line, b_line, c_line], "{text}");
        let sign = if g.signs().is_empty() { "FAR SIGN: " } else { "SIGNS: " };
        assert!(lines[header + 4].starts_with(sign), "{text}");
        assert!(lines[header + 5].starts_with("TRACKS: "), "{text}");
        assert!(lines[header + 6].starts_with("WRECKS: "), "{text}");
        assert!(lines[header + 7].starts_with("CACHES: "), "{text}");
        assert!(lines[header + 8].starts_with("PODS: "), "{text}");
        assert_eq!(lines[header + 9..map], [""], "{text}");

        // JSON: one entry per living enemy, by id.
        let snap = g.snapshot();
        let ids: Vec<u64> = snap["threats"].as_array().unwrap().iter().map(|t| t["enemy"].as_u64().unwrap()).collect();
        assert_eq!(ids, [4, 5, 6]);
        let a = threat_json(&g, 4);
        assert_eq!(a["target"], 2);
        let in_range = a["in_range"].as_array().expect("in_range");
        assert_eq!(in_range.len(), 1);
        assert_eq!(in_range[0]["unit"], 2);
        assert_eq!(in_range[0]["hit_chance"]["chance"], 75);
        let hit = g.hit_chance(g.test_entity(4), g.test_entity(2));
        assert_eq!(in_range[0]["hit_chance"], serde_json::to_value(hit).unwrap());
        let b = threat_json(&g, 5);
        assert!(b["target"].is_null(), "{b}");
        assert_eq!(b["in_range"], serde_json::json!([]));
        assert_eq!((a["dormant"].as_bool(), b["dormant"].as_bool()), (Some(false), Some(true)));

        // Awake and out of range: it walks toward the squad.
        let mut g = g;
        g.test_wake(5);
        let line = threat_line(&g.render_text(), "Blightling b [5]");
        assert_eq!(line, "  Blightling b [5] at (-5, 0): no squad unit in range 1; it walks toward the nearest squad unit.");
    }

    #[test]
    fn threats_best_chance_then_lowest_hp() {
        let mut g = flank_setup();
        // Ada and Brask both next to a; b next to Ada (and to a), so a and b flank Ada. Ada stands
        // on a ridge above a and b, Brask on scrub, so that Brace (-20) exactly evens out the gap:
        // Ada 75 + 10 - 15 = 70, Brask 75 - 25 = 50.
        g.test_place(1, Hex::new(1, 0));
        g.test_place(5, Hex::new(1, 1));
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        g.test_set_terrain(Hex::new(3, 0), Terrain::Scrub);
        let on_ada = clamp_hit(BASE_HIT + FLANK_BONUS - HEIGHT_BONUS);
        let on_brask = clamp_hit(BASE_HIT + COVER_SCRUB);
        assert!(on_ada > on_brask);
        assert_eq!(clamp_hit(BASE_HIT + FLANK_BONUS - HEIGHT_BONUS + BRACE_MODIFIER), on_brask);
        let a_base = format!(
            "  Blightling a [4] at (2, 0): will attack Ada [1]: {on_ada}% to hit (base 75, flank {FLANK_BONUS:+}, height \
             -15), 4 damage; also in range: Brask [2] {on_brask}% to hit (base 75, cover -25)."
        );
        let text = g.render_text();
        let lines: Vec<&str> = text.lines().collect();
        assert!(lines.contains(&a_base.as_str()), "{text}");
        let b_line = format!(
            "  Blightling b [5] at (1, 1): will attack Ada [1]: {on_ada}% to hit (base 75, flank {FLANK_BONUS:+}, height \
             -15), 4 damage."
        );
        assert!(lines.contains(&b_line.as_str()), "{text}");

        // JSON: every squad unit in range, by id, with its hit chance.
        let a = threat_json(&g, 4);
        assert_eq!(a["target"], 1);
        let in_range = a["in_range"].as_array().expect("in_range");
        let units: Vec<u64> = in_range.iter().map(|x| x["unit"].as_u64().unwrap()).collect();
        assert_eq!(units, [1, 2]);
        let chances: Vec<u64> = in_range.iter().map(|x| x["hit_chance"]["chance"].as_u64().unwrap()).collect();
        assert_eq!(chances, [on_ada as u64, on_brask as u64]);
        assert_eq!(in_range[0]["hit_chance"]["flank"], FLANK_BONUS);
        assert_eq!(threat_json(&g, 5)["target"], 1);

        // Brask now has the lower HP, but 70% beats 50%: a still attacks Ada.
        g.test_set_hp(2, 4);
        // One hit (4 damage) takes the last 4 HP of Brask.
        let a_lethal = format!("{} (lethal).", a_base.strip_suffix('.').unwrap());
        assert_eq!(threat_line(&g.render_text(), "Blightling a [4]"), a_lethal);
        assert_eq!(threat_json(&g, 4)["target"], 1);
        assert_eq!(g.unit(ai::attack_target(&g, g.test_entity(4)).unwrap()).id, 1);

        // Ada braces: 50% (flank +10, height -15, brace -20), the same as Brask. On the tie, the
        // lower HP wins: a turns to Brask. b has only Ada in range from (1, 1), at 50% now; it
        // moves to (2, 1), next to Brask (3, 0), which a at (2, 0) flanks: 60% on Brask (4 HP).
        g.test_set_hand(1, &[Card::Brace]);
        g.test_act("play brace");
        let text = g.render_text();
        assert_eq!(
            threat_line(&text, "Blightling a [4]"),
            format!(
                "  Blightling a [4] at (2, 0): will attack Brask [2]: {on_brask}% to hit (base 75, cover -25), 4 damage \
                 (lethal); also in range: Ada [1] {on_brask}% to hit (base 75, flank {FLANK_BONUS:+}, height -15, brace -20)."
            )
        );
        assert_eq!(threat_json(&g, 4)["target"], 2);
        assert_eq!(threat_json(&g, 4)["move_to"], serde_json::Value::Null);
        assert_eq!(threat_json(&g, 4)["in_range"][0]["unit"], 1);
        assert_eq!(threat_json(&g, 4)["in_range"][0]["hit_chance"]["brace"], BRACE_MODIFIER);
        assert_eq!(
            threat_line(&text, "Blightling b [5]"),
            format!(
                "  Blightling b [5] at (1, 1): will move to (2, 1), then attack Brask [2]: {}% to hit (base 75, cover \
                 -25, flank {FLANK_BONUS:+}), 4 damage (lethal).",
                clamp_hit(BASE_HIT + COVER_SCRUB + FLANK_BONUS)
            )
        );
        let b = threat_json(&g, 5);
        assert_eq!(b["target"], 2);
        assert_eq!(b["move_to"], serde_json::to_value(Hex::new(2, 1)).unwrap());
        assert_eq!(b["move_to"], serde_json::json!({ "q": 2, "r": 1 }));
        let in_range = b["in_range"].as_array().expect("in_range");
        assert_eq!(in_range.len(), 1, "{b}");
        assert_eq!(in_range[0]["unit"], 2);
        assert_eq!(in_range[0]["hit_chance"]["flank"], FLANK_BONUS);
    }

    #[test]
    fn threat_matches_enemy_attack() {
        let mut g = flank_setup();
        g.test_damage(5, 99);
        g.test_damage(6, 99);
        g.test_set_hp(2, 5);
        assert_eq!(g.outcome(), None);
        let line = threat_line(&g.render_text(), "Blightling a [4]");
        assert!(line.contains("will attack Brask [2]: 75% to hit (base 75)"), "{line}");
        assert_eq!(line, "  Blightling a [4] at (2, 0): will attack Brask [2]: 75% to hit (base 75), 4 damage.");
        assert_eq!(threat_json(&g, 4)["target"], 2);

        // Squad units only end their turns until a has acted (a is first in round 2).
        g.test_force_rolls(&[0]);
        let first = g.events().len();
        let a_attacks = |g: &Game| g.events()[first..].iter().any(|e| e.text.starts_with("Blightling a attacks"));
        let mut turns = 0;
        while !a_attacks(&g) {
            assert_eq!(g.unit(g.active_unit()).faction, Faction::Squad);
            g.act(&Action::EndTurn).unwrap();
            turns += 1;
            assert!(turns <= 3, "{:?}", g.test_event_texts());
        }
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        let attack = texts.iter().find(|t| t.starts_with("Blightling a attacks")).expect("a attacks");
        assert!(attack.starts_with("Blightling a attacks Brask [2]: 75% to hit (base 75), roll 0, HIT"), "{attack}");
        assert_eq!(g.vitals(g.test_entity(2)).hp, 1);
    }

    #[test]
    fn threats_hidden_when_game_over() {
        let mut g = flank_setup();
        assert!(g.render_text().contains("THREATS ("));
        kill_apex(&mut g);
        g.test_damage(2, 99);
        g.test_damage(3, 99);
        g.test_act("extract");
        assert_eq!(g.outcome(), Some(Outcome::Victory));
        let text = g.render_text();
        assert!(!text.lines().any(|l| l.starts_with("THREATS")), "{text}");
        // SQUAD MATERIALS is still followed by the blank line and MAP.
        assert!(text.contains(" or a DEFEAT loses them)\n\nMAP "), "{text}");
        assert_eq!(g.snapshot()["threats"], serde_json::json!([]));
    }

    #[test]
    fn ai_attack_target_unchanged() {
        // The setups of `ai::tests::enemy_ai_attacks_lowest_hp_adjacent`: Blightling b at (1, -1),
        // next to Ada (0, 0) and Brask (1, 0), not next to Cog (0, 1).
        let spot = Hex::new(1, -1);
        // Blightling a is moved far away, so it cannot flank Brask. Then both stand on plain, unflanked: their hit chances are equal and HP decides.
        // (Ada HP, Brask HP, expected target id): the lowest HP, Brask; on an HP tie, the lowest id, Ada.
        for (ada_hp, brask_hp, expected) in [(6, 5, 2), (5, 5, 1)] {
            let mut g = Game::new(1);
            g.test_place(4, Hex::new(0, -5));
            g.test_place(5, spot);
            g.test_set_hp(1, ada_hp);
            g.test_set_hp(2, brask_hp);
            let b = g.test_entity(5);
            assert_eq!(g.hit_chance(b, g.test_entity(1)).chance, g.hit_chance(b, g.test_entity(2)).chance);
            // b has 0 AP now: the target does not depend on AP.
            assert_eq!(g.vitals(b).ap, 0);
            let target = ai::attack_target(&g, b).expect("a target in range");
            assert_eq!(g.unit(target).id, expected);
            assert_eq!(threat_json(&g, 5)["target"], expected);
            // Blightling c is far away: no target, and out of sight, so no threat entry.
            assert_eq!(ai::attack_target(&g, g.test_entity(6)), None);
            let snap = g.snapshot();
            assert!(!snap["threats"].as_array().unwrap().iter().any(|t| t["enemy"] == 6));

            // b attacks that unit on its turn.
            let hp = g.vitals(target).hp;
            let label = g.label(target);
            g.test_force_rolls(&[0]);
            g.act(&Action::EndTurn).unwrap(); // Ada; then Blightling b acts.
            let prefix = format!("Blightling b attacks {label}: ");
            assert!(g.test_event_texts().iter().any(|t| t.starts_with(&prefix)), "{:?}", g.test_event_texts());
            assert_eq!(g.vitals(target).hp, hp - Game::ENEMY_DAMAGE);
        }
    }

    // ----- Automatic end of turn -----

    #[test]
    fn auto_end_turn_at_zero_ap() {
        let mut g = Game::new(1);
        g.test_clear_map();
        let x = g.active_unit();
        let name = g.test_name(x).to_string();
        assert_eq!(g.unit(x).faction, Faction::Squad);
        assert_eq!(g.vitals(x).ap, 3);
        let ends = format!("{name} ends the turn");
        let first_move = |g: &Game| {
            g.legal_actions_raw().into_iter().find(|a| matches!(a, Action::Move { .. })).expect("a legal move")
        };

        // Two moves: AP is left, so the turn goes on.
        for ap_left in [2, 1] {
            let msg = g.act(&first_move(&g)).unwrap();
            assert!(msg.ends_with(&format!("AP left: {ap_left}.")), "{msg}");
            assert_eq!(g.active_unit(), x);
            assert!(!g.test_event_texts().iter().any(|t| t.starts_with(&ends)), "{:?}", g.test_event_texts());
        }

        // The third move uses the last AP: the turn ends as with a manual end_turn.
        let hand = card_keys(&g.test_deck(g.unit(x).id).hand);
        // The next squad unit: the dormant enemies in between pass without a log line.
        let next = g.order[g.active + 1..].iter().copied().find(|e| g.unit(*e).faction == Faction::Squad).expect("next");
        let next_name = g.test_name(next).to_string();
        let round = g.round();
        let first = g.events().len();
        let msg = g.act(&first_move(&g)).unwrap();
        assert!(msg.starts_with(&format!("{name} moves to ")), "{msg}");
        assert!(msg.ends_with("AP left: 0."), "{msg}");
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert_eq!(texts[0], msg);
        assert_eq!(texts[1], format!("{name} ends the turn (all AP used)."));
        // No enemy is in sight: the hand is kept, and no discard is logged.
        assert_eq!(texts[2], format!("{name} keeps the unplayed hand (no awake enemy in sight within 6 hexes): {hand}."));
        assert!(!texts.iter().any(|t| t.contains("discards")), "{texts:?}");
        assert_eq!(texts[3], format!("Round {round}: {next_name}'s turn (3 AP)."));
        assert_ne!(g.active_unit(), x);
        assert_eq!(g.active_unit(), next);
        assert_eq!(card_keys(&g.test_deck(g.unit(x).id).hand), hand);
    }

    #[test]
    fn auto_end_not_after_victory() {
        // Blightlings a and b are dead; c has 3 HP, next to Ada; Brask and Cog are dead. Ada has
        // 2 AP and the attack hits: the third kill. The apex is alive.
        let mut g = Game::test_without_apex(1);
        g.test_damage(4, 99);
        g.test_damage(5, 99);
        g.test_damage(2, 99);
        g.test_damage(3, 99);
        g.test_place(6, Hex::new(-1, 0));
        g.test_set_hp(6, 3);
        g.test_set_ap(1, 2);
        g.test_force_rolls(&[0]);
        let msg = g.test_act("attack 6");
        assert!(msg.ends_with("HIT for 3 damage. Blightling c HP 0/12. AP left: 0."), "{msg}");
        // Kills alone do not end the game: Ada's turn ends at 0 AP as usual, and the dormant
        // enemies pass until her next turn.
        assert_eq!(g.outcome(), None);
        assert!(g.test_event_texts().contains(&"Ada ends the turn (all AP used)."));
        assert_eq!((g.round(), active_name(&g)), (2, "Ada"));
        // The extraction ends the game with AP left: no end-of-turn line after it.
        kill_apex(&mut g);
        let first = g.events().len();
        let msg = g.test_act("extract");
        assert_eq!(g.outcome(), Some(Outcome::Victory));
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                msg.as_str(),
                "VICTORY: the Brassback is destroyed and 1 squad unit extracted. Materials carried home: minerals 0, bio \
                 material 3, apex parts 0."
            ]
        );
        assert!(!texts.iter().any(|t| t.contains("ends the turn")), "{texts:?}");
    }

    #[test]
    fn act_never_leaves_zero_ap_turn() {
        let mut auto_ends = 0;
        for seed in [1, 2, 3, 7, 42] {
            let mut g = Game::new(seed);
            for _ in 0..200 {
                if g.outcome().is_some() {
                    break;
                }
                // Attack if possible, else play a card, else the first move, else end the turn.
                let legal = g.legal_actions_raw();
                let find = |pred: fn(&Action) -> bool| legal.iter().find(|x| pred(x)).cloned();
                let action = find(|x| matches!(x, Action::Attack { .. }))
                    .or_else(|| find(|x| matches!(x, Action::Play { .. })))
                    .or_else(|| find(|x| matches!(x, Action::Move { .. })))
                    .unwrap_or(Action::EndTurn);
                let me = g.active_unit();
                let name = g.test_name(me).to_string();
                let first = g.events().len();
                g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: '{action}' rejected: {e}"));

                if g.outcome().is_none() {
                    let now = g.active_unit();
                    assert_eq!(g.unit(now).faction, Faction::Squad, "seed {seed}");
                    // Exception: a unit that came to the landing zone can still extract.
                    assert!(
                        g.vitals(now).ap > 0 || g.may_extract_at_zero_ap(),
                        "seed {seed}: {} has 0 AP after '{action}'",
                        g.test_name(now)
                    );
                }
                let ended = format!("{name} ends the turn (all AP used).");
                if action != Action::EndTurn && g.events()[first..].iter().any(|e| e.text == ended) {
                    auto_ends += 1;
                }
            }
        }
        assert!(auto_ends > 0, "no automatic end of turn in any seed");
    }

    // ----- Expedition slice 2: fog-safe rejections, go, signs, map text, kept hands -----

    /// Seed 1 on an all-plain map: Ada [1] active at (0, 0) with 3 AP, Brask at (1, 0), Cog at
    /// (0, 1). The six Blightlings stand dormant in the far east, at least 11 hexes from the squad
    /// (out of sight, beyond `SENSE_RANGE`).
    fn open_game() -> Game {
        let mut g = Game::test_without_apex(1);
        g.test_clear_map();
        let far_east = [(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)];
        for (id, (q, r)) in (4..=9).zip(far_east) {
            g.test_place(id, Hex::new(q, r));
        }
        assert_eq!(active_name(&g), "Ada");
        assert!(g.signs().is_empty() && !g.enemy_in_sight());
        g
    }

    fn assert_no_terrain_words(err: &str) {
        for word in ["rock", "ridge", "scrub", "plain", "occupied"] {
            assert!(!err.contains(word), "'{word}' in: {err}");
        }
    }

    #[test]
    fn rejections_never_leak_hidden_hexes() {
        // Unseen: (-7, 0) on a plain map, with a hidden Blightling b on it and each terrain in turn.
        let far = Hex::new(-7, 0);
        for t in [Terrain::Plain, Terrain::Scrub, Terrain::Rock, Terrain::Ridge] {
            let mut g = Game::new(1);
            g.test_clear_map();
            g.test_place(5, far);
            g.map.set(far, t);
            assert_eq!(g.sight(far), Sight::Unseen);
            // `go` accepts the hex with each terrain (see `go_tests`).
            assert_eq!(g.why_not(&Action::Go { to: far }), None);
            for verb in ["move", "climb", "mine", "flank"] {
                let err = g.test_rejection(&format!("{verb} -7 0"));
                assert!(err.contains("(-7, 0) has not been seen yet"), "{t:?}: {err}");
                assert_no_terrain_words(&err);
                assert!(!err.contains("Blightling"), "{err}");
            }
            assert_eq!((g.vitals(g.test_entity(1)).ap, g.pos(g.test_entity(1))), (3, ORIGIN));
        }

        // Remembered: (-2, 0) behind rocks at (-1, 0) and (-1, 1), a ridge with a hidden
        // Blightling a on it.
        let mut g = Game::new(1);
        g.test_clear_map();
        let behind = Hex::new(-2, 0);
        assert_eq!(g.sight(behind), Sight::Visible);
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
        g.test_set_terrain(Hex::new(-1, 1), Terrain::Rock);
        g.test_place(4, behind);
        g.map.set(behind, Terrain::Ridge);
        assert_eq!(g.sight(behind), Sight::Remembered);
        assert!(!g.in_sight(g.test_entity(4)));
        g.test_set_hand(1, &[Card::Jab, Card::Aim]);
        for verb in ["move", "climb", "mine", "flank"] {
            let err = g.test_rejection(&format!("{verb} -2 0"));
            assert!(err.contains("(-2, 0) is not in sight now"), "{err}");
            assert_no_terrain_words(&err);
        }
        // No rejection names the hidden enemy, whatever the action.
        for action in ["move -2 0", "climb -2 0", "mine -2 0", "flank -2 0", "attack 4", "play jab 4", "go -2 0"] {
            let err = g.test_rejection(action);
            assert!(!err.contains("Blightling"), "{err}");
        }
        assert_eq!(
            g.test_rejection("attack 4"),
            "'attack 4' is not a legal action now: no living unit in sight has id 4. Call the actions tool for the list."
        );
        // A hex in sight still gets the full reasons.
        assert!(g.test_rejection("move -1 0").contains("(-1, 0) is rock"));
        assert_eq!((g.vitals(g.test_entity(1)).ap, g.pos(g.test_entity(1))), (3, ORIGIN));
    }

    #[test]
    fn go_walks_up_to_the_ap_and_stops_out_of_ap() {
        let mut g = open_game();
        let first = g.events().len();
        let msg = g.test_act("go -5 0");
        assert_eq!(msg, "Ada goes toward (-5, 0): 3 steps, now at (-3, 0), AP left: 0. Stopped: out of AP.");
        // One move event per step (the same code as 'move'), the summary, then the automatic end.
        // Without the event of a newer track of the Brassback.
        let texts: Vec<&str> =
            g.test_event_texts()[first..].iter().copied().filter(|t| !t.contains(" finds tracks ")).collect();
        assert_eq!(
            texts[..5],
            [
                "Ada moves to (-1, 0). AP left: 2.",
                "Ada moves to (-2, 0). AP left: 1.",
                "Ada moves to (-3, 0). AP left: 0.",
                msg.as_str(),
                "Ada ends the turn (all AP used)."
            ]
        );
        assert_eq!(active_name(&g), "Cog");
        // go is never in the legal list, but it is in the rules.
        assert!(!action_texts(&g).iter().any(|a| a.starts_with("go")));
        let rules = g.render_text().lines().find(|l| l.starts_with("RULES: ")).unwrap().to_string();
        assert!(rules.contains("go q r = repeated move toward a hex, seen or unseen, up to your AP"), "{rules}");
        assert!(rules.contains("it can walk into unseen ground, for example toward the APEX SIGN"), "{rules}");
    }

    /// The preview of a `go` has the steps and the AP of the real walk, or the reason of the rejection, and it changes
    /// nothing. `why_not` agrees with `act` for each hex.
    #[test]
    fn the_go_preview_and_why_not_agree_with_act() {
        let (mut walks, mut rejections) = (0, 0);
        // All hexes near the start, and some far ones.
        let near = |h: &Hex| h.distance(Hex::new(0, 0)) <= 3 || (h.q % 6 == 0 && h.r % 6 == 0);
        for h in Game::new(1).map.iter().map(|(h, _)| h).filter(near).collect::<Vec<_>>() {
            let mut g = Game::new(1);
            let before = g.snapshot();
            let action = Action::Go { to: h };
            let (preview, why) = (g.go_preview(h), g.why_not(&action));
            assert_eq!(g.snapshot(), before);
            let ap = g.active_ap().unwrap().0;
            match g.act(&action) {
                Ok(text) => {
                    let p = preview.unwrap();
                    assert!(why.is_none() && p.ap_cost == p.steps.min(ap), "{h}: {p:?}");
                    // The walk uses the AP of the preview, or it stops earlier.
                    let walked: u32 = text.split_once(": ").unwrap().1.split(' ').next().unwrap().parse().unwrap();
                    assert!(walked >= 1 && walked <= p.ap_cost, "{h}: {text}");
                    walks += 1;
                }
                Err(text) => {
                    let why = why.unwrap();
                    assert!(text.contains(&why) && preview == Err(why), "{h}: {text}");
                    rejections += 1;
                }
            }
        }
        assert!(walks > 5 && rejections > 5, "{walks} {rejections}");
        let g = Game::new(1);
        assert_eq!(g.why_not(&Action::EndTurn), None);
        assert!(g.why_not(&Action::Attack { target: 99 }).unwrap().contains("no living unit in sight"));
    }

    #[test]
    fn go_to_an_adjacent_hex_equals_move() {
        let mut a = open_game();
        let mut b = open_game();
        let moved = a.test_act("move -1 0");
        let went = b.test_act("go -1 0");
        assert_eq!(went, "Ada goes toward (-1, 0): 1 step, now at (-1, 0), AP left: 2. Stopped: reached (-1, 0).");
        assert!(b.test_event_texts().contains(&moved.as_str()));
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.render_text(), b.render_text());
        assert_eq!(a.rng.clone().next_u64(), b.rng.clone().next_u64());
    }

    #[test]
    fn go_stops_when_an_enemy_comes_into_sight() {
        // Blightling a 7 hexes west: hidden; after 2 steps it is 5 away (in sight, still dormant).
        let mut g = open_game();
        g.test_place(4, Hex::new(-7, 0));
        assert!(!g.enemy_in_sight());
        let msg = g.test_act("go -5 0");
        assert_eq!(
            msg,
            "Ada goes toward (-5, 0): 2 steps, now at (-2, 0), AP left: 1. Stopped: enemy now in sight: Blightling a [4]."
        );
        assert_eq!(active_name(&g), "Ada");
        assert!(g.is_dormant(g.test_entity(4)));
    }

    #[test]
    fn go_stops_when_an_enemy_wakes() {
        // Blightling a 5 hexes west: in sight and dormant; one step brings Ada within ALERT_RANGE.
        let mut g = open_game();
        g.test_place(4, Hex::new(-5, 0));
        let a = g.test_entity(4);
        assert!(g.in_sight(a) && g.is_dormant(a));
        let first = g.events().len();
        let msg = g.test_act("go -3 0");
        assert_eq!(
            msg,
            "Ada goes toward (-3, 0): 1 step, now at (-1, 0), AP left: 2. Stopped: enemy woke: Blightling a [4]."
        );
        assert!(!g.is_dormant(a));
        // Without the event of a newer track of the Brassback.
        let texts: Vec<&str> =
            g.test_event_texts()[first..].iter().copied().filter(|t| !t.contains(" finds tracks ")).collect();
        assert_eq!(texts[1], "Blightling a [4] at (-5, 0) notices the squad and starts hunting.");
        assert_eq!(texts[2], msg);
    }

    #[test]
    fn go_avoids_blocked_hexes() {
        // (-2, 0) is 2 steps west of Ada; the only 2-step way passes (-1, 0). Each blocker forces
        // a 3-step detour.
        let mid = Hex::new(-1, 0);
        type Block = fn(&mut Game);
        let blockers: [(&str, Block); 4] = [
            ("rock", |g| g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock)),
            ("ridge", |g| g.test_set_terrain(Hex::new(-1, 0), Terrain::Ridge)),
            ("unit", |g| g.test_place(3, Hex::new(-1, 0))),
            ("rock next to unseen ground", |g| {
                g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
                g.fog.test_forget(Hex::new(0, -1));
                g.fog.test_forget(Hex::new(-1, 1));
            }),
        ];
        for (what, block) in blockers {
            let mut g = open_game();
            block(&mut g);
            let first = g.events().len();
            let msg = g.test_act("go -2 0");
            assert!(
                msg.contains(
                    ": 3 steps, now at (-2, 0), AP left: 0. Whole route: 3 steps, 3 done (straight distance 2). Stopped: reached (-2, 0); \
                     out of AP."
                ),
                "{what}: {msg}"
            );
            let stepped_on_mid = g.events()[first..].iter().any(|e| e.text.starts_with(&format!("Ada moves to {mid}.")));
            assert!(!stepped_on_mid, "{what}: {:?}", &g.test_event_texts()[first..]);
        }
    }

    #[test]
    fn go_rejections_spend_nothing() {
        let mut g = open_game();
        let reject = |g: &mut Game, action: &str| -> String {
            let err = g.test_rejection(action);
            assert!(err.starts_with(&format!("'{action}' is not a legal action now: ")), "{err}");
            err
        };
        // A known hex walled in by rock: rock blocks the route.
        g.test_place(1, ORIGIN);
        let walled = Hex::new(-3, 0);
        for n in walled.neighbors() {
            g.test_set_terrain(n, Terrain::Rock);
        }
        assert_eq!(g.sight(walled), Sight::Remembered);
        let err = reject(&mut g, "go -3 0");
        assert!(err.contains(": rock blocks every known route to (-3, 0); mine a rock or pick another hex."), "{err}");
        // Known targets that go cannot end on, the own hex, off the map, 0 AP.
        assert!(reject(&mut g, "go -2 0").contains("(-2, 0) is rock"));
        g.test_set_terrain(Hex::new(0, -1), Terrain::Ridge);
        assert!(reject(&mut g, "go 0 -1").contains("(0, -1) is a ridge: go does not climb"));
        assert!(reject(&mut g, "go 1 0").contains("(1, 0) is occupied by Brask [2]"));
        assert!(reject(&mut g, "go 0 0").contains("Ada already stands on (0, 0)"));
        assert!(reject(&mut g, "go 13 0").contains("(13, 0) is off the map"));
        assert_eq!((g.vitals(g.test_entity(1)).ap, g.pos(g.test_entity(1))), (3, ORIGIN));
        g.test_set_ap(1, 0);
        assert!(reject(&mut g, "go 0 -2").contains("Ada has 0 AP"));
        assert_eq!(g.pos(g.test_entity(1)), ORIGIN);
        assert_eq!(active_name(&g), "Ada");
    }

    #[test]
    fn parse_go() {
        let go = Action::Go { to: Hex::new(3, -2) };
        assert_eq!(Action::parse("go 3 -2").unwrap(), go);
        assert_eq!(Action::parse("go (3, -2)").unwrap(), go);
        assert_eq!(go.to_string(), "go 3 -2");
        assert_eq!(Action::parse(&go.to_string()).unwrap(), go);
        let json = serde_json::to_value(&go).unwrap();
        assert_eq!(json, serde_json::json!({ "kind": "go", "to": { "q": 3, "r": -2 } }));
        assert_eq!(serde_json::from_value::<Action>(json).unwrap(), go);
        for s in ["go", "go 1", "go 1 2 3"] {
            let err = Action::parse(s).unwrap_err();
            assert!(err.contains("Use 'go <q> <r>'") && err.contains("e.g. 'go 3 -2'"), "{s}: {err}");
        }
        assert!(Action::parse("go x 1").unwrap_err().starts_with("bad q value: x. Use 'go <q> <r>'"));
    }

    /// The script that follows the signs with `go` (slice 2 measurements and replay). The active
    /// squad unit attacks when it can. Otherwise it takes a sign: its own first, else the first one
    /// in the list (lowest unit id, nearest band). It goes to the hex it can reach this turn (known,
    /// on a free path of at most its AP in steps) in the sign's direction from itself that needs the
    /// most steps (tie: lowest `Hex`). With no sign, or no such hex, it goes to the reachable hex
    /// farthest from (0, 0) (tie: lowest `Hex`). It reads only what players see (signs, known
    /// tiles, units in sight). With nothing to reach it ends the turn.
    fn sign_policy(g: &Game) -> Action {
        let legal = g.legal_actions_raw();
        if let Some(a) = legal.iter().find(|a| matches!(a, Action::Attack { .. })) {
            return a.clone();
        }
        let me = g.active_unit();
        let (id, here, ap) = (g.unit(me).id, g.pos(me), g.vitals(me).ap);
        let signs = g.signs();
        let sign = signs.iter().find(|s| s.unit == id).or(signs.first());
        let reach: Vec<(Hex, u32)> =
            g.go_reachable().into_iter().filter(|(h, (steps, _))| *h != here && *steps <= ap).map(|(h, (s, _))| (h, s)).collect();
        let toward = sign.and_then(|s| {
            reach
                .iter()
                .filter(|(h, _)| vision::direction(here, *h) == Some(s.direction))
                .min_by_key(|(h, steps)| (Reverse(*steps), *h))
                .map(|(h, _)| *h)
        });
        let outward = || reach.iter().min_by_key(|(h, _)| (Reverse(h.distance(ORIGIN)), *h)).map(|(h, _)| *h);
        toward.or_else(outward).map_or(Action::EndTurn, |to| Action::Go { to })
    }

    /// Plays `sign_policy` on `seed` until the first enemy wakes or round `max_round` ends.
    /// Returns the round of the first wake (or `None`) and the actions played.
    fn sign_walk(seed: u64, max_round: u32) -> (Option<u32>, Vec<Action>) {
        let mut g = Game::new(seed);
        let mut script = Vec::new();
        for _ in 0..500 {
            if g.test_dormant_ids().len() < Game::ENEMIES.len() + SPITTERS.len() {
                return (Some(g.round()), script);
            }
            if g.outcome().is_some() || g.round() > max_round {
                break;
            }
            let action = sign_policy(&g);
            g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: {action}: {e}"));
            script.push(action);
        }
        (None, script)
    }

    #[test]
    fn replay_with_go_is_deterministic() {
        // The Spitters are near the start: many walks wake an enemy after one or two `go` actions.
        let goes = |script: &[Action]| script.iter().filter(|a| matches!(a, Action::Go { .. })).count();
        let (seed, script) = (1..=50)
            .map(|seed| (seed, sign_walk(seed, 8).1))
            .find(|(_, script)| goes(script) >= 3)
            .expect("a walk with 3 or more go actions on seeds 1-50");
        let run = || {
            let mut g = Game::new(seed);
            for action in &script {
                g.act(action).unwrap();
            }
            g
        };
        let (a, b) = (run(), run());
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.events(), b.events());
        assert_eq!(a.render_text(), b.render_text());
        assert_eq!(a.rng.clone().next_u64(), b.rng.clone().next_u64());
        assert!(a.events().iter().any(|e| e.text.contains(" goes toward ")));
    }

    #[test]
    fn signs_point_to_hidden_enemies() {
        /// Ada alone at (0, 0) on a plain map with Blightling a at `at`.
        fn ada_alone_with_a(at: Hex) -> Game {
            let mut g = open_game();
            for id in [2, 3, 5, 6, 7, 8, 9] {
                g.test_remove(id);
            }
            g.test_place(4, at);
            g
        }
        let signs_line = |g: &Game| g.render_text().lines().find(|l| l.starts_with("SIGNS: ")).map(str::to_string);

        // Beyond SENSE_RANGE: no sign, no SIGNS line.
        let g = ada_alone_with_a(Hex::new(-SENSE_RANGE - 1, 0));
        assert!(g.signs().is_empty());
        assert_eq!(signs_line(&g), None);
        assert_eq!(g.snapshot()["signs"], serde_json::json!([]));

        // One sign in each of the six sectors, 6 hexes away (out of sight).
        for (d, name) in crate::hex::DIRECTIONS.iter().zip(vision::DIRECTION_NAMES) {
            let at = Hex::new(6 * d.q, 6 * d.r);
            let g = ada_alone_with_a(at);
            assert!(!g.in_sight(g.test_entity(4)));
            assert_eq!(g.signs(), [Sign { unit: 1, direction: name, band: "4-6", count: 1 }]);
            let line = signs_line(&g).expect("a SIGNS line");
            assert_eq!(line, format!("SIGNS: Ada [1] senses movement to the {name}, 4-6 hexes away"));
            assert_eq!(
                g.snapshot()["signs"],
                serde_json::json!([{ "unit": 1, "direction": name, "band": "4-6", "count": 1 }])
            );
            // Never the position, the id or the state of the enemy.
            let json = g.snapshot()["signs"].to_string();
            for leak in [at.to_string(), format!("{} {}", at.q, at.r), "[4]".into(), "Blightling".into(), "dormant".into()] {
                assert!(!line.contains(&leak) && !json.contains(&leak), "{leak}: {line} {json}");
            }
            let json_without_band = json.replace("4-6", "");
            assert!(!json.contains("\"q\"") && !json.contains("pos") && !json_without_band.contains('4'), "{json}");
            assert!(!line.contains('('), "{line}");
        }

        // An enemy in sight leaves no sign.
        let g = ada_alone_with_a(Hex::new(-5, 0));
        assert!(g.in_sight(g.test_entity(4)) && g.signs().is_empty());
        // Hidden behind a rock 2 hexes away: band 1-3. Hidden 6 hexes away: band 4-6.
        let mut g = ada_alone_with_a(Hex::new(-2, 0));
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
        assert_eq!(g.signs(), [Sign { unit: 1, direction: "W", band: "1-3", count: 1 }]);
        let g = ada_alone_with_a(Hex::new(0, 6));
        assert_eq!(g.signs(), [Sign { unit: 1, direction: "SE", band: "4-6", count: 1 }]);

        // The nearest squad unit senses; signs are sorted by unit id.
        let mut g = open_game();
        g.test_place(4, Hex::new(7, 0)); // Brask 6 away, Ada 7.
        g.test_place(5, Hex::new(-6, 0)); // Ada 6 away, Cog 7.
        assert_eq!(
            signs_line(&g).unwrap(),
            "SIGNS: Ada [1] senses movement to the W, 4-6 hexes away; Brask [2] senses movement to the E, 4-6 hexes away"
        );
        // The rule is in the text.
        let text = g.render_text();
        assert!(text.contains("\nSENSING: each hidden enemy within 6 hexes of the squad leaves a sign"), "{text}");
        assert!(text.contains("band (1-3 or 4-6 hexes)") && text.contains("'(N hidden)'"), "{text}");
        // Bands beyond 6 hexes are only for the apex sign and the far sign.
        assert!(!text.lines().any(|l| l.contains("7-9") && !l.starts_with("APEX: ")), "{text}");
    }

    #[test]
    fn map_rows_name_the_first_drawn_q() {
        // Ada walks out and back, so the map has visible, remembered and unseen hexes.
        let mut g = Game::new(1);
        g.test_place(1, Hex::new(-3, 0));
        g.test_place(1, ORIGIN);
        let text = g.render_text();
        assert!(text.contains("each hex is 2 characters wide; the first glyph of a row is the first q listed"), "{text}");
        assert!(text.contains("p plain   s scrub   r ridge   k rock   (blank) never seen"), "{text}");
        let mut remembered = 0;
        for r in -Game::MAP_RADIUS..=Game::MAP_RADIUS {
            let prefix = format!("  r={r:>3} | ");
            let line = text.lines().find(|l| l.starts_with(&prefix)).expect("a map row");
            let (cells, suffix) = line[prefix.len()..].rsplit_once("  (").expect("a suffix");
            if suffix == "nothing seen)" {
                assert!(cells.trim().is_empty(), "{line}");
                continue;
            }
            let range = suffix.strip_prefix("q ").and_then(|s| s.strip_suffix(" drawn)")).expect("(q a..b drawn)");
            let (first, last) = range.split_once("..").expect("a..b");
            let (first, last): (i32, i32) = (first.parse().unwrap(), last.parse().unwrap());
            // The first glyph of the row is the hex at the first q; then 2 characters per q.
            let start = cells.find(|c| c != ' ').expect("a glyph");
            let cells: Vec<char> = cells.chars().collect();
            for q in first..=last {
                let glyph = cells.get(start + 2 * (q - first) as usize).copied().unwrap_or(' ');
                assert_eq!(glyph, g.map_glyph(Hex::new(q, r)), "q={q}: {line}");
                remembered += usize::from(g.sight(Hex::new(q, r)) == Sight::Remembered);
            }
            assert_ne!(g.map_glyph(Hex::new(first, r)), ' ', "{line}");
            assert_ne!(g.map_glyph(Hex::new(last, r)), ' ', "{line}");
        }
        assert!(remembered > 0);
        // Ada's '1' at (0, 0) by counting from the suffix of row 0.
        let row0 = text.lines().find(|l| l.starts_with("  r=  0 | ")).unwrap();
        let (cells, suffix) = row0["  r=  0 | ".len()..].rsplit_once("  (q ").unwrap();
        let first: i32 = suffix.split("..").next().unwrap().parse().unwrap();
        let start = cells.find(|c| c != ' ').unwrap();
        assert_eq!(cells.chars().nth(start + 2 * (0 - first) as usize), Some('1'), "{row0}");
    }

    #[test]
    fn hand_is_kept_while_no_enemy_is_in_sight() {
        use Card::{Aim, Brace, Jab};
        let mut g = open_game();
        g.test_set_piles(1, &[Jab, Brace, Aim, Aim], &[Brace, Jab], &[]);
        g.test_act("play brace");
        let first = g.events().len();
        g.test_act("end_turn");
        let texts = &g.test_event_texts()[first..];
        assert_eq!(
            texts[..2],
            [
                "Ada ends the turn (2 AP unused, lost).",
                "Ada keeps the unplayed hand (no awake enemy in sight within 6 hexes): jab."
            ]
        );
        assert!(!texts.iter().any(|t| t.contains("discards")), "{texts:?}");
        assert_eq!(g.test_deck(1).hand, [Jab]);
        // Next turn: the kept card stays, one card tops the hand up to HAND_SIZE.
        while active_name(&g) != "Ada" {
            g.test_act("end_turn");
        }
        assert_eq!(g.test_deck(1).hand, [Jab, Jab]);
        assert_eq!(pile_sizes(&g, 1), (HAND_SIZE, 3, 1));
        assert!(g.test_event_texts().contains(&"Ada draws jab. Hand: jab, jab."));
        // A full kept hand draws nothing.
        g.test_act("end_turn");
        while active_name(&g) != "Ada" {
            g.test_act("end_turn");
        }
        assert_eq!((g.test_deck(1).hand.as_slice(), pile_sizes(&g, 1)), ([Jab, Jab].as_slice(), (2, 3, 1)));

        // With an enemy in sight the old rule applies: the unplayed hand is discarded.
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        g.test_set_piles(1, &[Jab, Brace], &[Brace, Jab], &[]);
        g.test_act("play brace");
        g.test_act("end_turn");
        assert!(g.test_event_texts().contains(&format!("Ada discards the unplayed hand {F_IS_AWAKE}: jab.").as_str()));
        assert!(!g.test_event_texts().iter().any(|t| t.starts_with("Ada keeps")));
        assert_eq!(pile_sizes(&g, 1), (0, 2, 2));
    }

    #[test]
    fn a_hand_never_exceeds_the_hand_size() {
        use Card::{Aim, Brace, Jab};
        let mut g = open_game();
        g.test_set_piles(1, &[Jab], &[Aim, Jab, Brace], &[]);
        g.test_act("end_turn");
        assert_eq!(g.test_deck(1).hand.len(), 3);
        while active_name(&g) != "Ada" {
            g.test_act("end_turn");
        }
        let d = g.test_deck(1);
        assert!(d.hand.len() <= HAND_SIZE);
        assert_eq!((d.hand.as_slice(), d.discard.as_slice(), d.draw.as_slice()), ([Aim, Jab].as_slice(), [Brace].as_slice(), [Jab].as_slice()));
        assert!(g.test_event_texts().contains(&"Ada discards brace (hand limit 2)."));
    }

    /// Slice 2 numbers for seeds 1-20 (run with `--nocapture` to see them): the distance from
    /// (0, 0) to the nearest enemy, the seeds with a sign at round 1, and the seeds in which
    /// `sign_policy` wakes the first enemy within 6 rounds.
    #[test]
    fn slice2_measurements() {
        let mut nearest = Vec::new();
        let mut with_sign = Vec::new();
        let mut woke = Vec::new();
        for seed in 1..=20 {
            let g = Game::new(seed);
            let d = g
                .units
                .iter()
                .filter(|e| g.unit(**e).faction == Faction::Enemy)
                .map(|e| g.pos(*e).distance(ORIGIN))
                .min()
                .unwrap();
            nearest.push(d);
            if !g.signs().is_empty() {
                with_sign.push(seed);
            }
            woke.push((seed, sign_walk(seed, 6).0));
        }
        let mut sorted_d = nearest.clone();
        sorted_d.sort_unstable();
        let median = (sorted_d[9] + sorted_d[10]) as f64 / 2.0;
        let woken = woke.iter().filter(|(_, r)| r.is_some()).count();
        println!(
            "nearest enemy distance: min {}, median {median}, max {} ({nearest:?})",
            sorted_d[0], sorted_d[19]
        );
        println!("sign at round 1 in {} of 20 seeds: {with_sign:?}", with_sign.len());
        println!("sign_policy woke the first enemy within 6 rounds in {woken} of 20 seeds: {woke:?}");
        // The Spitters are nearer than the Blightlings.
        assert!(sorted_d[0] >= spitter::SPITTER_MIN_SQUAD_DISTANCE);
        assert!(woken >= 15, "{woke:?}");
    }

    // ----- Expedition slice 3: merged signs, the blight clock, hand notes -----

    #[test]
    fn no_sign_beyond_six_hexes() {
        assert_eq!(SENSE_RANGE, 6);
        let mut g = open_game();
        // Blightling a 7 hexes west of Ada (8 from Brask and Cog): hidden, no sign.
        g.test_place(4, Hex::new(-7, 0));
        assert!(!g.in_sight(g.test_entity(4)));
        assert!(g.signs().is_empty());
        assert!(!g.render_text().contains("SIGNS: "));
        // One hex closer: a sign in band 4-6.
        g.test_place(4, Hex::new(-6, 0));
        assert_eq!(g.signs(), [Sign { unit: 1, direction: "W", band: "4-6", count: 1 }]);
    }

    #[test]
    fn signs_merge_same_unit_direction_and_band() {
        let signs_line = |g: &Game| g.render_text().lines().find(|l| l.starts_with("SIGNS: ")).map(str::to_string);
        // Two hidden enemies west of Ada, both 6 away (Cog is 7 and 6 away; a tie goes to Ada).
        let mut g = open_game();
        g.test_place(4, Hex::new(-6, 0));
        g.test_place(5, Hex::new(-6, 1));
        assert_eq!(g.signs(), [Sign { unit: 1, direction: "W", band: "4-6", count: 2 }]);
        assert_eq!(signs_line(&g).unwrap(), "SIGNS: Ada [1] senses movement to the W, 4-6 hexes away (2 hidden)");
        let json = g.snapshot()["signs"].clone();
        assert_eq!(json, serde_json::json!([{ "unit": 1, "direction": "W", "band": "4-6", "count": 2 }]));
        let keys: Vec<&String> = json[0].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["band", "count", "direction", "unit"]);
        for leak in ["(-6, 0)", "(-6, 1)", "[4]", "[5]", "Blightling", "dormant", "hunting"] {
            assert!(!signs_line(&g).unwrap().contains(leak) && !json.to_string().contains(leak), "{leak}");
        }

        // One enemy: no suffix.
        g.test_place(5, Hex::new(12, 3));
        assert_eq!(signs_line(&g).unwrap(), "SIGNS: Ada [1] senses movement to the W, 4-6 hexes away");

        // Different directions stay two signs, sorted by unit, band, then direction (NW before W).
        g.test_place(5, Hex::new(0, -6));
        assert_eq!(
            g.signs(),
            [
                Sign { unit: 1, direction: "NW", band: "4-6", count: 1 },
                Sign { unit: 1, direction: "W", band: "4-6", count: 1 }
            ]
        );
        assert_eq!(
            signs_line(&g).unwrap(),
            "SIGNS: Ada [1] senses movement to the NW, 4-6 hexes away; Ada [1] senses movement to the W, 4-6 hexes away"
        );
        // The same direction, but another band: two signs, the nearer band first.
        let mut g = open_game();
        g.test_place(4, Hex::new(-6, 0));
        g.test_place(5, Hex::new(-2, 0));
        g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
        assert_eq!(
            g.signs(),
            [
                Sign { unit: 1, direction: "W", band: "1-3", count: 1 },
                Sign { unit: 1, direction: "W", band: "4-6", count: 1 }
            ]
        );
    }

    #[test]
    fn blight_rises_each_round_after_round_five() {
        let levels: Vec<u32> = (1..=20).map(blight_for_round).collect();
        assert_eq!(levels, [0, 0, 0, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]);
        assert_eq!((MUTATION_PER_ROUND_AFTER, MUTATION_LIMIT, TURN_LIMIT), (5, 12, 15));

        let mut g = open_game();
        assert_eq!(g.blight(), (0, 15));
        while g.round() <= 19 {
            let (level, limit) = g.blight();
            assert_eq!(level, blight_for_round(g.round()), "round {}", g.round());
            assert!(level <= limit);
            let text = g.render_text();
            let first = text.lines().next().unwrap();
            assert!(first.contains("| piles: draw "), "{first}");
            assert!(first.contains(" | KILLS 0 | "), "{first}");
            // The real number of rounds until the limit (round 20).
            let left = 20u32.saturating_sub(g.round());
            assert_eq!(g.blight_rounds_left(), left, "round {}", g.round());
            if level > 0 {
                assert_eq!(left, 15 - level);
            }
            let start = if g.round() <= 5 { "starts to rise in round 6, then " } else { "" };
            let header = format!(
                "BLIGHT {level}/15 ({start}rises each round; mutation of a squad unit = blight + 2 per own kill + 3 per \
                 absorbed pod; a unit turns into an enemy at mutation 15)"
            );
            assert!(first.ends_with(&header), "{first}");
            let json = g.snapshot();
            assert_eq!(json["blight"], serde_json::json!({ "level": level, "limit": 15, "rounds_left": left }));
            g.test_act("end_turn");
        }
        assert_eq!(g.blight(), (15, 15));
        assert_eq!(g.snapshot()["blight"]["rounds_left"], 0);
        let texts = g.test_event_texts();
        assert!(
            texts.contains(
                &"The blight grows: BLIGHT 1/15 (rises each round; mutation of a squad unit = blight + 2 per own kill + 3 \
                  per absorbed pod; a unit turns into an enemy at mutation 15)."
            ),
            "{texts:?}"
        );
        let limit_text = "BLIGHT 15/15 (limit reached: each squad unit turns into an enemy at the start of its turn)";
        assert!(texts.contains(&format!("The blight grows: {limit_text}.").as_str()));
        assert_eq!(texts.iter().filter(|t| t.starts_with("The blight grows: ")).count(), 15);
        // The rule is in the text, and no new fixed text names a single Blightling.
        let mut g = open_game();
        g.test_set_blight(TURN_LIMIT);
        assert!(g.render_text().lines().next().unwrap().ends_with(limit_text));
        let text = g.render_text();
        assert!(text.contains("\nBLIGHT: a squad-wide level"), "{text}");
        assert!(text.contains("that rises by 1 at the start of each round from round 6 (round 6 = 1)"), "{text}");
        for t in texts.iter().filter(|t| t.contains("blight")) {
            assert!(!t.contains("Blightling"), "{t}");
        }
        // An outside level (tests only): rounds_left is 15 - level.
        for level in 1..=15 {
            g.test_set_blight(level);
            assert_eq!(g.snapshot()["blight"]["rounds_left"], 15 - level);
        }
    }

    #[test]
    fn replay_gives_the_same_blight_and_hp() {
        let run = || {
            let mut g = Game::new(5);
            while g.round() < 19 && g.outcome().is_none() {
                g.test_act("end_turn");
            }
            g
        };
        let (a, b) = (run(), run());
        assert_eq!(a.blight(), (14, 15));
        assert_eq!(a.blight(), b.blight());
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.events(), b.events());
        let hps = |g: &Game| (1..=3).filter_map(|id| g.entity_by_id(id)).map(|e| g.vitals(e).hp).collect::<Vec<_>>();
        assert_eq!(hps(&a), hps(&b));
        // The blight itself takes no HP, also not at mutation 12 to 14.
        assert_eq!((a.round(), active_name(&a)), (19, "Ada"));
        assert_eq!(hps(&a), [10, 10, 10]);
    }

    #[test]
    fn hand_note_lists_the_cards_that_would_be_discarded() {
        use Card::{Aim, Brace, Jab};
        // No enemy in sight: no notes at all, whatever the AP.
        let mut g = open_game();
        g.test_set_hand(1, &[Aim, Jab]);
        assert!(g.action_notes().is_empty());
        g.test_set_ap(1, 1);
        assert!(g.action_notes().is_empty());

        // An enemy in sight since the turn start (5 hexes away, so jab cannot reach it).
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        g.test_set_awake_enemy_at_turn_start(true);
        g.test_set_hand(1, &[Aim, Jab]);
        assert_eq!(
            g.action_notes(),
            [format!(
                "HAND NOTE: at end of turn these cards would be discarded {F_IS_AWAKE}: aim, jab (aim needs a target in \
                 range now; jab needs an adjacent enemy)"
            )]
        );
        // Exactly the cards in hand, in hand order.
        g.test_set_hand(1, &[Brace, Aim]);
        let note = format!(
            "HAND NOTE: at end of turn these cards would be discarded {F_IS_AWAKE}: brace, aim (aim needs a target in range now)"
        );
        assert_eq!(g.action_notes(), [note]);
        // An empty hand: no HAND NOTE.
        g.test_set_hand(1, &[]);
        assert!(g.action_notes().is_empty());
    }

    #[test]
    fn note_when_too_few_ap_for_an_attack() {
        use Card::{Aim, Jab};
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        g.test_set_awake_enemy_at_turn_start(true);
        g.test_set_hand(1, &[Jab, Aim]);
        // 2 AP: an attack fits, no NOTE.
        g.test_set_ap(1, 2);
        assert!(!g.action_notes().iter().any(|n| n.starts_with("NOTE: ")), "{:?}", g.action_notes());
        // 1 AP: the NOTE line, with the real costs.
        g.test_set_ap(1, 1);
        let notes = g.action_notes();
        assert_eq!(notes.len(), 2, "{notes:?}");
        assert!(notes[0].starts_with("HAND NOTE: "), "{notes:?}");
        // Aim is not legal with 1 AP: the NOTE does not list it, and the HAND NOTE says why.
        assert!(notes[0].contains("aim and a jab need 2 AP"), "{notes:?}");
        assert_eq!(notes[1], "NOTE: 1 AP left; an attack costs 2. Cards that cost 1 AP: jab.");
        assert_eq!(Action::ATTACK_AP, 2);
        assert!(Card::ALL.iter().all(|c| c.ap_cost() == cards::CARD_AP));
        // No cards: the line says so.
        g.test_set_hand(1, &[]);
        assert_eq!(g.action_notes(), ["NOTE: 1 AP left; an attack costs 2. No card in hand works with 1 AP."]);
    }

    #[test]
    fn go_into_sight_with_one_ap_keeps_the_hand() {
        use Card::{Aim, Brace, Jab};
        // Blightling a 7 hexes west: go stops after 2 steps with 1 AP, the enemy in sight.
        let mut g = open_game();
        g.test_set_piles(1, &[Jab, Jab, Brace], &[Aim], &[]);
        g.test_place(4, Hex::new(-7, 0));
        g.test_act("go -5 0");
        assert_eq!((active_name(&g), g.vitals(g.test_entity(1)).ap), ("Ada", 1));
        assert!(g.enemy_in_sight());
        // Still dormant: no note at all. Awake (for example after an attack): the rule below.
        assert!(g.action_notes().is_empty());
        g.test_wake(4);
        assert!(g.awake_enemy_in_sight());
        // Nothing would be lost, so no HAND NOTE; the NOTE says the hand is kept.
        let notes = g.action_notes();
        assert_eq!(
            notes,
            [
                "NOTE: 1 AP left; an attack costs 2. No card in hand works with 1 AP. Ending the turn now keeps the hand (no \
                 awake enemy in sight was within 6 hexes at the start of the turn)."
            ]
        );
        let first = g.events().len();
        g.test_act("end_turn");
        let texts = &g.test_event_texts()[first..];
        assert_eq!(
            texts[..2],
            [
                "Ada ends the turn (1 AP unused, lost).",
                "Ada keeps the unplayed hand (no awake enemy in sight was within 6 hexes at the start of the turn): aim."
            ]
        );
        assert!(!texts.iter().any(|t| t.starts_with("Ada discards")), "{texts:?}");
        // Next turn: the kept card stays and the hand is topped up, never above HAND_SIZE.
        while active_name(&g) != "Ada" {
            g.test_act("end_turn");
        }
        let d = g.test_deck(1);
        assert_eq!(d.hand, [Aim, Jab]);
        assert!(d.hand.len() <= HAND_SIZE);
        // The enemy was in sight at this turn start: the old discard rule applies again.
        assert!(g.awake_enemy_at_turn_start);
        g.test_set_ap(1, 1);
        g.test_act("end_turn");
        assert!(ada_discards(&g, "Blightling a [4]", "aim, jab"), "{:?}", g.test_event_texts());
    }

    /// True when an event says that Ada discards `cards` because `enemy` is awake, at any distance.
    fn ada_discards(g: &Game, enemy: &str, cards: &str) -> bool {
        let (start, end) = (format!("Ada discards the unplayed hand ({enemy} is awake, "), format!(" away): {cards}."));
        g.test_event_texts().iter().any(|t| t.starts_with(&start) && t.ends_with(&end))
    }

    #[test]
    fn enemy_in_sight_at_turn_start_still_discards() {
        use Card::{Aim, Brace, Jab};
        // Blightling f 5 hexes west, dormant, in sight from Ada's next turn start on.
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        while active_name(&g) != "Ada" || g.round() < 2 {
            g.test_act("end_turn");
        }
        assert!(g.awake_enemy_at_turn_start);
        g.test_set_piles(1, &[Jab, Brace], &[Aim, Jab], &[]);
        // Spend AP down to 1 with no card played: the hand is still discarded.
        g.test_set_ap(1, 1);
        g.test_act("end_turn");
        assert!(ada_discards(&g, "Blightling f [9]", "aim, jab"), "{:?}", g.test_event_texts());
        assert!(!g.test_event_texts().iter().any(|t| t.contains("at the start of the turn): aim, jab")));
    }

    /// The round in which a unit that walks 3 hexes per round straight from (0, 0) in direction
    /// `d` first has a living enemy within `SENSE_RANGE` (terrain and fog ignored). `None` when it
    /// reaches the map edge first.
    fn rounds_to_first_sign(g: &Game, d: Hex) -> Option<u32> {
        let enemies: Vec<Hex> =
            g.units.iter().filter(|e| g.unit(**e).faction == Faction::Enemy).map(|e| g.pos(*e)).collect();
        (1..).map(|k: i32| (k, Hex::new(3 * k * d.q, 3 * k * d.r))).take_while(|(_, at)| g.map.get(*at).is_some()).find_map(
            |(k, at)| enemies.iter().any(|e| e.distance(at) <= SENSE_RANGE).then_some(k as u32),
        )
    }

    /// Slice 3 numbers for seeds 1-20 (run with `--nocapture` to see them).
    #[test]
    fn slice3_measurements() {
        let mut with_sign = Vec::new();
        let mut first_sign: Vec<u32> = Vec::new();
        let mut best_per_seed: Vec<(u64, Option<u32>)> = Vec::new();
        let mut woke = Vec::new();
        for seed in 1..=20 {
            let g = Game::new(seed);
            assert_eq!(g.round(), 1);
            if !g.signs().is_empty() {
                with_sign.push(seed);
            } else {
                let rounds: Vec<Option<u32>> = crate::hex::DIRECTIONS.iter().map(|d| rounds_to_first_sign(&g, *d)).collect();
                first_sign.extend(rounds.iter().flatten());
                best_per_seed.push((seed, rounds.iter().flatten().min().copied()));
            }
            woke.push((seed, sign_walk(seed, 6).0));
        }
        first_sign.sort_unstable();
        let woken = woke.iter().filter(|(_, r)| r.is_some()).count();
        println!("sign at round 1 from the landing zone in {} of 20 seeds: {with_sign:?}", with_sign.len());
        if !first_sign.is_empty() {
            println!(
                "rounds to the first sign, walking 3 hexes per round in each of 6 directions: min {}, median {}, max {} \
                 ({} seed-direction pairs with a sign before the map edge)",
                first_sign[0],
                first_sign[first_sign.len() / 2],
                first_sign[first_sign.len() - 1],
                first_sign.len()
            );
        }
        println!("best direction per seed: {best_per_seed:?}");
        println!("sign_policy woke the first enemy within 6 rounds in {woken} of 20 seeds: {woke:?}");
        println!("blight at round 8: {}; first round at the limit: {:?}", blight_for_round(8), (1..).find(|r| blight_for_round(*r) == MUTATION_LIMIT));
        assert!(with_sign.len() < 20, "{with_sign:?}");
        assert_eq!(blight_for_round(8), 3);
        assert_eq!((1..).find(|r| blight_for_round(*r) == MUTATION_LIMIT), Some(17));
    }

    // ----- Expedition slice 4: dormant enemies keep hands, closer spawns, wake marks, compact text -----

    #[test]
    fn dormant_enemy_in_sight_keeps_the_hand() {
        use Card::{Aim, Brace, Jab};
        // Blightling f dormant 5 hexes west of Ada, in sight; no awake enemy.
        let mut g = Game::new(1);
        dormant_enemy_in_sight_far(&mut g);
        g.test_make_active(1);
        assert!(!g.awake_enemy_at_turn_start);
        g.test_set_piles(1, &[Jab, Brace], &[Aim, Jab], &[]);
        // No HAND NOTE and no 1-AP NOTE with only a dormant enemy in sight.
        assert!(g.action_notes().is_empty());
        g.test_set_ap(1, 1);
        assert!(g.action_notes().is_empty());
        let first = g.events().len();
        g.test_act("end_turn");
        let texts = &g.test_event_texts()[first..];
        assert_eq!(
            texts[..2],
            [
                "Ada ends the turn (1 AP unused, lost).",
                "Ada keeps the unplayed hand (no awake enemy in sight within 6 hexes): aim, jab."
            ]
        );
        assert!(!texts.iter().any(|t| t.contains("discards")), "{texts:?}");
        assert!(g.is_dormant(g.test_entity(9)));
        // Next turn: the hand is full and never above HAND_SIZE.
        while active_name(&g) != "Ada" {
            g.test_act("end_turn");
        }
        let d = g.test_deck(1);
        assert_eq!(d.hand, [Aim, Jab]);
        assert!(d.hand.len() <= HAND_SIZE);
        assert_eq!(pile_sizes(&g, 1), (HAND_SIZE, 2, 0));
    }

    #[test]
    fn awake_enemy_in_sight_at_turn_start_still_discards() {
        use Card::{Aim, Brace, Jab};
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        g.test_make_active(1);
        assert!(g.awake_enemy_at_turn_start);
        g.test_set_piles(1, &[Jab, Brace], &[Aim, Jab], &[]);
        g.test_act("end_turn");
        assert!(ada_discards(&g, "Blightling f [9]", "aim, jab"), "{:?}", g.test_event_texts());
        assert!(!g.test_event_texts().iter().any(|t| t.starts_with("Ada keeps")));
    }

    #[test]
    fn attack_wakes_a_dormant_enemy_and_the_hand_is_kept() {
        use Card::{Aim, Brace, Jab};
        // Blightling f dormant 2 hexes west of Ada (set dormant by the test), in sight.
        let mut g = Game::new(1);
        g.test_clear_map();
        g.test_place(9, Hex::new(-2, 0));
        g.test_set_dormant(9);
        g.test_make_active(1);
        assert!(!g.awake_enemy_at_turn_start && !g.awake_enemy_in_sight());
        g.test_set_piles(1, &[Jab, Brace], &[Aim, Brace], &[]);
        g.test_force_rolls(&[0]);
        g.test_act("attack 9");
        // It woke; Ada has 1 AP left.
        assert!(!g.is_dormant(g.test_entity(9)));
        assert_eq!((active_name(&g), g.vitals(g.test_entity(1)).ap), ("Ada", 1));
        let notes = g.action_notes();
        assert_eq!(notes.len(), 1, "{notes:?}");
        let why = "no awake enemy in sight was within 6 hexes at the start of the turn";
        assert!(notes[0].ends_with(&format!("Ending the turn now keeps the hand ({why}).")), "{notes:?}");
        let first = g.events().len();
        g.test_act("end_turn");
        let texts = &g.test_event_texts()[first..];
        assert_eq!(texts[1], format!("Ada keeps the unplayed hand ({why}): aim, brace."));
        // Ada's next turn: an awake enemy is in sight at its start, the hand is not above HAND_SIZE.
        while g.outcome().is_none() && active_name(&g) != "Ada" {
            g.test_act("end_turn");
        }
        assert!(g.test_deck(1).hand.len() <= HAND_SIZE);
        assert_eq!(g.test_deck(1).hand, [Aim, Brace]);
        assert!(g.awake_enemy_at_turn_start);
    }

    #[test]
    fn replay_gives_the_same_hands() {
        for seed in [1, 3, 7] {
            let (_, script) = sign_walk(seed, 10);
            let run = || {
                let mut g = Game::new(seed);
                for action in &script {
                    g.act(action).unwrap();
                }
                g
            };
            let (a, b) = (run(), run());
            for id in (1..=3).filter(|id| a.entity_by_id(*id).is_some()) {
                let (da, db) = (a.test_deck(id), b.test_deck(id));
                assert_eq!((&da.hand, &da.draw, &da.discard), (&db.hand, &db.draw, &db.discard), "seed {seed}");
            }
            assert_eq!(a.events(), b.events());
            assert_eq!(a.awake_enemy_at_turn_start, b.awake_enemy_at_turn_start);
            assert_eq!(a.rng.clone().next_u64(), b.rng.clone().next_u64());
        }
    }

    #[test]
    fn enemies_spawn_8_to_10_hexes_out_on_the_same_map() {
        for seed in 1..=50 {
            let g = Game::new(seed);
            let map = Game::generate_map(Planet::Rustmoor, &mut Rng::new(seed));
            assert_eq!(g.map.iter().collect::<Vec<_>>(), map.iter().collect::<Vec<_>>(), "seed {seed}");
            let reachable = map.bfs(ORIGIN, |h| map.is_passable(h));
            let spots: Vec<Hex> = (4..=9).map(|id| g.pos(g.test_entity(id))).collect();
            for (i, h) in spots.iter().enumerate() {
                assert!((8..=10).contains(&h.distance(ORIGIN)), "seed {seed}: {h}");
                assert!(reachable.contains_key(h) && map.is_passable(*h), "seed {seed}: {h}");
                assert!(spots[..i].iter().all(|o| o.distance(*h) >= 3), "seed {seed}: {h}");
            }
            assert_eq!(g.test_dormant_ids(), [4, 5, 6, 7, 8, 9, 11, 12], "seed {seed}");
        }
    }

    #[test]
    fn moves_into_the_alert_range_of_a_dormant_enemy_carry_a_wake_mark() {
        // Blightling a dormant at (-5, 0): in sight of Ada, 5 hexes away.
        let mut g = open_game();
        g.test_place(4, Hex::new(-5, 0));
        assert!(g.in_sight(g.test_entity(4)) && g.is_dormant(g.test_entity(4)));
        let wake = info_for(&g, "move -1 0").description;
        assert!(wake.ends_with(" [wakes Blightling a]"), "{wake}");
        let calm = info_for(&g, "move 0 -1").description;
        assert!(!calm.contains("[wakes"), "{calm}");
        // An awake enemy gets no mark.
        g.test_wake(4);
        assert!(!info_for(&g, "move -1 0").description.contains("[wakes"));

        // A climb onto a ridge in the range carries it too: Blightling c at (-3, -2), 5 hexes from
        // Ada, 4 from the ridge at (0, -1).
        let mut g = open_game();
        g.test_place(6, Hex::new(-3, -2));
        g.test_set_terrain(Hex::new(0, -1), Terrain::Ridge);
        assert!(g.in_sight(g.test_entity(6)) && g.is_dormant(g.test_entity(6)));
        let climb = info_for(&g, "climb 0 -1").description;
        assert!(climb.ends_with(" [wakes Blightling c]"), "{climb}");

        // A dormant enemy out of sight (behind a rock) is never named, even in its range.
        let mut g = open_game();
        g.test_place(5, Hex::new(0, -5));
        g.test_set_terrain(Hex::new(0, -3), Terrain::Rock);
        assert!(!g.in_sight(g.test_entity(5)) && g.is_dormant(g.test_entity(5)));
        assert_eq!(Hex::new(0, -1).distance(Hex::new(0, -5)), Game::ALERT_RANGE);
        for a in g.legal_actions() {
            assert!(!a.description.contains("[wakes") && !a.description.contains("Blightling"), "{}", a.description);
        }
    }

    #[test]
    fn compact_text_has_the_state_without_the_rules() {
        let mut g = open_game();
        g.test_place(4, Hex::new(-7, 0));
        g.test_act("go -1 0");
        let (full, compact) = (g.render_text(), g.render_text_compact());
        assert!(compact.contains("\nSIGNS: "), "{compact}");
        let rules = [
            "RULES:",
            "HIT CHANCE:",
            "CARDS:",
            "VISION:",
            "DORMANT:",
            "SENSING:",
            "APEX:",
            "WRECK SALVAGE:",
            "SUPPLY CACHES:",
            "STEAM TRAP:",
            "BLIGHT PODS:",
            "BLIGHT:",
            "TURNING:",
            "MUTATION:",
            "MATERIALS:",
            "Goal:",
        ];
        for prefix in rules {
            assert!(full.lines().any(|l| l.starts_with(prefix)), "{prefix} in full");
            assert!(!compact.lines().any(|l| l.starts_with(prefix)), "{prefix} in compact");
        }
        assert!(compact.starts_with("ROUND 1 | active unit: "), "{compact}");
        for part in ["\nENEMIES: ", "\nUNITS", "\nTHREATS (", "\nWRECKS: ", "\nMAP (", "\n  r=  0 | ", "\nTurn order "] {
            assert!(compact.contains(part) && full.contains(part), "{part}");
        }
        assert!(compact.ends_with("\nRules: call observe.\n"), "{compact}");
    }

    /// The lines that the brief state words in another way: the first line, the turn order, the headers of UNITS,
    /// SQUAD MATERIALS, THREATS and the map, the legend with the fog line, and map rows with nothing seen.
    fn is_fixed_text(line: &str) -> bool {
        let starts =
            ["ROUND ", "Turn order ", "UNITS", "SQUAD MATERIALS: ", "THREATS (", "MAP (", "Legend: ", "Fog: ", "Rules: "];
        starts.iter().any(|s| line.starts_with(s)) || line.ends_with("(nothing seen)")
    }

    #[test]
    fn the_brief_state_shortens_only_fixed_texts() {
        // An item, an offer, damage, a warning, a sign, and one enemy in sight.
        let mut busy = open_game();
        busy.test_place(4, Hex::new(-7, 0));
        busy.test_place(5, Hex::new(3, 0));
        busy.test_wake(5);
        busy.test_set_hp(1, 4);
        busy.test_set_items(1, &[Card::Surge]);
        busy.round = MUTATION_PER_ROUND_AFTER + 14;
        busy.test_set_blight(14);
        for id in [1, 2, 3] {
            busy.update_mutation_level(busy.test_entity(id));
        }
        busy.test_make_active(1);
        assert!(!lines_with(&busy, "BLIGHT WARNING").is_empty() && !busy.offer(busy.test_entity(1)).is_empty());
        for g in [Game::new(1), Game::new(2), open_game(), busy] {
            let (state, brief) = (g.head_text(false) + &g.play_text(false), g.render_text_compact());
            let kept = |text: &str| -> Vec<String> {
                let clock = [", counting only the blight: each kill or pod makes it shorter", " at the latest"];
                let same_clock = |l: &str| clock.iter().fold(l.to_string(), |l, c| l.replace(c, ""));
                text.lines().filter(|l| !is_fixed_text(l)).map(same_clock).collect()
            };
            assert_eq!(kept(&brief), kept(&state));
            // The first line has the same values, and SQUAD MATERIALS too.
            let start = |text: &str| text.split_once(" | BLIGHT ").unwrap().0.to_string();
            assert_eq!(start(&brief), start(&state));
            assert!(brief.contains(&format!("\nSQUAD MATERIALS: {}\n", g.materials)), "{brief}");
            for text in ["\nUNITS\n", "\nTHREATS (next enemy attacks if no unit moves first):\n", "\nNeighbors of (q, r): "] {
                assert!(brief.contains(text), "{text}: {brief}");
            }
            assert!(brief.contains("\nMAP (axial q, r; 2 characters per hex)\nLegend: "), "{brief}");
            for text in ["still to act", "it acts at this place", "(nothing seen)", "mutation of a squad unit", "counting only"] {
                assert!(!brief.contains(text), "{text}: {brief}");
            }
        }
        // A new expedition: much shorter.
        let g = Game::new(1);
        let (state, brief) = (g.head_text(false) + &g.play_text(false), g.render_text_compact());
        let saved = state.chars().count() - brief.chars().count();
        assert!(saved >= 1500, "{saved}");
    }

    #[test]
    fn the_brief_blight_and_mutation_clock() {
        let mut g = open_game();
        let first = |g: &Game| g.render_text_compact().lines().next().unwrap().to_string();
        let unit = |g: &Game| g.render_text_compact().lines().find(|l| l.starts_with("  [1] ")).unwrap().to_string();
        assert!(first(&g).ends_with(" | BLIGHT 0/15 (rises from round 6)"), "{}", first(&g));
        assert!(unit(&g).contains("  mutation 0/15, turns in 19 rounds at the latest (level 0, next at 3)"), "{}", unit(&g));
        g.round = MUTATION_PER_ROUND_AFTER + 14;
        g.test_set_blight(14);
        assert!(first(&g).ends_with(" | BLIGHT 14/15"), "{}", first(&g));
        assert!(unit(&g).contains("  mutation 14, turns in 1 round at the latest (unstable, turns at 15, "), "{}", unit(&g));
        // The warning at the limit stays, and there is no estimate then.
        g.test_set_blight(TURN_LIMIT);
        assert!(first(&g).contains(" | BLIGHT 15/15 (limit reached: each squad unit turns "), "{}", first(&g));
        assert!(!unit(&g).contains("at the latest"), "{}", unit(&g));
    }

    #[test]
    fn the_brief_legend_names_each_glyph() {
        for planet in Planet::ALL {
            let mut g = Game::new(1);
            g.planet = planet;
            let legend = g.render_text_compact().lines().find(|l| l.starts_with("Legend: ")).unwrap().to_string();
            for t in [Terrain::Plain, Terrain::Scrub, Terrain::Ridge, Terrain::Rock] {
                let name = t.name();
                let (seen, before) = legend.split_once("seen before: ").unwrap();
                assert!(seen.contains(&format!(" {} {name}", t.glyph())), "{legend}");
                assert!(format!(" {before}").contains(&format!(" {} {name}", t.remembered_glyph())), "{legend}");
            }
            let apex = format!("{APEX_GLYPH} {}", planet.apex().name);
            let sites = [(WRECK_GLYPH, "wreck"), (CACHE_GLYPH, "supply cache"), (POD_GLYPH, "blight pod")];
            let marks = [(TRAP_GLYPH, "steam trap"), (TRACK_GLYPH, "apex track"), ('L', "landing zone")];
            for part in sites.iter().chain(&marks).map(|(glyph, name)| format!(" {glyph} {name}")) {
                assert!(legend.contains(&part), "{part}: {legend}");
            }
            for part in [apex.as_str(), "1-3 squad units", "a-f Blightlings", "s t Spitters", "X Y Z turned pilots"] {
                assert!(legend.contains(part), "{part}: {legend}");
            }
        }
    }

    #[test]
    fn units_header_and_rules_explain_speed_and_sectors() {
        let text = Game::new(1).render_text();
        assert!(text.contains(&format!("\nUNITS ({SPEED_RULE})\n")), "{text}");
        let sensing = text.lines().find(|l| l.starts_with("SENSING: ")).unwrap();
        assert!(sensing.contains("one of 6 sectors of 60 degrees around the squad unit"), "{sensing}");
        assert!(sensing.contains("E (q+1, r), NE (q+1, r-1), NW (q, r-1), W (q-1, r), SW (q-1, r+1), SE (q, r+1)"));
        // The sector rule is the one of `vision::direction`: centred on the neighbour directions,
        // a border hex counts for the next sector counter-clockwise.
        for (d, name) in crate::hex::DIRECTIONS.iter().zip(vision::DIRECTION_NAMES) {
            assert_eq!(vision::direction(ORIGIN, *d), Some(name));
        }
        assert_eq!(vision::direction(ORIGIN, Hex::new(2, -1)), Some("NE"));
        assert_eq!(vision::direction(ORIGIN, Hex::new(1, 1)), Some("E"));
        // No fixed text names a single Blightling ("Blightling a" and so on).
        for l in text.lines().filter(|l| l.starts_with("SENSING") || l.starts_with("UNITS") || l.starts_with("RULES")) {
            for c in 'a'..='f' {
                assert!(!l.contains(&format!("Blightling {c}")), "{l}");
            }
        }
    }

    /// Plays `sign_policy` in calls of up to 3 actions, the way a player batches one `go` per
    /// unit: a call stops early when `batch_stop_reason` says so. Returns the call of the first
    /// wake (any enemy) and of the first kill, within `max_calls`.
    fn batched_sign_walk(seed: u64, max_calls: u32) -> (Option<u32>, Option<u32>) {
        let mut g = Game::new(seed);
        let (mut wake, mut kill) = (None, None);
        for call in 1..=max_calls {
            for _ in 0..3 {
                if g.outcome().is_some() {
                    break;
                }
                let watch = g.batch_watch();
                let action = sign_policy(&g);
                g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: {action}: {e}"));
                if wake.is_none() && g.test_dormant_ids().len() < Game::ENEMIES.len() {
                    wake = Some(call);
                }
                if kill.is_none() && g.kills() > 0 {
                    kill = Some(call);
                }
                if g.batch_stop_reason(&watch).is_some() {
                    break;
                }
            }
            if kill.is_some() || g.outcome().is_some() {
                break;
            }
        }
        (wake, kill)
    }

    /// `(min, median, max)` of a list (the upper median for an even length).
    fn spread(mut v: Vec<i32>) -> (i32, i32, i32) {
        v.sort_unstable();
        (v[0], v[v.len() / 2], v[v.len() - 1])
    }

    /// Slice 4 numbers for seeds 1-20 (run with `--nocapture` to see them).
    #[test]
    fn slice4_measurements() {
        // 1. Spawn distances before (8 to the map edge) and after (8-10).
        for (label, max) in [("before (8..12)", Game::MAP_RADIUS), ("after (8..10)", Game::ENEMY_MAX_DISTANCE)] {
            let (mut nearest, mut all, mut medians) = (Vec::new(), Vec::new(), Vec::new());
            for seed in 1..=20 {
                let mut rng = Rng::new(seed);
                let map = Game::generate_map(Planet::Rustmoor, &mut rng);
                let spots = pick_enemy_hexes_within(&map, &Game::SQUAD_START, 6, max, &mut rng);
                let d: Vec<i32> = spots.iter().map(|h| h.distance(ORIGIN)).collect();
                nearest.push(*d.iter().min().unwrap());
                medians.push(spread(d.clone()).1);
                all.extend(d);
            }
            println!(
                "{label}: nearest enemy {:?}, all 6 enemies {:?}, per-seed median {:?} (min, median, max)",
                spread(nearest),
                spread(all),
                spread(medians)
            );
        }

        // 2. Three walkers from (0, 0), 3 hexes per round straight out in 3 directions 120 degrees
        //    apart (terrain and fog ignored): the round in which one of them is first within
        //    SENSE_RANGE of an enemy (a sign, or the enemy in sight).
        for (label, dirs) in [("E, NW, SW", [0, 2, 4]), ("NE, W, SE", [1, 3, 5])] {
            let mut within3 = 0;
            let mut rounds = Vec::new();
            for seed in 1..=20 {
                let g = Game::new(seed);
                let first = dirs.iter().filter_map(|i| rounds_to_first_sign(&g, crate::hex::DIRECTIONS[*i])).min();
                if first.is_some_and(|r| r <= 3) {
                    within3 += 1;
                }
                rounds.push(first);
            }
            println!("walkers {label}: a sign within 3 rounds in {within3} of 20 seeds; first round per seed {rounds:?}");
        }

        // 3. sign_policy in batched calls (up to 3 actions per call).
        let (mut wakes, mut kills, mut within50) = (Vec::new(), Vec::new(), 0);
        let mut per_seed = Vec::new();
        for seed in 1..=20 {
            let (wake, kill) = batched_sign_walk(seed, 200);
            wakes.extend(wake.map(|c| c as i32));
            kills.extend(kill.map(|c| c as i32));
            within50 += usize::from(kill.is_some_and(|c| c <= 50));
            per_seed.push((seed, wake, kill));
        }
        println!(
            "batched sign_policy: calls to the first wake {:?} in {} seeds, to the first kill {:?} in {} seeds; \
             first kill within 50 calls in {within50} of 20 seeds; per seed {per_seed:?}",
            (!wakes.is_empty()).then(|| spread(wakes.clone())),
            wakes.len(),
            (!kills.is_empty()).then(|| spread(kills.clone())),
            kills.len()
        );
        assert!(wakes.len() >= 15, "{per_seed:?}");
    }

    // ----- Slice 5: wake tag check, aim warning, go reasons, SIGNS, ENEMIES, turn order, RETURN -----

    /// The enemy names in the ` [wakes ...]` tag of an action description (empty without a tag).
    fn wake_tag_names(description: &str) -> BTreeSet<String> {
        description
            .split_once("[wakes ")
            .map(|(_, rest)| rest.split(']').next().unwrap().split(", ").map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// Wake-tag check for one state: for every legal move, climb and flank of the active unit,
    /// a copy of the game does the step. Returns `(checked, mismatches)`: a mismatch is a step
    /// where the dormant enemies in sight that woke differ from the tag, or where an enemy of the
    /// tag woke without a `notices the squad` event.
    fn wake_tag_mismatches(g: &Game) -> (usize, Vec<String>) {
        let (mut checked, mut bad) = (0, Vec::new());
        for info in g.legal_actions() {
            let action = Action::parse(&info.action).unwrap();
            if !matches!(action, Action::Move { .. } | Action::Climb { .. } | Action::Flank { .. }) {
                continue;
            }
            checked += 1;
            let tag = wake_tag_names(&info.description);
            // Dormant Blightlings and the roaming apex.
            let dormant_in_sight: Vec<Entity> = g.enemies_in_sight().into_iter().filter(|e| g.is_unaware(*e)).collect();
            let mut copy = g.test_clone();
            let first = copy.events().len();
            copy.apply(&action);
            let woke: BTreeSet<String> = dormant_in_sight
                .iter()
                .filter_map(|e| copy.units.iter().copied().find(|x| copy.unit(*x).id == g.unit(*e).id))
                .filter(|x| !copy.is_unaware(*x))
                .map(|x| copy.unit(x).name.clone())
                .collect();
            let events: Vec<&str> = copy.test_event_texts()[first..].to_vec();
            let silent: Vec<&String> =
                woke.iter().filter(|n| !events.iter().any(|t| t.starts_with(n.as_str()) && t.contains(" notices the squad"))).collect();
            if woke != tag || !silent.is_empty() {
                bad.push(format!("round {}: '{}': tag {tag:?}, woke {woke:?}, no event for {silent:?}", g.round(), info.action));
            }
        }
        (checked, bad)
    }

    /// Task 2: the `[wakes ...]` tag names exactly the dormant enemies in sight that the step
    /// wakes, each with a wake event; a step without a tag wakes no enemy in sight.
    ///
    /// Before the fix, `wake` logged the event only when the enemy was in sight after the step.
    /// A step can take the enemy out of sight: the new hex sees less (rock or a ridge blocks the
    /// line of sight from there), and the hex the unit left saw it. Then the enemy woke (the tag
    /// was right, it hunted from the next round) but no `notices the squad` event was logged, and
    /// the batch did not stop: this is p4's move to 4 hexes from the enemy in cycle 20.
    #[test]
    fn wake_tag_matches_the_wake_for_seeds_1_to_20() {
        let (mut checked, mut bad_seeds, mut all_bad) = (0, 0, Vec::new());
        for seed in 1..=20u64 {
            let mut g = Game::new(seed);
            let mut bad = Vec::new();
            for _ in 0..300 {
                if g.outcome().is_some() || g.round() > 15 {
                    break;
                }
                let (n, b) = wake_tag_mismatches(&g);
                checked += n;
                bad.extend(b);
                let action = sign_policy(&g);
                g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: {action}: {e}"));
            }
            if !bad.is_empty() {
                bad_seeds += 1;
                all_bad.extend(bad.into_iter().map(|b| format!("seed {seed}: {b}")));
            }
        }
        println!("wake tag check: {checked} steps checked, mismatches in {bad_seeds} of 20 seeds");
        assert!(checked > 1000, "{checked}");
        assert!(all_bad.is_empty(), "{all_bad:#?}");
    }

    #[test]
    fn a_wake_out_of_sight_after_the_step_is_logged_and_stops_a_batch() {
        // Seed 13, round 1: sign_policy until 'move -2 4' carries '[wakes Blightling d]'. The
        // step takes Blightling d out of sight (before the fix: no event, no batch stop).
        let mut g = Game::test_without_spitters(13);
        let tagged = |g: &Game| {
            g.legal_actions().into_iter().find(|i| i.action == "move -2 4" && i.description.ends_with(" [wakes Blightling d]"))
        };
        for _ in 0..30 {
            if tagged(&g).is_some() {
                break;
            }
            let action = sign_policy(&g);
            g.act(&action).unwrap();
        }
        assert!(tagged(&g).is_some(), "seed 13: no tagged 'move -2 4'");
        let d = g.test_entity(7);
        assert!(g.in_sight(d) && g.is_dormant(d));
        let watch = g.batch_watch();
        let first = g.events().len();
        g.test_act("move -2 4");
        assert!(!g.is_dormant(d));
        let wake = g.test_event_texts()[first..]
            .iter()
            .find(|t| t.starts_with("Blightling d [7] at ") && t.contains(" notices the squad and starts hunting"))
            .map(|t| t.to_string())
            .expect("a wake event");
        if !g.in_sight(d) {
            assert!(wake.ends_with(" and starts hunting; it is now out of sight."), "{wake}");
        }
        let why = g.batch_stop_reason(&watch).expect("the batch stops");
        assert!(why.contains("enemy woke: Blightling d [7]"), "{why}");
    }

    #[test]
    fn go_errors_give_the_real_reason() {
        let mut g = open_game();
        let reason = |g: &mut Game, action: &str| -> String {
            let err = g.test_rejection(action);
            let prefix = format!("'{action}' is not a legal action now: ");
            err.strip_prefix(&prefix).unwrap().strip_suffix(". Call the actions tool for the list.").unwrap().to_string()
        };
        // Rock on the target, a unit on the target: two different reasons.
        g.test_set_terrain(Hex::new(-2, 0), Terrain::Rock);
        let rock = reason(&mut g, "go -2 0");
        let unit = reason(&mut g, "go 1 0");
        assert_eq!(rock, "(-2, 0) is rock");
        assert_eq!(unit, "(1, 0) is occupied by Brask [2]");

        // A known hex walled in: the reason names what blocks it.
        let walled = Hex::new(-3, 0);
        let wall = |t: Terrain| {
            let mut g = open_game();
            for n in walled.neighbors() {
                g.test_set_terrain(n, t);
            }
            g
        };
        let rock_wall = reason(&mut wall(Terrain::Rock), "go -3 0");
        assert_eq!(rock_wall, "rock blocks every known route to (-3, 0); mine a rock or pick another hex");
        let ridge_wall = reason(&mut wall(Terrain::Ridge), "go -3 0");
        assert_eq!(ridge_wall, "ridges block every known route to (-3, 0); go does not climb");
        // Rock all around but one gap, and Brask stands in the gap.
        let mut g = wall(Terrain::Rock);
        g.test_place(2, Hex::new(-2, 0));
        assert_eq!(reason(&mut g, "go -3 0"), "units in sight block every known route to (-3, 0)");
        // Every reason is one short sentence.
        for r in [&rock, &unit, &rock_wall, &ridge_wall] {
            assert!(r.split_whitespace().count() <= 25, "{r}");
        }
        // Measured number 3: the length of the reason for the rock wall, before and after.
        let before = "no known free path to (-3, 0) (go walks only over seen hexes without rock or ridge, around units in sight)";
        println!("go error for the rock wall: {} characters before, {} after", before.len(), rock_wall.len());
        // Nothing is spent.
        assert_eq!((g.vitals(g.test_entity(1)).ap, g.pos(g.test_entity(1))), (3, ORIGIN));
    }

    #[test]
    fn signs_skip_enemies_in_sight() {
        let mut g = open_game();
        // Blightling a 5 hexes west: in sight (dormant). Blightling b 6 hexes north-west of Ada
        // (7 from Brask and Cog): hidden, sensed.
        g.test_place(4, Hex::new(-5, 0));
        g.test_place(5, Hex::new(0, -6));
        assert!(g.in_sight(g.test_entity(4)) && !g.in_sight(g.test_entity(5)));
        let signs = g.signs();
        assert_eq!(signs.len(), 1, "{signs:?}");
        assert_eq!(signs[0].direction, "NW");
        let line = g.render_text().lines().find(|l| l.starts_with("SIGNS: ")).unwrap().to_string();
        assert!(!line.contains(" to the W,"), "{line}");
        assert_eq!(line, "SIGNS: Ada [1] senses movement to the NW, 4-6 hexes away");
        // a alone (b gone): no SIGNS line at all.
        g.test_remove(5);
        assert!(g.signs().is_empty());
        assert!(!g.render_text().contains("\nSIGNS: "));
    }

    #[test]
    fn enemies_line_counts_in_sight_and_out_of_sight() {
        let mut g = open_game();
        let line = |g: &Game| g.render_text().lines().find(|l| l.starts_with("ENEMIES: ")).unwrap().to_string();
        // None in sight: the old text.
        assert_eq!(line(&g), "ENEMIES: 6 remain (goal: destroy the Brassback, then extract) | in sight: 0 | extracted: none");
        g.test_place(4, Hex::new(-5, 0));
        g.test_remove(5);
        assert_eq!(
            line(&g),
            "ENEMIES: 5 remain: 1 in sight, 4 out of sight (goal: destroy the Brassback, then extract) | in sight: 1 | \
             extracted: none"
        );
        // The UNITS list says the same number out of sight.
        assert!(g.render_text().contains("  ? 4 more enemies out of sight ("));
        // All in sight: the old text again.
        for id in [6, 7, 8, 9] {
            g.test_remove(id);
        }
        assert_eq!(line(&g), "ENEMIES: 1 remain (goal: destroy the Brassback, then extract) | in sight: 1 | extracted: none");
    }

    #[test]
    fn turn_order_lists_acted_and_still_to_act() {
        let mut g = Game::test_without_apex(1);
        // Blightling a acted before Ada; remove all enemies, so 3 squad units are left.
        for id in 4..=9 {
            g.test_remove(id);
        }
        let order = |g: &Game| turn_order_line(&g.render_text()).to_string();
        assert_eq!(order(&g), "Turn order (next to act first): * Ada [1] > Cog [3] > Brask [2] (still to act: Cog [3] > Brask [2])");
        g.test_act("end_turn");
        assert_eq!(
            order(&g),
            "Turn order (next to act first): * Cog [3] > Brask [2] (acted: Ada [1]; still to act: Brask [2])"
        );
        g.test_act("end_turn");
        assert_eq!(order(&g), "Turn order (next to act first): * Brask [2] (acted: Ada [1] > Cog [3])");
        // One unit alone: no parentheses.
        let mut g = Game::test_without_apex(1);
        for id in [2, 3, 4, 5, 6, 7, 8, 9] {
            g.test_remove(id);
        }
        assert_eq!(order(&g), "Turn order (next to act first): * Ada [1]");
    }

    #[test]
    fn return_hint_after_the_apex_kill() {
        let mut g = open_game();
        g.test_place(1, Hex::new(-5, 0));
        assert_eq!(g.return_hint(), None);
        three_kills(&mut g);
        assert_eq!(g.return_hint(), None, "Blightling kills do not send the squad home");
        kill_apex(&mut g);
        // Ada needs 4 steps to (-1, 0), more than her AP; Cog and Brask stand on the landing zone.
        let hint = g.return_hint().expect("a RETURN line after the apex kill");
        // The go ends her turn, and a batch stops before an extract of the next unit: the call ends here.
        assert_eq!(
            hint,
            "RETURN: nearest landing hex (-1, 0); send one call: go -1 0 (one go for each unit, in turn order: Ada)"
        );
        assert!(g.is_landing(Hex::new(-1, 0)));
        // 3 steps with 3 AP: she can extract with 0 AP, so extract follows the go.
        g.test_place(1, Hex::new(-4, 0));
        let hint = g.return_hint().unwrap();
        assert!(hint.starts_with("RETURN: nearest landing hex (-1, 0); send one call: go -1 0; extract; extract; extract ("), "{hint}");
        // Both lines work: one call, as a batch, one action at a time.
        let send = |g: &mut Game| {
            let hint = g.return_hint().unwrap();
            let call = hint.split("send one call: ").nth(1).unwrap().split(" (").next().unwrap().to_string();
            for part in call.split("; ") {
                g.test_act(part);
            }
        };
        let mut near = g.test_clone();
        send(&mut near);
        assert_eq!(near.outcome(), Some(Outcome::Victory));
        g.test_place(1, Hex::new(-5, 0));
        send(&mut g);
        // Ada's go ended her turn. The next hint is for Cog, Brask and then the last step of Ada.
        assert_eq!(active_name(&g), "Cog");
        let hint = g.return_hint().unwrap();
        assert_eq!(
            hint,
            "RETURN: nearest landing hex (0, 1); send one call: extract; extract; go -1 0; extract (one go for each unit, \
             in turn order: Cog, Brask, Ada)"
        );
        send(&mut g);
        assert_eq!(g.outcome(), Some(Outcome::Victory));
        assert_eq!(g.return_hint(), None);
    }

    /// Plays `sign_policy` in calls of up to 3 actions with the slice 5 batch rules: a call
    /// stops when `batch_stop_reason` says so, and before an `end_turn` or a `play` after a turn
    /// change. Returns the call of the first kill within `max_calls`.
    fn batched_sign_walk_slice5(seed: u64, max_calls: u32) -> Option<u32> {
        let mut g = Game::new(seed);
        for call in 1..=max_calls {
            let mut previous: Option<u32> = None;
            for _ in 0..3 {
                if g.outcome().is_some() {
                    break;
                }
                let action = sign_policy(&g);
                let actor = g.unit(g.active_unit()).id;
                if previous.is_some_and(|p| p != actor) && matches!(action, Action::EndTurn | Action::Play { .. }) {
                    break;
                }
                previous = Some(actor);
                let watch = g.batch_watch();
                g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: {action}: {e}"));
                if g.kills() > 0 {
                    return Some(call);
                }
                if g.batch_stop_reason(&watch).is_some() {
                    break;
                }
            }
            if g.outcome().is_some() {
                break;
            }
        }
        None
    }

    /// Slice 5 number 2: `act` calls until the first kill (run with `--nocapture`).
    #[test]
    fn slice5_measurements() {
        let mut per_seed = Vec::new();
        let kills: Vec<i32> = (1..=20)
            .filter_map(|seed| {
                let k = batched_sign_walk_slice5(seed, 200);
                per_seed.push((seed, k));
                k.map(|c| c as i32)
            })
            .collect();
        println!(
            "slice 5 batched sign_policy: calls to the first kill {:?} (min, median, max) in {} of 20 seeds; per seed {per_seed:?}",
            (!kills.is_empty()).then(|| spread(kills.clone())),
            kills.len()
        );
        assert!(!kills.is_empty(), "{per_seed:?}");
    }

    // ----- Slice 6: far sign, blight warning, landing hexes, aim and hand notes, minerals -----

    /// `open_game` after one kill (Blightling f): no enemy in sight, no normal sign.
    fn open_game_after_a_kill() -> Game {
        let mut g = open_game();
        g.test_damage(9, 99);
        assert_eq!(g.kills(), 1);
        assert!(g.signs().is_empty() && !g.enemy_in_sight());
        g
    }

    /// The lines of the text view that start with `prefix`.
    fn lines_with(g: &Game, prefix: &str) -> Vec<String> {
        g.render_text().lines().filter(|l| l.starts_with(prefix)).map(str::to_string).collect()
    }

    #[test]
    fn far_sign_needs_no_kill_and_no_normal_sign() {
        // 0 kills and no normal sign: the far sign shows.
        let mut g = open_game();
        g.test_place(5, Hex::new(-8, 0));
        assert_eq!(g.kills(), 0);
        assert_eq!(g.far_sign(), Some(FarSign { unit: 1, direction: "W", band: "7-9" }));
        let line = "FAR SIGN: Ada [1] senses a trace to the W, 7-9 hexes away (not the Brassback)";
        assert_eq!(lines_with(&g, "FAR SIGN"), [line]);

        // One kill: the nearest hidden enemy. Blightling b is 8 hexes west of Ada (9 from Cog).
        let mut g = open_game_after_a_kill();
        g.test_place(5, Hex::new(-8, 0));
        assert_eq!(g.far_sign(), Some(FarSign { unit: 1, direction: "W", band: "7-9" }));
        assert_eq!(lines_with(&g, "FAR SIGN"), [line]);
        assert_eq!(g.snapshot()["far_sign"], serde_json::json!({ "unit": 1, "direction": "W", "band": "7-9" }));
        assert_eq!(g.snapshot()["signs"], serde_json::json!([]));
        // Cog is nearest to another enemy, 10 hexes to the SW.
        g.test_remove(5);
        g.test_place(3, Hex::new(-2, 2));
        g.test_place(6, Hex::new(-12, 12));
        let line = "FAR SIGN: Cog [3] senses a trace to the SW, 10-12 hexes away (not the Brassback)";
        assert_eq!(lines_with(&g, "FAR SIGN"), [line]);

        // A normal sign for any unit: no far sign.
        g.test_place(7, Hex::new(6, -6));
        assert!(!g.signs().is_empty());
        assert_eq!(g.far_sign(), None);
        assert!(lines_with(&g, "FAR SIGN").is_empty() && g.snapshot()["far_sign"].is_null());

        // No hidden enemy is left: no far sign.
        let mut g = open_game_after_a_kill();
        for id in 4..=8 {
            g.test_remove(id);
        }
        assert_eq!(g.far_sign(), None);
    }

    #[test]
    fn far_sign_ties_go_to_the_lowest_ids() {
        // One enemy is 8 hexes west of Ada at (0, 0), one 8 hexes east of Brask at (1, 0). The
        // lowest unit id wins, whatever the enemy id.
        for (west, east) in [(5, 6), (6, 5)] {
            let mut g = open_game_after_a_kill();
            g.test_place(west, Hex::new(-8, 0));
            g.test_place(east, Hex::new(9, 0));
            assert_eq!(g.far_sign(), Some(FarSign { unit: 1, direction: "W", band: "7-9" }));
        }
        // The same unit and distance: the lowest enemy id.
        for (west, north_west, direction) in [(5, 6, "W"), (6, 5, "NW")] {
            let mut g = open_game_after_a_kill();
            g.test_place(west, Hex::new(-8, 0));
            g.test_place(north_west, Hex::new(0, -8));
            assert_eq!(g.far_sign(), Some(FarSign { unit: 1, direction, band: "7-9" }));
        }
    }

    #[test]
    fn far_sign_does_not_leak() {
        let mut g = open_game_after_a_kill();
        g.test_place(5, Hex::new(-8, 0));
        let line = lines_with(&g, "FAR SIGN").remove(0);
        let line = line.strip_suffix(" (not the Brassback)").expect("the apex lives");
        let json = g.snapshot()["far_sign"].to_string();
        for leak in ["(", "-8", "Blightling", "[5]", "dormant", "pos", "\"q\""] {
            assert!(!line.contains(leak) && !json.contains(leak), "{leak}: {line} {json}");
        }
        // The rule is in the text.
        let rule = "If no sign shows, a far sign shows the nearest hidden enemy.";
        let sensing = lines_with(&g, "SENSING: ").remove(0);
        assert!(sensing.contains(rule) && !sensing.contains("first kill"), "{sensing}");
    }

    /// `open_game` in round 18 with the normal blight (13): Ada is active, Cog and Brask are still to
    /// act. With no kills each unit turns in round 20.
    fn blight_game() -> Game {
        let mut g = open_game();
        g.round = 18;
        g.test_set_blight(blight_for_round(18));
        g
    }

    #[test]
    fn blight_warning_names_the_turn_round() {
        // On the landing zone, two rounds before the turn: no warning.
        let mut g = blight_game();
        assert_eq!(g.blight(), (13, 15));
        assert!(g.blight_warnings().is_empty());
        assert_eq!(g.snapshot()["blight_warnings"], serde_json::json!([]));
        assert!(lines_with(&g, "BLIGHT WARNING").is_empty());

        // Cog (still to act) has 1 kill (mutation 15) and is 7 steps from (-1, 1): it turns this round.
        g.test_place(3, Hex::new(-8, 1));
        g.test_set_kills(3, 1);
        assert_eq!(
            lines_with(&g, "BLIGHT WARNING"),
            [
                "BLIGHT WARNING: Cog [3] (mutation 15) turns into an enemy in round 18, at the start of its turn, before \
                 it can act; needs 3 turns to reach the landing zone (round 20)"
            ]
        );
        // Ada (active, its turn has started) with the same mutation turns one round later.
        g.test_place(1, Hex::new(-8, 0));
        g.test_set_kills(1, 1);
        g.test_set_ap(1, 1);
        assert_eq!(
            lines_with(&g, "BLIGHT WARNING"),
            [
                "BLIGHT WARNING: Ada [1] (mutation 15) turns into an enemy in round 19, at the start of its turn, before \
                 it can act; needs 3 turns to reach the landing zone (round 20)",
                "BLIGHT WARNING: Cog [3] (mutation 15) turns into an enemy in round 18, at the start of its turn, before \
                 it can act; needs 3 turns to reach the landing zone (round 20)"
            ]
        );
        // The JSON list matches the lines.
        assert_eq!(
            g.snapshot()["blight_warnings"],
            serde_json::json!([
                { "unit": 1, "mutation": 15, "turn_round": 19, "arrival_round": 20 },
                { "unit": 3, "mutation": 15, "turn_round": 18, "arrival_round": 20 }
            ])
        );
        // The real game agrees: Cog turns in round 18, Ada in round 19.
        g.test_act("end_turn");
        assert!(g.is_turned(g.test_entity(3)) && !g.is_turned(g.test_entity(1)));
        assert_eq!((active_name(&g), g.round()), ("Brask", 18));
        g.test_act("end_turn");
        assert!(g.is_turned(g.test_entity(1)));
        assert_eq!(g.round(), 19);
    }

    #[test]
    fn blight_warning_only_when_the_unit_is_late_or_turns_soon() {
        // 2 turns from the landing zone, it turns in round 20: no warning, whatever the HP.
        let mut g = blight_game();
        g.test_place(1, Hex::new(-6, 0));
        g.test_set_hp(1, 1);
        assert_eq!(g.landing_walk(g.test_entity(1), true), Some((2, 19)));
        assert!(g.blight_warnings().is_empty());
        // It arrives in time, but it turns next round: a warning.
        g.test_place(1, Hex::new(-3, 0));
        g.test_set_kills(1, 1);
        assert_eq!(
            lines_with(&g, "BLIGHT WARNING"),
            [
                "BLIGHT WARNING: Ada [1] (mutation 15) turns into an enemy in round 19, at the start of its turn, before \
                 it can act; needs 1 turn to reach the landing zone (round 18)"
            ]
        );
        g.test_place(1, ORIGIN);
        assert_eq!(
            lines_with(&g, "BLIGHT WARNING"),
            [
                "BLIGHT WARNING: Ada [1] (mutation 15) turns into an enemy in round 19, at the start of its turn, before \
                 it can act; stands on the landing zone"
            ]
        );

        // Blight 11: no warning for a unit far away that arrives one round before it turns (it walked
        // there, so the way is known).
        let mut g = open_game();
        g.round = 16;
        g.test_set_blight(11);
        g.test_place(1, Hex::new(-6, 0));
        g.test_place(1, Hex::new(-12, 0));
        assert_eq!(g.landing_walk(g.test_entity(1), true), Some((4, 19)));
        assert!(g.blight_warnings().is_empty());
        // One round later it is too late.
        g.round = 17;
        g.test_set_blight(12);
        let w = g.blight_warnings();
        assert_eq!(w.len(), 1);
        assert_eq!((w[0].turn_round, w[0].arrival_round), (20, Some(20)));

        // No known go route (ridges around the unit): the warning says so, and the JSON has null.
        let mut g = blight_game();
        let here = Hex::new(-6, 0);
        g.test_place(1, here);
        for n in here.neighbors() {
            g.test_set_terrain(n, Terrain::Ridge);
        }
        assert_eq!(
            lines_with(&g, "BLIGHT WARNING"),
            [
                "BLIGHT WARNING: Ada [1] (mutation 13) turns into an enemy in round 20, at the start of its turn, before \
                 it can act; no known go route to the landing zone"
            ]
        );
        assert!(g.snapshot()["blight_warnings"][0]["arrival_round"].is_null());
        // The normal clock: every round before the limit gives the same limit round.
        for round in 1..=TURN_LIMIT + MUTATION_PER_ROUND_AFTER {
            g.round = round;
            g.test_set_blight(blight_for_round(round));
            assert_eq!(round + g.blight_rounds_left(), TURN_LIMIT + MUTATION_PER_ROUND_AFTER);
        }
    }

    #[test]
    fn landing_zone_line_lists_the_hexes_and_the_units() {
        let mut g = open_game();
        let hexes: Vec<String> = Game::landing_zone().iter().map(Hex::to_string).collect();
        assert_eq!(hexes.len(), 12);
        let zone = format!("LANDING ZONE: {}", hexes.join(" "));
        assert_eq!(
            lines_with(&g, "LANDING ZONE"),
            [format!("{zone}; Ada [1] stands on (0, 0), Brask [2] stands on (1, 0), Cog [3] stands on (0, 1)")]
        );
        // Right under the map, in the compact text too.
        let compact = g.render_text_compact();
        let lines: Vec<&str> = compact.lines().collect();
        let at = lines.iter().position(|l| l.starts_with("LANDING ZONE: ")).unwrap();
        assert!(lines[at - 1].starts_with("  r="), "{compact}");
        g.test_place(1, Hex::new(-3, 0));
        assert_eq!(
            lines_with(&g, "LANDING ZONE"),
            [format!("{zone}; Brask [2] stands on (1, 0), Cog [3] stands on (0, 1)")]
        );
        // No unit on it, then an enemy out of sight on it: the hexes only.
        for (id, r) in [(1, 0), (2, 1), (3, 2)] {
            g.test_place(id, Hex::new(-12, r));
        }
        assert_eq!(lines_with(&g, "LANDING ZONE"), [zone.as_str()]);
        g.test_place(4, ORIGIN);
        assert!(!g.in_sight(g.test_entity(4)));
        assert_eq!(lines_with(&g, "LANDING ZONE"), [zone]);
    }

    #[test]
    fn hand_note_says_when_fewer_ap_keep_the_cards() {
        let keep = " (with fewer than 2 AP left, the cards are kept when no awake enemy in sight was within 6 hexes \
                    at the start of the turn)";
        let mut g = Game::new(1);
        enemy_in_sight_far(&mut g);
        g.test_set_hand(1, &[Card::Brace, Card::Aim]);
        // No awake enemy at the turn start: Discard at 2 AP or more, Keep below.
        g.test_set_awake_enemy_at_turn_start(false);
        g.test_set_ap(1, 2);
        assert_eq!((g.hand_fate(2), g.hand_fate(1)), (HandFate::Discard, HandFate::KeepNewSight));
        assert_eq!(
            g.action_notes(),
            [format!(
                "HAND NOTE: at end of turn these cards would be discarded {F_IS_AWAKE}: brace, aim (aim and an attack \
                 need 3 AP){keep}"
            )]
        );
        // An awake enemy at the turn start: Discard at any AP, no keep sentence.
        g.test_set_awake_enemy_at_turn_start(true);
        g.test_set_ap(1, 3);
        assert_eq!(g.hand_fate(1), HandFate::Discard);
        let note = format!(
            "HAND NOTE: at end of turn these cards would be discarded {F_IS_AWAKE}: brace, aim (aim needs a target in range now)"
        );
        assert_eq!(g.action_notes(), [note]);
    }

    #[test]
    fn outcome_text_shows_the_minerals() {
        for (kills, title) in [(true, "VICTORY"), (false, "RETREAT")] {
            let mut g = open_game();
            g.test_set_terrain(Hex::new(0, -1), Terrain::Rock);
            g.test_act("mine 0 -1");
            if kills {
                kill_apex(&mut g);
            }
            for _ in 0..3 {
                g.test_act("extract");
            }
            let last = *g.test_event_texts().last().unwrap();
            assert!(last.starts_with(title) && last.ends_with(" Materials carried home: minerals 1, bio material 0, apex parts 0."), "{last}");
            let first = g.render_text().lines().next().unwrap().to_string();
            assert!(first.starts_with("GAME OVER: ") && first.contains("Materials carried home: minerals 1, bio material 0, apex parts 0."), "{first}");
            assert_eq!(g.snapshot()["minerals"], 1);
        }
        let mut g = open_game();
        g.materials.minerals = 2;
        for id in 1..=3 {
            g.test_damage(id, 99);
        }
        assert_eq!(*g.test_event_texts().last().unwrap(), "DEFEAT: all squad units are destroyed or turned. Materials lost: minerals 2, bio material 0, apex parts 0.");
    }

    /// `sign_policy`, but with no normal sign the active unit walks in the direction of the far
    /// sign, when there is one and a hex in that direction is in reach.
    fn far_sign_policy(g: &Game) -> Action {
        let normal = sign_policy(g);
        let Some(far) = g.far_sign().filter(|_| matches!(normal, Action::Go { .. })) else {
            return normal;
        };
        let me = g.active_unit();
        let (here, ap) = (g.pos(me), g.vitals(me).ap);
        g.go_reachable()
            .into_iter()
            .filter(|(h, (steps, _))| *h != here && *steps <= ap && vision::direction(here, *h) == Some(far.direction))
            .min_by_key(|(h, (steps, _))| (Reverse(*steps), *h))
            .map_or(normal, |(to, _)| Action::Go { to })
    }

    /// Rounds from now until an enemy is in sight, with `policy`. `None` when the game ends first
    /// or after 30 rounds.
    fn rounds_to_sight(mut g: Game, policy: fn(&Game) -> Action) -> Option<i32> {
        let start = g.round();
        while !g.enemy_in_sight() {
            if g.outcome().is_some() || g.round() > start + 30 {
                return None;
            }
            g.act(&policy(&g)).expect("the policy picks a legal action");
        }
        Some((g.round() - start) as i32)
    }

    /// Slice 6 numbers 1 and 2 for seeds 1-20 (run with `--nocapture` to see them).
    #[test]
    fn slice6_far_sign_measurements() {
        let (mut kills, mut shown, mut in_sight) = (0, 0, 0);
        // (seed, rounds without the far sign, rounds with it)
        let mut runs: Vec<(u64, Option<i32>, Option<i32>)> = Vec::new();
        let mut search = runs.clone();
        for seed in 1..=20 {
            let mut g = Game::new(seed);
            for _ in 0..600 {
                if g.kills() > 0 || g.outcome().is_some() {
                    break;
                }
                g.act(&sign_policy(&g)).expect("the policy picks a legal action");
            }
            if g.kills() == 0 || g.outcome().is_some() {
                continue;
            }
            kills += 1;
            shown += u32::from(g.far_sign().is_some());
            in_sight += u32::from(g.enemy_in_sight());
            runs.push((seed, rounds_to_sight(g.test_clone(), sign_policy), rounds_to_sight(g.test_clone(), far_sign_policy)));
            // The search alone: without the enemies that are already in sight at the first kill.
            for e in g.enemies_in_sight() {
                g.test_remove(g.unit(e).id);
            }
            search.push((seed, rounds_to_sight(g.test_clone(), sign_policy), rounds_to_sight(g, far_sign_policy)));
        }
        let summary = |v: Vec<i32>| (v.len(), (!v.is_empty()).then(|| spread(v)));
        println!(
            "slice 6: first kill in {kills} of 20 seeds; right after it: far sign in {shown}, another enemy in sight in {in_sight}"
        );
        for (title, list) in [("second enemy", runs), ("search alone", search)] {
            println!(
                "{title}, (runs, (min, median, max)): without far sign {:?}, with far sign {:?}; per seed {list:?}",
                summary(list.iter().filter_map(|r| r.1).collect()),
                summary(list.iter().filter_map(|r| r.2).collect())
            );
        }
        assert!(kills > 0);
    }

    /// Slice 6 number 3: Ada walks away from the landing zone and waits; Cog and Brask extract.
    /// Counts the BLIGHT WARNING lines in the state after each action up to round 20.
    #[test]
    fn slice6_blight_warning_measurement() {
        for kills in [0, 1, 2] {
            let mut g = open_game();
            g.test_set_kills(1, kills);
            let mut lines = Vec::new();
            while g.round() <= 20 && g.outcome().is_none() {
                let here = g.pos(g.active_unit());
                let action = match active_name(&g) {
                    "Ada" if here.distance(ORIGIN) < 9 => format!("go {} 0", here.q - 3),
                    "Ada" => "end_turn".to_string(),
                    _ => "extract".to_string(),
                };
                g.test_act(&action);
                lines.extend(lines_with(&g, "BLIGHT WARNING"));
            }
            println!("slice 6: Ada with {kills} kills, 9 hexes out, to round {}: {} lines {lines:?}", g.round(), lines.len());
            // She needs 3 turns and turns in round 20 - 2 * kills, so the warning starts 2 rounds before.
            let first = format!("BLIGHT WARNING: Ada [1] (mutation 13) turns into an enemy in round {}, ", 20 - 2 * kills);
            assert!(lines[0].starts_with(&first), "{lines:?}");
            assert_eq!(g.round(), 20 - 2 * kills);
        }
    }
}
