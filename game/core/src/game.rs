//! Game state and rules. H1 scope: one hex map, the squad, speed order, AP, move, end turn.

use crate::hex::Hex;
use crate::map::{HexMap, Terrain};
use crate::rng::Rng;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Faction {
    Squad,
    Enemy,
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
    EndTurn,
}

impl Action {
    pub fn ap_cost(&self) -> u32 {
        match self {
            Action::Move { .. } => 1,
            Action::EndTurn => 0,
        }
    }

    /// Text form: `move <q> <r>` or `end_turn`.
    pub fn parse(s: &str) -> Result<Action, String> {
        let cleaned = s.replace([',', '(', ')'], " ");
        let parts: Vec<&str> = cleaned.split_whitespace().collect();
        match parts.as_slice() {
            ["end_turn"] => Ok(Action::EndTurn),
            ["move", q, r] => {
                let q = q.parse().map_err(|_| format!("bad q value: {q}"))?;
                let r = r.parse().map_err(|_| format!("bad r value: {r}"))?;
                Ok(Action::Move { to: Hex::new(q, r) })
            }
            _ => Err(format!(
                "unknown action '{s}'. Use the exact text from the actions tool, e.g. 'move 1 0' or 'end_turn'."
            )),
        }
    }
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Move { to } => write!(f, "move {} {}", to.q, to.r),
            Action::EndTurn => write!(f, "end_turn"),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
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
    active_unit: u32,
    turn_order: Vec<u32>,
    units: Vec<UnitView>,
    map_radius: i32,
    tiles: Vec<TileView>,
}

pub struct Game {
    world: World,
    units: Vec<Entity>,
    order: Vec<Entity>,
    active: usize,
    round: u32,
    seed: u64,
    #[allow(dead_code)] // used for hit chances later
    rng: Rng,
    map: HexMap,
    events: Vec<Event>,
}

impl Game {
    pub const MAP_RADIUS: i32 = 6;

    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut map = HexMap::generate(Self::MAP_RADIUS, &mut rng);
        let mut world = World::new();

        // (name, speed, start position)
        let squad = [
            ("Ada", 5, Hex::new(0, 0)),
            ("Brask", 3, Hex::new(1, 0)),
            ("Cog", 4, Hex::new(0, 1)),
        ];
        let mut units = Vec::new();
        for (i, (name, speed, pos)) in squad.into_iter().enumerate() {
            map.set(pos, Terrain::Plain);
            let e = world
                .spawn((
                    Unit { id: i as u32 + 1, name: name.to_string(), faction: Faction::Squad },
                    Pos(pos),
                    Stats { speed, max_ap: 3, max_hp: 10 },
                    Vitals { hp: 10, ap: 0 },
                ))
                .id();
            units.push(e);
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
        };
        game.log("The squad lands on the planet.");
        game.start_round();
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

    fn unit(&self, e: Entity) -> &Unit {
        self.world.get::<Unit>(e).expect("unit")
    }
    fn pos(&self, e: Entity) -> Hex {
        self.world.get::<Pos>(e).expect("pos").0
    }
    fn stats(&self, e: Entity) -> Stats {
        *self.world.get::<Stats>(e).expect("stats")
    }
    fn vitals(&self, e: Entity) -> Vitals {
        *self.world.get::<Vitals>(e).expect("vitals")
    }

    fn log(&mut self, text: impl Into<String>) {
        self.events.push(Event { round: self.round, text: text.into() });
    }

    pub fn active_unit(&self) -> Entity {
        self.order[self.active]
    }

