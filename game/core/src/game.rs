//! Game state and rules: one hex map, the squad against three enemies, speed order, AP,
//! move, attack, end turn, death, and the win/loss outcome. Enemy turns run automatically
//! (see `ai`).

use crate::ai;
use crate::hex::Hex;
use crate::map::{HexMap, Terrain};
use crate::rng::Rng;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Faction {
    Squad,
    Enemy,
}

/// How the game ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    /// All enemies are dead.
    Victory,
    /// All squad units are dead.
    Defeat,
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Outcome::Victory => "victory",
            Outcome::Defeat => "defeat",
        })
    }
}

#[derive(Component, Clone, Debug)]
pub struct Unit {
    pub id: u32,
    pub name: String,
    pub faction: Faction,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Pos(pub Hex);

#[derive(Component, Clone, Copy, Debug)]
pub struct Stats {
    pub speed: u32,
    pub max_ap: u32,
    pub max_hp: u32,
    /// Damage of the basic attack.
    pub damage: u32,
}

#[derive(Component, Clone, Copy, Debug)]
pub struct Vitals {
    pub hp: u32,
    pub ap: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Move { to: Hex },
    Attack { target: u32 },
    EndTurn,
}

impl Action {
    pub const MOVE_AP: u32 = 1;
    pub const ATTACK_AP: u32 = 2;

    pub fn ap_cost(&self) -> u32 {
        match self {
            Action::Move { .. } => Self::MOVE_AP,
            Action::Attack { .. } => Self::ATTACK_AP,
            Action::EndTurn => 0,
        }
    }