    fn start_round(&mut self) {
        self.round += 1;
        let mut order: Vec<(usize, Entity)> = self.units.iter().copied().enumerate().collect();
        // Higher speed acts first. Ties: lower unit index first.
        order.sort_by_key(|(i, e)| (std::cmp::Reverse(self.stats(*e).speed), *i));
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

    fn unit_at(&self, h: Hex) -> Option<Entity> {
        self.units.iter().copied().find(|e| self.pos(*e) == h)
    }

    fn legal_actions_raw(&self) -> Vec<Action> {
        let e = self.active_unit();
        let ap = self.vitals(e).ap;
        let mut out = Vec::new();
        if ap >= 1 {
            for n in self.pos(e).neighbors() {
                if self.map.is_passable(n) && self.unit_at(n).is_none() {
                    out.push(Action::Move { to: n });
                }
            }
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
                        format!("Move one hex to {to} ({t:?}).")
                    }
                    Action::EndTurn => "End the turn of the active unit.".to_string(),
                };
                ActionInfo { action: a.to_string(), ap_cost: a.ap_cost(), description }
            })
            .collect()
    }

    /// Does one action for the active unit. Returns a short result text.
    pub fn act(&mut self, action: &Action) -> Result<String, String> {
        if !self.legal_actions_raw().contains(action) {
            return Err(format!("'{action}' is not a legal action now. Call the actions tool for the list."));
        }
        let e = self.active_unit();
        let name = self.unit(e).name.clone();
        let msg = match action {
            Action::Move { to } => {
                self.world.get_mut::<Pos>(e).expect("pos").0 = *to;
                let mut v = self.world.get_mut::<Vitals>(e).expect("vitals");
                v.ap -= action.ap_cost();
                let ap = v.ap;
                format!("{name} moves to {to}. AP left: {ap}.")
            }
            Action::EndTurn => {
                let m = format!("{name} ends the turn.");
                self.log(m.clone());
                self.active += 1;
                if self.active >= self.order.len() {
                    self.start_round();
                } else {
                    self.begin_turn();
                }
                return Ok(m);
            }
        };
        self.log(msg.clone());
        Ok(msg)
    }

    pub fn snapshot(&self) -> serde_json::Value {
        let active = self.active_unit();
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
                    active: *e == active,
                }
            })
            .collect();
        let snap = Snapshot {
            seed: self.seed,
            round: self.round,
            active_unit: self.unit(active).id,
            turn_order: self.order.iter().map(|e| self.unit(*e).id).collect(),
            units,
            map_radius: self.map.radius,
            tiles: self.map.iter().map(|(h, t)| TileView { q: h.q, r: h.r, terrain: t }).collect(),
        };
        serde_json::to_value(snap).expect("snapshot")
    }

    /// Text view for AI agents and humans in a terminal.
    pub fn render_text(&self) -> String {
        let active = self.active_unit();
        let a = self.unit(active);
        let av = self.vitals(active);
        let mut out = String::new();
        out += &format!("ROUND {} | active unit: {} [{}] | AP {}/{}\n", self.round, a.name, a.id, av.ap, self.stats(active).max_ap);
        let order: Vec<String> = self
            .order
            .iter()
            .map(|e| format!("{}(spd {})", self.unit(*e).name, self.stats(*e).speed))
            .collect();
        out += &format!("Turn order this round: {}\n\n", order.join(" > "));

        out += "UNITS\n";
        for e in &self.units {
            let u = self.unit(*e);
            let s = self.stats(*e);
            let v = self.vitals(*e);
            let mark = if *e == active { " <- active" } else { "" };
            out += &format!(
                "  [{}] {:<6} {:?} at {}  HP {}/{}  AP {}/{}  speed {}{}\n",
                u.id, u.name, u.faction, self.pos(*e), v.hp, s.max_hp, v.ap, s.max_ap, s.speed, mark
            );
        }

        out += "\nMAP (axial coordinates; each row is one r value, columns are q)\n";
        out += "Legend: . plain   \" scrub   # rock (blocked)   1-3 squad units\n";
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
                    Some(e) => char::from_digit(self.unit(e).id, 10).unwrap_or('?'),
                    None => self.map.get(h).map(Terrain::glyph).unwrap_or(' '),
                };
            }
            let line: String = row.into_iter().collect();
            out += &format!("  r={:>3} | {}  (q {}..{})\n", r, line.trim_end(), q_min, q_max);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_map() {
        let a = Game::new(7);
        let b = Game::new(7);
        assert_eq!(a.snapshot(), b.snapshot());
    }

    #[test]
    fn fastest_unit_acts_first() {
        let g = Game::new(1);
        assert_eq!(g.unit(g.active_unit()).name, "Ada");
        let order: Vec<&str> = g.order.iter().map(|e| g.unit(*e).name.as_str()).collect();
        assert_eq!(order, ["Ada", "Cog", "Brask"]);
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
        assert_eq!(g.unit(g.active_unit()).name, "Cog");
    }

    #[test]
    fn new_round_after_all_units() {
        let mut g = Game::new(1);
        for _ in 0..3 {
            g.act(&Action::EndTurn).unwrap();
        }
        assert_eq!(g.round(), 2);
        assert_eq!(g.unit(g.active_unit()).name, "Ada");
    }

    #[test]
    fn illegal_action_is_rejected() {
        let mut g = Game::new(1);
        assert!(g.act(&Action::Move { to: Hex::new(5, 5) }).is_err());
    }

    #[test]
    fn parse_roundtrip() {
        for s in ["move 1 -1", "end_turn"] {
            assert_eq!(Action::parse(s).unwrap().to_string(), s);
        }
        assert_eq!(Action::parse("move (1, -1)").unwrap(), Action::Move { to: Hex::new(1, -1) });
    }
}