    /// Text form: `move <q> <r>`, `attack <unit id>` or `end_turn`.
    pub fn parse(s: &str) -> Result<Action, String> {
        let cleaned = s.replace([',', '(', ')', '[', ']'], " ");
        let parts: Vec<&str> = cleaned.split_whitespace().collect();
        match parts.as_slice() {
            ["end_turn"] => Ok(Action::EndTurn),
            ["move", q, r] => {
                let q = q.parse().map_err(|_| format!("bad q value: {q}"))?;
                let r = r.parse().map_err(|_| format!("bad r value: {r}"))?;
                Ok(Action::Move { to: Hex::new(q, r) })
            }
            ["attack", id] => {
                let target = id
                    .parse()
                    .map_err(|_| format!("bad unit id: {id}. Use 'attack <unit id>', e.g. 'attack 4'."))?;
                Ok(Action::Attack { target })
            }
            _ => Err(format!(
                "unknown action '{s}'. Valid verbs: move, attack, end_turn. \
                 Use the exact text from the actions tool, e.g. 'move 1 0', 'attack 4' or 'end_turn'."
            )),
        }
    }
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Move { to } => write!(f, "move {} {}", to.q, to.r),
            Action::Attack { target } => write!(f, "attack {target}"),
            Action::EndTurn => write!(f, "end_turn"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Event {
    pub round: u32,
    pub text: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActionInfo {
    pub action: String,
    pub ap_cost: u32,
    pub description: String,
}

#[derive(Serialize)]
struct UnitView {
    id: u32,
    name: String,
    faction: Faction,
    pos: Hex,
    hp: u32,
    max_hp: u32,
    ap: u32,
    max_ap: u32,
    speed: u32,
    damage: u32,
    active: bool,
}

#[derive(Serialize)]
struct TileView {
    q: i32,
    r: i32,
    terrain: Terrain,
}

#[derive(Serialize)]
struct Snapshot {
    seed: u64,
    round: u32,
    /// `null` while play continues.
    outcome: Option<Outcome>,
    /// `null` when the game is over.
    active_unit: Option<u32>,
    turn_order: Vec<u32>,
    units: Vec<UnitView>,
    map_radius: i32,
    tiles: Vec<TileView>,
}

pub struct Game {
    world: World,
    /// Living units in spawn order: squad (ids 1-3), then enemies (ids 4-6).
    units: Vec<Entity>,
    /// Turn order of the current round. Only living units.
    order: Vec<Entity>,
    /// Index of the active unit in `order`.
    active: usize,
    round: u32,
    seed: u64,
    #[allow(dead_code)] // used for hit chances later
    rng: Rng,
    map: HexMap,
    events: Vec<Event>,
    outcome: Option<Outcome>,
}

impl Game {
    pub const MAP_RADIUS: i32 = 6;
    /// Enemies spawn at least this far from (0, 0).
    pub const ENEMY_MIN_DISTANCE: i32 = 4;
    pub const SQUAD_DAMAGE: u32 = 3;
    pub const ENEMY_DAMAGE: u32 = 2;
    const FIRST_ENEMY_ID: u32 = 4;

    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut map = HexMap::generate(Self::MAP_RADIUS, &mut rng);
        let mut world = World::new();
        let mut units = Vec::new();

        // (name, speed, start position)
        let squad = [
            ("Ada", 5, Hex::new(0, 0)),
            ("Brask", 3, Hex::new(1, 0)),
            ("Cog", 4, Hex::new(0, 1)),
        ];
        for (i, (name, speed, pos)) in squad.into_iter().enumerate() {
            map.set(pos, Terrain::Plain);
            let stats = Stats { speed, max_ap: 3, max_hp: 10, damage: Self::SQUAD_DAMAGE };
            units.push(spawn(&mut world, i as u32 + 1, name, Faction::Squad, pos, stats));
        }

        // Enemy positions are drawn after the map, so a seed still gives the same map.
        let enemies = [("Blightling a", 6), ("Blightling b", 4), ("Blightling c", 2)];
        let occupied: Vec<Hex> = squad.iter().map(|(_, _, pos)| *pos).collect();
        let spots = pick_enemy_hexes(&map, &occupied, enemies.len(), &mut rng);
        for (i, ((name, speed), pos)) in enemies.into_iter().zip(spots).enumerate() {
            let stats = Stats { speed, max_ap: 3, max_hp: 8, damage: Self::ENEMY_DAMAGE };
            units.push(spawn(&mut world, Self::FIRST_ENEMY_ID + i as u32, name, Faction::Enemy, pos, stats));
        }

        let mut game = Game {
            world,
            units,
            order: Vec::new(),
            active: 0,
            round: 0,
            seed,
            rng,
            map,
            events: Vec::new(),
            outcome: None,
        };
        game.log("The squad lands on the planet. Blightlings a, b and c lurk nearby. Destroy them all.");
        game.check_outcome();
        game.start_round();
        game.run_enemy_turns();
        game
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

    /// `None` while play continues.
    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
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
    /// All living units, in spawn order.
    pub(crate) fn living(&self) -> &[Entity] {
        &self.units
    }

    fn log(&mut self, text: impl Into<String>) {
        self.events.push(Event { round: self.round, text: text.into() });
    }

    /// The unit whose turn it is. While the game is over, this is the unit that acted last.
    pub fn active_unit(&self) -> Entity {
        self.order[self.active]
    }

    fn entity_by_id(&self, id: u32) -> Option<Entity> {
        self.units.iter().copied().find(|e| self.unit(*e).id == id)
    }

    fn start_round(&mut self) {
        self.round += 1;
        let mut order: Vec<(usize, Entity)> = self.units.iter().copied().enumerate().collect();
        // Higher speed acts first. Ties: lower unit index first (so squad before enemies).
        order.sort_by_key(|(i, e)| (Reverse(self.stats(*e).speed), *i));
        self.order = order.into_iter().map(|(_, e)| e).collect();
        self.active = 0;
        self.begin_turn();
    }

    fn begin_turn(&mut self) {
        let e = self.active_unit();
        let max_ap = self.stats(e).max_ap;
        self.world.get_mut::<Vitals>(e).expect("vitals").ap = max_ap;
        let name = self.unit(e).name.clone();
        let round = self.round;
        self.log(format!("Round {round}: {name}'s turn ({max_ap} AP)."));
    }

    /// Ends the active unit's turn: its unused AP is lost, and the next unit's turn begins.
    fn end_turn(&mut self) -> String {
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        let unused = {
            let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
            let unused = v.ap;
            v.ap = 0;
            unused
        };
        let msg = if unused > 0 {
            format!("{name} ends the turn ({unused} AP unused, lost).")
        } else {
            format!("{name} ends the turn (all AP used).")
        };
        self.log(msg.clone());
        self.active += 1;
        if self.active >= self.order.len() {
            self.start_round();
        } else {
            self.begin_turn();
        }
        msg
    }

    /// Lowers AP of `e` by `cost`. Returns the AP left.
    fn spend_ap(&mut self, e: Entity, cost: u32) -> u32 {
        let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
        v.ap -= cost;
        v.ap
    }

    /// Lowers HP of `e` by `amount` (not below 0). Returns the HP left.
    fn damage(&mut self, e: Entity, amount: u32) -> u32 {
        let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
        v.hp = v.hp.saturating_sub(amount);
        v.hp
    }

    /// Removes a dead unit from `units`, `order` and the map, and checks the outcome.
    /// A dead unit that has not acted yet this round loses its turn.
    fn destroy(&mut self, e: Entity) {
        let name = self.unit(e).name.clone();
        if let Some(i) = self.order.iter().position(|x| *x == e) {
            // Only the active unit attacks, and only units of the other faction.
            debug_assert_ne!(i, self.active, "the active unit cannot be destroyed in its own turn");
            self.order.remove(i);
            if i < self.active {
                self.active -= 1;
            }
        }
        self.units.retain(|x| *x != e);
        self.world.despawn(e);
        self.log(format!("{name} is destroyed."));
        self.check_outcome();
    }

    fn check_outcome(&mut self) {
        if self.outcome.is_some() {
            return;
        }
        let alive = |f: Faction| self.units.iter().any(|e| self.unit(*e).faction == f);
        let outcome = if !alive(Faction::Enemy) {
            Outcome::Victory
        } else if !alive(Faction::Squad) {
            Outcome::Defeat
        } else {
            return;
        };
        self.outcome = Some(outcome);
        self.log(match outcome {
            Outcome::Victory => "VICTORY: all enemies are destroyed.",
            Outcome::Defeat => "DEFEAT: all squad units are destroyed.",
        });
    }

    pub(crate) fn unit_at(&self, h: Hex) -> Option<Entity> {
        self.units.iter().copied().find(|e| self.pos(*e) == h)
    }

    /// Legal actions of the active unit (squad or enemy). Empty when the game is over.
    pub(crate) fn legal_actions_raw(&self) -> Vec<Action> {
        if self.outcome.is_some() {
            return Vec::new();
        }
        let e = self.active_unit();
        let ap = self.vitals(e).ap;
        let here = self.pos(e);
        let faction = self.unit(e).faction;
        let mut out = Vec::new();
        if ap >= Action::MOVE_AP {
            for n in here.neighbors() {
                if self.map.is_passable(n) && self.unit_at(n).is_none() {
                    out.push(Action::Move { to: n });
                }
            }
        }
        if ap >= Action::ATTACK_AP {
            let mut targets: Vec<u32> = here
                .neighbors()
                .into_iter()
                .filter_map(|n| self.unit_at(n))
                .filter(|t| self.unit(*t).faction != faction)
                .map(|t| self.unit(t).id)
                .collect();
            targets.sort_unstable();
            out.extend(targets.into_iter().map(|target| Action::Attack { target }));
        }
        out.push(Action::EndTurn);
        out
    }

    pub fn legal_actions(&self) -> Vec<ActionInfo> {
        self.legal_actions_raw()
            .into_iter()
            .map(|a| {
                let description = match &a {
                    Action::Move { to } => {
                        let t = self.map.get(*to).expect("tile");
                        format!("Move to the adjacent hex {to} ({t:?}). Arguments are absolute target coordinates.")
                    }
                    Action::Attack { target } => {
                        let t = self.entity_by_id(*target).expect("attack target");
                        let dmg = self.stats(self.active_unit()).damage;
                        format!(
                            "Attack {} [{}] at {}, HP {}/{}, for {dmg} damage.",
                            self.unit(t).name,
                            target,
                            self.pos(t),
                            self.vitals(t).hp,
                            self.stats(t).max_hp
                        )
                    }
                    Action::EndTurn => match self.vitals(self.active_unit()).ap {
                        0 => "End the turn of the active unit.".to_string(),
                        ap => format!("End the turn of the active unit ({ap} AP unused, lost)."),
                    },
                };
                ActionInfo { action: a.to_string(), ap_cost: a.ap_cost(), description }
            })
            .collect()
    }

    /// Does one action for the active squad unit. If the turn passes to enemies, their turns run
    /// automatically until a squad unit is active or the game is over. Returns a short result
    /// text; everything that happened is in `events`.
    pub fn act(&mut self, action: &Action) -> Result<String, String> {
        if let Some(outcome) = self.outcome {
            return Err(format!("The game is over: {outcome}."));
        }
        if !self.legal_actions_raw().contains(action) {
            return Err(format!("'{action}' is not a legal action now. Call the actions tool for the list."));
        }
        let msg = self.apply(action);
        self.run_enemy_turns();
        Ok(msg)
    }

    /// Does a legal action for the active unit and logs it.
    fn apply(&mut self, action: &Action) -> String {
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        match *action {
            Action::Move { to } => {
                self.world.get_mut::<Pos>(e).expect("pos").0 = to;
                let ap = self.spend_ap(e, action.ap_cost());
                let msg = format!("{name} moves to {to}. AP left: {ap}.");
                self.log(msg.clone());
                msg
            }
            Action::Attack { target } => {
                let t = self.entity_by_id(target).expect("attack target");
                let ap = self.spend_ap(e, action.ap_cost());
                let dmg = self.stats(e).damage;
                let hp = self.damage(t, dmg);
                let max_hp = self.stats(t).max_hp;
                let target_name = self.unit(t).name.clone();
                let msg = format!(
                    "{name} attacks {target_name} [{target}] for {dmg} damage. {target_name} HP {hp}/{max_hp}. AP left: {ap}."
                );
                self.log(msg.clone());
                if hp == 0 {
                    self.destroy(t);
                }
                msg
            }
            Action::EndTurn => self.end_turn(),
        }
    }

    /// Runs enemy turns until a squad unit is active or the game is over.
    fn run_enemy_turns(&mut self) {
        while self.outcome.is_none() && self.unit(self.active_unit()).faction == Faction::Enemy {
            let action = ai::choose_action(self);
            debug_assert!(self.legal_actions_raw().contains(&action), "AI chose an illegal action: {action}");
            self.apply(&action);
        }
    }

    /// Map glyph of a unit: the id for squad units, `a`, `b`, `c`, ... for enemies (ids 4, 5, 6, ...).
    fn glyph(&self, e: Entity) -> char {
        let u = self.unit(e);
        let glyph = match u.faction {
            Faction::Squad => char::from_digit(u.id, 10),
            Faction::Enemy => char::from_u32('a' as u32 + u.id.saturating_sub(Self::FIRST_ENEMY_ID))
                .filter(char::is_ascii_lowercase),
        };
        glyph.unwrap_or('?')
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let active = self.outcome.is_none().then(|| self.active_unit());
        let units = self
            .units
            .iter()
            .map(|e| {
                let u = self.unit(*e);
                let s = self.stats(*e);
                let v = self.vitals(*e);
                UnitView {
                    id: u.id,
                    name: u.name.clone(),
                    faction: u.faction,
                    pos: self.pos(*e),
                    hp: v.hp,
                    max_hp: s.max_hp,
                    ap: v.ap,
                    max_ap: s.max_ap,
                    speed: s.speed,
                    damage: s.damage,
                    active: Some(*e) == active,
                }
            })
            .collect();
        let snap = Snapshot {
            seed: self.seed,
            round: self.round,
            outcome: self.outcome,
            active_unit: active.map(|e| self.unit(e).id),
            turn_order: self.order.iter().map(|e| self.unit(*e).id).collect(),
            units,
            map_radius: self.map.radius,
            tiles: self.map.iter().map(|(h, t)| TileView { q: h.q, r: h.r, terrain: t }).collect(),
        };
        serde_json::to_value(snap).expect("snapshot")
    }

    /// Text view for AI agents and humans in a terminal.
    pub fn render_text(&self) -> String {
        let active = self.outcome.is_none().then(|| self.active_unit());
        let mut out = String::new();
        if let Some(outcome) = self.outcome {
            let why = match outcome {
                Outcome::Victory => "All enemies are destroyed.",
                Outcome::Defeat => "All squad units are destroyed.",
            };
            let title = outcome.to_string().to_uppercase();
            out += &format!("GAME OVER: {title} | round {} | {why} No more actions are possible.\n", self.round);
        } else {
            let a = self.active_unit();
            let u = self.unit(a);
            let v = self.vitals(a);
            out += &format!("ROUND {} | active unit: {} [{}] | AP {}/{}\n", self.round, u.name, u.id, v.ap, self.stats(a).max_ap);
        }
        out += "Rule: unused AP is lost at the end of a turn.\n";
        out += "Goal: destroy all enemies. The squad loses when all its units are destroyed.\n";
        let order: Vec<String> = self
            .order
            .iter()
            .map(|e| format!("{} [{}] (spd {})", self.unit(*e).name, self.unit(*e).id, self.stats(*e).speed))
            .collect();
        out += &format!("Turn order this round: {}\n\n", order.join(" > "));

        out += "UNITS\n";
        for e in &self.units {
            let u = self.unit(*e);
            let s = self.stats(*e);
            let v = self.vitals(*e);
            let mark = if Some(*e) == active { " <- active" } else { "" };
            // Padded columns: Faction (Debug) and Hex (Display) ignore width flags, so format them first.
            let faction = format!("{:?}", u.faction);
            let pos = self.pos(*e).to_string();
            out += &format!(
                "  [{}] {:<12} {:<5} map '{}' at {:<8}  HP {:>2}/{:<2}  AP {}/{}  speed {}  damage {}{}\n",
                u.id,
                u.name,
                faction,
                self.glyph(*e),
                pos,
                v.hp,
                s.max_hp,
                v.ap,
                s.max_ap,
                s.speed,
                s.damage,
                mark
            );
        }

        out += "\nMAP (axial coordinates; each row is one r value, columns are q)\n";
        out += "Legend: . plain   \" scrub   # rock (blocked)   1-3 squad units (by id)   \
                a-c enemies (a = id 4, b = id 5, c = id 6)\n";
        out += "Neighbors of (q, r): (q+1, r) (q-1, r) (q, r-1) (q+1, r-1) (q, r+1) (q-1, r+1)\n";
        let rad = self.map.radius;
        let width = (4 * rad + 1) as usize;
        for r in -rad..=rad {
            let mut row = vec![' '; width];
            let q_min = (-rad).max(-r - rad);
            let q_max = rad.min(-r + rad);
            for q in q_min..=q_max {
                let h = Hex::new(q, r);
                let x = (2 * q + r + 2 * rad) as usize;
                row[x] = match self.unit_at(h) {
                    Some(e) => self.glyph(e),
                    None => self.map.get(h).map(Terrain::glyph).unwrap_or(' '),
                };
            }
            let line: String = row.into_iter().collect();
            out += &format!("  r={:>3} | {}  (q {}..{})\n", r, line.trim_end(), q_min, q_max);
        }
        out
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

/// Start hexes for `count` enemies, drawn with the seeded `rng`.
///
/// Candidates are passable, not in `occupied`, reachable from (0, 0) by BFS over passable hexes,
/// and at distance >= `Game::ENEMY_MIN_DISTANCE` from (0, 0). They are sorted by `Hex` order;
/// each pick is `rng.below(len)` and is removed from the list. If there are too few candidates,
/// the farthest free reachable hexes fill up the rest. (On a map that is nearly all rock, the
/// farthest free passable hexes anywhere come last, so this never fails.)
fn pick_enemy_hexes(map: &HexMap, occupied: &[Hex], count: usize, rng: &mut Rng) -> Vec<Hex> {
    let origin = Hex::new(0, 0);
    let reachable = map.bfs(origin, |h| map.is_passable(h));
    let free = |h: &Hex| map.is_passable(*h) && !occupied.contains(h);

    // BTreeMap keys are already in `Hex` order.
    let mut candidates: Vec<Hex> = reachable
        .keys()
        .copied()
        .filter(|h| free(h) && h.distance(origin) >= Game::ENEMY_MIN_DISTANCE)
        .collect();
    let mut picks = Vec::new();
    while picks.len() < count && !candidates.is_empty() {
        let i = rng.below(candidates.len() as u32) as usize;
        picks.push(candidates.remove(i));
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

    /// Puts unit `id` on `to` and makes that hex plain. Panics if another unit stands there.
    pub(crate) fn test_place(&mut self, id: u32, to: Hex) {
        let e = self.test_entity(id);
        if let Some(other) = self.unit_at(to) {
            assert_eq!(other, e, "test_place: {to} is taken by {}", self.unit(other).name);
        }
        self.map.set(to, Terrain::Plain);
        self.world.get_mut::<Pos>(e).expect("pos").0 = to;
    }

    pub(crate) fn test_set_hp(&mut self, id: u32, hp: u32) {
        let e = self.test_entity(id);
        self.world.get_mut::<Vitals>(e).expect("vitals").hp = hp;
    }

    /// Damage outside the normal rules. Destroys the unit at 0 HP.
    pub(crate) fn test_damage(&mut self, id: u32, amount: u32) {
        let e = self.test_entity(id);
        if self.damage(e, amount) == 0 {
            self.destroy(e);
        }
    }

    /// Makes every hex plain.
    pub(crate) fn test_clear_map(&mut self) {
        let hexes: Vec<Hex> = self.map.iter().map(|(h, _)| h).collect();
        for h in hexes {
            self.map.set(h, Terrain::Plain);
        }
    }

    pub(crate) fn test_event_texts(&self) -> Vec<&str> {
        self.events.iter().map(|e| e.text.as_str()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: Hex = Hex::new(0, 0);

    /// Seed 7 map glyphs in `Hex` order, recorded before enemies were added.
    const SEED_7_MAP: &str = ".#.#.#...\".\"....\"..#..\"\".##....\".\"#...#..#\".#.#.......................\"...\"..\"....#\"##...#..\"#.........\"....#\"..\"......\"\"..\"...";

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
    }

    #[test]
    fn three_enemies_spawn_deterministically() {
        for seed in [1, 7, 42, 1234, 771_074_660] {
            let a = Game::new(seed);
            let b = Game::new(seed);
            // Positions at spawn: compare fresh games before any squad action. Enemies that
            // already acted (Blightling a moves first) still match because the AI is deterministic.
            let positions = |g: &Game| -> Vec<(u32, Hex)> {
                g.units
                    .iter()
                    .filter(|e| g.unit(**e).faction == Faction::Enemy)
                    .map(|e| (g.unit(*e).id, g.pos(*e)))
                    .collect()
            };
            assert_eq!(positions(&a), positions(&b));
            assert_eq!(positions(&a).iter().map(|(id, _)| *id).collect::<Vec<_>>(), [4, 5, 6]);

            // Spawn hexes, checked directly with the spawn rule.
            let mut rng = Rng::new(seed);
            let mut map = HexMap::generate(Game::MAP_RADIUS, &mut rng);
            let squad = [ORIGIN, Hex::new(1, 0), Hex::new(0, 1)];
            for h in squad {
                map.set(h, Terrain::Plain);
            }
            let spots = pick_enemy_hexes(&map, &squad, 3, &mut rng);
            assert_eq!(spots.len(), 3);
            let reachable = map.bfs(ORIGIN, |h| map.is_passable(h));
            for (i, h) in spots.iter().enumerate() {
                assert!(map.is_passable(*h), "seed {seed}: {h} not passable");
                assert!(reachable.contains_key(h), "seed {seed}: {h} not reachable");
                assert!(h.distance(ORIGIN) >= Game::ENEMY_MIN_DISTANCE, "seed {seed}: {h} too close");
                assert!(!squad.contains(h), "seed {seed}: {h} occupied");
                assert!(!spots[..i].contains(h), "seed {seed}: {h} used twice");
            }
            // Enemies that have not acted yet still stand on their spawn hexes.
            assert_eq!(a.pos(a.test_entity(5)), spots[1]);
            assert_eq!(a.pos(a.test_entity(6)), spots[2]);
        }

        // The map for seed 7 is the same as before enemies were added.
        let g = Game::new(7);
        let glyphs: String = g.map.iter().map(|(_, t)| t.glyph()).collect();
        assert_eq!(glyphs, SEED_7_MAP);
    }

    #[test]
    fn enemy_spawn_fills_up_with_farthest_reachable_hexes() {
        let mut rng = Rng::new(3);
        let mut map = HexMap::generate(Game::MAP_RADIUS, &mut rng);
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
            ["Blightling a", "Ada", "Cog", "Blightling b", "Brask", "Blightling c"]
        );
        let speeds: Vec<u32> = g.order.iter().map(|e| g.stats(*e).speed).collect();
        assert_eq!(speeds, [6, 5, 4, 4, 3, 2]);
    }

    #[test]
    fn game_starts_on_squad_turn() {
        for seed in [1, 7, 42] {
            let g = Game::new(seed);
            assert_eq!(g.unit(g.active_unit()).faction, Faction::Squad);
            assert_eq!(active_name(&g), "Ada");
            // Blightling a (speed 6) acted before Ada.
            let texts = g.test_event_texts();
            assert!(texts.contains(&"Round 1: Blightling a's turn (3 AP)."));
            assert!(texts.iter().any(|t| t.starts_with("Blightling a ends the turn")));
            assert_eq!(g.outcome(), None);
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
        assert!(g.render_text().contains("Rule: unused AP is lost at the end of a turn."));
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
    fn move_description_names_absolute_target() {
        let g = Game::new(1);
        let info = g.legal_actions().into_iter().find(|a| a.action.starts_with("move")).expect("a move");
        assert!(info.description.starts_with("Move to the adjacent hex ("));
        assert!(info.description.ends_with("). Arguments are absolute target coordinates."));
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
        assert_eq!(info.description, "Attack Blightling a [4] at (-1, 0), HP 8/8, for 3 damage.");

        let msg = g.act(&Action::Attack { target: 4 }).unwrap();
        assert_eq!(msg, "Ada attacks Blightling a [4] for 3 damage. Blightling a HP 5/8. AP left: 1.");
        assert_eq!(g.vitals(g.test_entity(1)).ap, 1);
        assert_eq!(g.vitals(g.test_entity(4)).hp, 5);
        // 1 AP is not enough for a second attack.
        assert!(g.act(&Action::Attack { target: 4 }).is_err());
    }

    #[test]
    fn attack_not_adjacent_is_rejected() {
        let mut g = Game::new(1);
        let c = g.test_entity(6);
        assert!(g.pos(c).distance(ORIGIN) >= Game::ENEMY_MIN_DISTANCE);
        assert!(g.act(&Action::Attack { target: 6 }).is_err());
        assert!(g.act(&Action::Attack { target: 99 }).is_err());
        assert_eq!(g.vitals(g.active_unit()).ap, 3);
        assert_eq!(g.vitals(c).hp, 8);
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
        let mut g = Game::new(1);
        assert_eq!(active_name(&g), "Ada");

        // Blightling a acts before Ada in the order: removing it must keep Ada active.
        g.test_place(4, Hex::new(-1, 0));
        g.test_set_hp(4, 3);
        g.act(&Action::Attack { target: 4 }).unwrap();
        assert!(g.test_event_texts().contains(&"Blightling a is destroyed."));
        assert_eq!(active_name(&g), "Ada");
        assert_eq!(names_in_order(&g), ["Ada", "Cog", "Blightling b", "Brask", "Blightling c"]);
        assert_eq!(g.unit_at(Hex::new(-1, 0)), None);
        assert_eq!(g.units.len(), 5);
        assert!(g.snapshot()["units"].as_array().unwrap().iter().all(|u| u["id"] != 4));
        assert!(!g.render_text().contains("Blightling a"));

        // Blightling b acts after Cog: it dies before its turn, so its turn is skipped.
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(active_name(&g), "Cog");
        let cog_pos = g.pos(g.active_unit());
        let spot = cog_pos.add(Hex::new(-1, 0));
        g.test_place(5, spot);
        g.test_set_hp(5, 2);
        g.act(&Action::Attack { target: 5 }).unwrap();
        assert!(g.test_event_texts().contains(&"Blightling b is destroyed."));
        assert_eq!(g.unit_at(spot), None);
        assert_eq!(names_in_order(&g), ["Ada", "Cog", "Brask", "Blightling c"]);

        g.act(&Action::EndTurn).unwrap();
        assert_eq!(active_name(&g), "Brask");
        assert!(!g.test_event_texts().iter().any(|t| t.contains("Blightling b's turn")));
        assert_eq!(g.outcome(), None);
    }

    #[test]
    fn victory_when_all_enemies_dead() {
        let mut g = Game::new(1);
        g.test_damage(4, 99);
        g.test_damage(5, 99);
        assert_eq!(g.outcome(), None);
        g.test_place(6, Hex::new(-1, 0));
        g.test_set_hp(6, 3);
        g.act(&Action::Attack { target: 6 }).unwrap();

        assert_eq!(g.outcome(), Some(Outcome::Victory));
        assert!(g.legal_actions().is_empty());
        assert_eq!(g.act(&Action::EndTurn), Err("The game is over: victory.".to_string()));
        assert!(g.render_text().starts_with("GAME OVER: VICTORY"));
        let snap = g.snapshot();
        assert_eq!(snap["outcome"], "victory");
        assert!(snap["active_unit"].is_null());
        assert_eq!(g.test_event_texts().last(), Some(&"VICTORY: all enemies are destroyed."));
    }

    #[test]
    fn defeat_when_all_squad_dead() {
        for seed in [1, 2, 3, 7, 42] {
            let mut g = Game::new(seed);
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
        // A fixed policy: attack when possible, otherwise cycle through the legal actions.
        let mut a = Game::new(99);
        let mut script = Vec::new();
        for step in 0..300usize {
            if a.outcome().is_some() {
                break;
            }
            let legal = a.legal_actions_raw();
            let action = legal
                .iter()
                .find(|x| matches!(x, Action::Attack { .. }))
                .cloned()
                .unwrap_or_else(|| legal[step % legal.len()].clone());
            a.act(&action).unwrap();
            script.push(action);
        }
        assert!(script.len() > 20);

        let mut b = Game::new(99);
        for action in &script {
            b.act(action).unwrap();
        }
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.events(), b.events());
        assert_eq!(a.render_text(), b.render_text());
    }

    #[test]
    fn parse_roundtrip() {
        for s in ["move 1 -1", "attack 4", "end_turn"] {
            assert_eq!(Action::parse(s).unwrap().to_string(), s);
        }
        assert_eq!(Action::parse("move (1, -1)").unwrap(), Action::Move { to: Hex::new(1, -1) });
        assert_eq!(Action::parse("attack [4]").unwrap(), Action::Attack { target: 4 });
        assert!(Action::parse("attack a").is_err());
        let err = Action::parse("fly 1 2").unwrap_err();
        assert!(err.contains("move, attack, end_turn"), "{err}");
    }

    #[test]
    fn map_shows_enemy_letters() {
        let g = Game::new(1);
        let text = g.render_text();
        assert!(text.contains("a-c enemies (a = id 4, b = id 5, c = id 6)"));
        assert_eq!(g.glyph(g.test_entity(4)), 'a');
        assert_eq!(g.glyph(g.test_entity(5)), 'b');
        assert_eq!(g.glyph(g.test_entity(6)), 'c');
        assert_eq!(g.glyph(g.test_entity(2)), '2');
        // Only the hex cells of each map row, without the "r=" and "(q ..)" labels.
        let cells: String = text
            .lines()
            .filter(|l| l.starts_with("  r="))
            .filter_map(|l| l.split(" | ").nth(1))
            .map(|l| l.split("  (q").next().unwrap_or(""))
            .collect();
        for c in ['a', 'b', 'c', '1', '2', '3'] {
            assert_eq!(cells.matches(c).count(), 1, "glyph {c} must be on the map once");
        }
        assert!(text.contains("[5] Blightling b Enemy"));
        assert!(text.contains("HP  8/8"));
    }
}
