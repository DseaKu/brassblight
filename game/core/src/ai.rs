//! Enemy AI. The choice of action is deterministic: no randomness, fixed tie-breaks. Enemy
//! attacks use the same hit chance (`Game::hit_chance`) and the same seeded roll as squad attacks,
//! so a squad unit that played Brace gets `brace -20` against them. Enemies have no deck, so they
//! never play cards, and only squad units can mine, so they never mine.
//!
//! On its turn an enemy repeats these rules, one action at a time:
//! 1. AP >= 2 (an attack): plan the attack (`plan_attack`). The candidate attack hexes are the
//!    enemy's own hex (0 steps) and, only with AP >= 3 (a move plus an attack), each neighbour
//!    (1 step) that is on the map, passable, not occupied by a living unit and not a climb (a
//!    ridge while the enemy is not on a ridge; moves along or down a ridge are allowed). For every
//!    candidate hex and every squad unit within the enemy's range of that hex (hex distance <=
//!    range; 1 = adjacent for a Blightling, 3 for a Spitter), the key is: highest hit chance
//!    from that hex (cover, flank, height, distance, brace all count), then lowest HP, then fewer
//!    steps, then lowest id, then lowest hex. The smallest key wins. The hit chance compared is the
//!    final, clamped one that the roll uses, so two units at 95% are a tie. So the enemy steps only
//!    for a higher hit chance, or for the same chance on a lower-HP unit; on a full tie it stays,
//!    and a lower id alone never makes it step. If the plan has a step, the enemy moves there (the
//!    next action then attacks the planned unit from the new hex with the 2 AP left); otherwise it
//!    attacks the planned unit.
//! 2. Otherwise (no plan), AP >= 1: take one step along a BFS shortest path, through passable
//!    unoccupied hexes (ridges included), toward the nearest hex next to any squad unit. A step
//!    from low ground onto a ridge is a climb: with AP >= 2 the enemy climbs, with less AP it ends
//!    the turn (the climb waits for its next turn). Steps along or down a ridge are normal moves.
//! 3. Otherwise (no AP left, or no step possible): end the turn.
//!
//! Enemies take a 1-hex step along or down a ridge when it gives a better attack, but they never
//! climb for one; otherwise they climb only when a ridge lies on their path. Pathing always aims
//! for a hex next to a squad unit, whatever the enemy's range. So a ranged enemy (a Spitter) keeps no
//! distance: after its attack it walks nearer with the AP left.
//!
//! The THREATS view (`Game::threats`) uses the same `plan_attack` with the enemy's full AP, so it
//! names the step (if any) and the unit that each enemy will attack. `trap_stop` runs the same rules
//! (`choose_from`) to find the steam trap that stops an enemy before its first attack. Enemies do not
//! avoid traps.

use crate::game::{Action, Game, in_reach};
use crate::hex::Hex;
use crate::map::HexMap;
use bevy_ecs::entity::Entity;
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// An enemy's planned attack: an optional 1-hex step, then an attack on `target`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct AttackPlan {
    /// The hex to step to first; `None` to attack from where the enemy stands.
    pub move_to: Option<Hex>,
    pub target: Entity,
}

/// The best attack of `me` from one of `candidates` (each a hex with its number of steps): for
/// every candidate hex `h` and every living foe `f` with `in_reach(h.distance(pos f), range)`, the
/// key is `(Reverse(hit_chance_from(me, h, f).chance), hp(f), steps, id(f), h)`, and the smallest
/// key wins. Returns the winning hex, its steps and the foe; `None` when no foe is in reach of any
/// candidate.
fn best_attack(game: &Game, me: Entity, candidates: &[(Hex, u32)]) -> Option<(Hex, u32, Entity)> {
    let faction = game.unit(me).faction;
    let range = game.stats(me).range;
    let foes: Vec<Entity> = game.living().iter().copied().filter(|e| game.unit(*e).faction != faction).collect();
    candidates
        .iter()
        .flat_map(|&(h, steps)| foes.iter().map(move |&f| (h, steps, f)))
        .filter(|&(h, _, f)| in_reach(h.distance(game.pos(f)), range))
        .min_by_key(|&(h, steps, f)| {
            (Reverse(game.hit_chance_from(me, h, f).chance), game.vitals(f).hp, steps, game.unit(f).id, h)
        })
}

/// The attack that `me` makes with `ap` action points: `None` when `ap < Action::ATTACK_AP` or no
/// foe is in reach. The candidate hexes are the current hex (0 steps) and, with
/// `ap >= ATTACK_AP + MOVE_AP`, each neighbour (1 step) that is on the map, passable, not occupied
/// by a living unit and not a climb (a ridge while `me` is not on a ridge). The choice uses the key
/// of `best_attack`: highest final (clamped) hit chance from the hex, then lowest HP, then fewer
/// steps, then lowest id, then lowest hex. So `me` steps only for a higher chance or for the same
/// chance on a lower-HP foe; a lower id alone never makes it step.
pub(crate) fn plan_attack(game: &Game, me: Entity, ap: u32) -> Option<AttackPlan> {
    plan_attack_from(game, me, game.pos(me), ap)
}

/// The hexes of all living units but `me`.
fn occupied_by_others(game: &Game, me: Entity) -> BTreeSet<Hex> {
    game.living().iter().filter(|e| **e != me).map(|e| game.pos(*e)).collect()
}

/// `plan_attack` as if `me` stands on `here`.
fn plan_attack_from(game: &Game, me: Entity, here: Hex, ap: u32) -> Option<AttackPlan> {
    if ap < Action::ATTACK_AP {
        return None;
    }
    let mut candidates = vec![(here, 0)];
    if ap >= Action::ATTACK_AP + Action::MOVE_AP {
        let map = game.map();
        let occupied = occupied_by_others(game, me);
        let on_ridge = map.is_high(here);
        candidates.extend(
            here.neighbors()
                .into_iter()
                .filter(|n| map.is_passable(*n) && !occupied.contains(n) && (on_ridge || !map.is_high(*n)))
                .map(|n| (n, 1)),
        );
    }
    let (h, steps, target) = best_attack(game, me, &candidates)?;
    Some(AttackPlan { move_to: (steps > 0).then_some(h), target })
}

/// The unit that `me` attacks from where it stands when it has the AP for an attack: the best foe
/// by the key of `plan_attack` (highest final clamped hit chance, then lowest HP, then lowest id),
/// with the current hex as the only candidate. `None` when no foe is in range. AP does not matter
/// here. The game itself uses `plan_attack`; tests use this to check the target from a fixed hex.
#[cfg(test)]
pub(crate) fn attack_target(game: &Game, me: Entity) -> Option<Entity> {
    best_attack(game, me, &[(game.pos(me), 0)]).map(|(_, _, f)| f)
}

/// The next action for the active unit (an enemy). It is always a legal action.
pub(crate) fn choose_action(game: &Game) -> Action {
    let me = game.active_unit();
    choose_from(game, me, game.pos(me), game.vitals(me).ap)
}

/// Where a steam trap stops the hunting enemy `me` on its next turn, with full AP and when no unit moves
/// first: the hex of its last step and the hex of the trap. `None` when it attacks before it triggers a
/// trap, and when it triggers no trap.
pub(crate) fn trap_stop(game: &Game, me: Entity) -> Option<(Hex, Hex)> {
    let (mut here, mut ap) = (game.pos(me), game.stats(me).max_ap);
    loop {
        let action = choose_from(game, me, here, ap);
        let (Action::Move { to } | Action::Climb { to }) = action else {
            return None;
        };
        (here, ap) = (to, ap - action.ap_cost());
        if let Some(trap) = game.trap_near(here) {
            return Some((here, trap));
        }
    }
}

/// The action that enemy `me` does next when it stands on `here` with `ap` AP.
fn choose_from(game: &Game, me: Entity, here: Hex, ap: u32) -> Action {
    let faction = game.unit(me).faction;
    let foes: Vec<Entity> = game.living().iter().copied().filter(|e| game.unit(*e).faction != faction).collect();

    if let Some(plan) = plan_attack_from(game, me, here, ap) {
        return match plan.move_to {
            Some(to) => Action::Move { to },
            None => Action::Attack { target: game.unit(plan.target).id },
        };
    }

    if ap >= Action::MOVE_AP {
        let occupied = occupied_by_others(game, me);
        let foe_hexes: Vec<Hex> = foes.iter().map(|e| game.pos(*e)).collect();
        if let Some(step) = first_step_toward(game.map(), here, &occupied, &foe_hexes) {
            let climb = game.map().is_high(step) && !game.map().is_high(here);
            return match (climb, ap >= Action::CLIMB_AP) {
                (false, _) => Action::Move { to: step },
                (true, true) => Action::Climb { to: step },
                (true, false) => Action::EndTurn,
            };
        }
    }

    Action::EndTurn
}

/// The first step of a BFS shortest path from `start`, through passable hexes not in `occupied`,
/// to the nearest hex next to one of `targets`. Equally near goal hexes: the lowest `Hex` wins.
/// `None` if `start` is already next to a target or no such hex can be reached.
pub(crate) fn first_step_toward(map: &HexMap, start: Hex, occupied: &BTreeSet<Hex>, targets: &[Hex]) -> Option<Hex> {
    let is_goal = |h: Hex| targets.iter().any(|t| t.distance(h) == 1);
    if is_goal(start) {
        return None;
    }
    let reached = map.bfs(start, |h| map.is_passable(h) && !occupied.contains(&h));
    let (goal, _) = reached
        .iter()
        .filter(|(h, _)| is_goal(**h))
        .min_by_key(|(h, (steps, _))| (*steps, **h))?;
    // Walk back from the goal to the hex right after `start`.
    let mut step = *goal;
    loop {
        let (_, from) = reached[&step];
        if from == start {
            return Some(step);
        }
        step = from;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::{AIM_BONUS, Card};
    use crate::game::{BASE_HIT, FLANK_BONUS, Faction, HEIGHT_BONUS, MAX_HIT};
    use crate::map::Terrain;
    use crate::rng::Rng;

    fn open_map(radius: i32) -> HexMap {
        let mut map = HexMap::generate(radius, crate::Planet::Rustmoor.terrain(), &mut Rng::new(1));
        for (h, _) in map.clone().iter() {
            map.set(h, Terrain::Plain);
        }
        map
    }

    fn nearest_squad_distance(g: &Game, e: Entity) -> i32 {
        let here = g.pos(e);
        g.living()
            .iter()
            .filter(|s| g.unit(**s).faction == Faction::Squad)
            .map(|s| g.pos(*s).distance(here))
            .min()
            .expect("a squad unit")
    }

    #[test]
    fn enemy_ai_moves_toward_squad() {
        let mut g = Game::test_without_spitters(1);
        // An open map, so a path surely exists.
        g.test_clear_map();
        let b = g.test_entity(5);
        // Far away, so it is still dormant; it hunts once woken.
        assert_eq!(g.test_dormant_ids(), [4, 5, 6, 7, 8, 9]);
        g.test_wake(5);
        let before = nearest_squad_distance(&g, b);
        assert!(before >= 3, "Blightling b starts far away");

        // Ada and Cog end their turns; Blightling b (speed 5) acts automatically after Ada.
        g.act(&Action::EndTurn).unwrap();
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(g.test_name(g.active_unit()), "Brask");

        let after = nearest_squad_distance(&g, b);
        assert!(after < before, "distance {before} -> {after}");
        // 3 AP = 3 steps, unless it got next to a squad unit earlier.
        assert!(after == before - 3 || after == 1, "distance {before} -> {after}");
        assert_eq!(g.vitals(b).ap, 0);
        // Still out of sight: its moves are not logged.
        assert!(after > crate::vision::VISION_RANGE, "{after}");
        assert!(!g.test_event_texts().iter().any(|t| t.starts_with("Blightling b ")), "{:?}", g.test_event_texts());
    }

    #[test]
    fn enemy_ai_attacks_lowest_hp_adjacent() {
        // (1, -1) is next to Ada (0, 0) and Brask (1, 0), but not next to Cog (0, 1).
        let spot = Hex::new(1, -1);
        // Blightling a acts before Ada in round 1 and ends at (1, 1), next to Brask: it would flank
        // Brask for b. Moved far away, Ada and Brask (both on plain) have equal hit chances.
        let a_away = Hex::new(0, -5);

        // Equal hit chances, so HP decides. Lowest HP: Brask.
        let mut g = Game::new(1);
        g.test_place(4, a_away);
        g.test_place(5, spot);
        let b = g.test_entity(5);
        assert_eq!(g.hit_chance(b, g.test_entity(1)).chance, g.hit_chance(b, g.test_entity(2)).chance);
        g.test_set_hp(1, 6);
        g.test_set_hp(2, 5);
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        assert_eq!(g.vitals(g.test_entity(2)).hp, 1);
        assert_eq!(g.vitals(g.test_entity(1)).hp, 6);
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2)).describe();
        let expected =
            format!("Blightling b attacks Brask [2]: {hit}, roll 0, HIT for 4 damage. Brask HP 1/10. AP left: 1.");
        assert!(g.test_event_texts().contains(&expected.as_str()), "{:?}", g.test_event_texts());
        // It stays next to the squad with the AP left (no second attack for 1 AP).
        assert_eq!(g.pos(g.test_entity(5)), spot);
        assert!(g.test_event_texts().contains(&"Blightling b ends the turn (1 AP unused, lost)."));

        // Hit chance and HP tie: the lowest id, Ada.
        let mut g = Game::new(1);
        g.test_place(4, a_away);
        g.test_place(5, spot);
        g.test_set_hp(1, 5);
        g.test_set_hp(2, 5);
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap();
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(g.vitals(g.test_entity(1)).hp, 1);
        assert_eq!(g.vitals(g.test_entity(2)).hp, 5);
    }

    #[test]
    fn enemy_attack_uses_hit_chance() {
        // Blightling b next to Ada and Brask; a roll of 99 misses.
        let spot = Hex::new(1, -1);
        let mut g = Game::new(1);
        // Blightling a (at (1, 1) after its round-1 turn) would flank Brask: move it away.
        g.test_place(4, Hex::new(0, -5));
        g.test_place(5, spot);
        g.test_set_hp(2, 5);
        // Brask stands on scrub: cover applies to enemy attacks too. Ada stands on scrub as well,
        // so both have the same hit chance and the lower HP picks Brask.
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        g.test_set_terrain(Hex::new(0, 0), Terrain::Scrub);
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2));
        assert_eq!(hit.cover, -25);
        assert_eq!(hit.chance, g.hit_chance(g.test_entity(5), g.test_entity(1)).chance);
        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).

        let texts = g.test_event_texts();
        let expected = format!("Blightling b attacks Brask [2]: {}, roll 99, MISS. AP left: 1.", hit.describe());
        assert!(expected.contains("(base 75, cover -25"), "{expected}");
        assert!(texts.contains(&expected.as_str()), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("MISS")));
        // No damage; the attack still cost 2 AP, so 1 AP is left and lost.
        assert_eq!(g.vitals(g.test_entity(2)).hp, 5);
        assert!(texts.contains(&"Blightling b ends the turn (1 AP unused, lost)."));
    }

    #[test]
    fn enemy_attack_shows_height() {
        // Blightling b on plain next to Ada and Brask, both on a ridge (equal hit chances), so the
        // lower HP picks Brask.
        let spot = Hex::new(1, -1);
        let mut g = Game::new(1);
        // Blightling a (at (1, 1) after its round-1 turn) would flank Brask: move it away.
        g.test_place(4, Hex::new(0, -5));
        g.test_place(5, spot);
        g.test_set_hp(2, 5);
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        g.test_set_terrain(Hex::new(0, 0), Terrain::Ridge);
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2));
        assert_eq!(hit.height, -HEIGHT_BONUS);
        assert_eq!(hit.chance, g.hit_chance(g.test_entity(5), g.test_entity(1)).chance);
        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).

        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Brask [2]: ")).expect("b attacks Brask");
        assert!(attack.contains("height -15"), "{attack}");
        assert!(attack.contains("MISS"), "{attack}");
        assert_eq!(*attack, format!("Blightling b attacks Brask [2]: {}, roll 99, MISS. AP left: 1.", hit.describe()));
        assert_eq!(g.vitals(g.test_entity(2)).hp, 5);
        // b stays below the ridge: it does not seek high ground.
        assert_eq!(g.pos(g.test_entity(5)), spot);
    }

    /// The `target` id (or null) of enemy `enemy_id` in the THREATS part of the JSON state.
    fn threat_target(g: &Game, enemy_id: u32) -> serde_json::Value {
        let snap = g.snapshot();
        let threats = snap["threats"].as_array().expect("a threats array");
        let threat = threats.iter().find(|t| t["enemy"] == enemy_id).unwrap_or_else(|| panic!("no threat: {threats:?}"));
        threat["target"].clone()
    }

    /// The THREATS text line of Blightling b [5].
    fn threat_line_b(g: &Game) -> String {
        let text = g.render_text();
        let line = text.lines().find(|l| l.starts_with("  Blightling b [5] at "));
        line.unwrap_or_else(|| panic!("no THREATS line for b: {text}")).to_string()
    }

    /// Game seed 1 on a plain map with Blightling b [5] at (1, -1): next to Ada (0, 0) and
    /// Brask (1, 0), not next to Cog (0, 1). Ada is active; b acts right after Ada. Blightling a
    /// is moved far away, so it does not flank Brask for b.
    fn b_next_to_ada_and_brask() -> Game {
        let mut g = Game::test_without_spitters(1);
        g.test_clear_map();
        g.test_place(4, Hex::new(0, -5));
        g.test_place(5, Hex::new(1, -1));
        assert_eq!(g.test_name(g.active_unit()), "Ada");
        assert_eq!(g.pos(g.test_entity(1)), Hex::new(0, 0));
        assert_eq!(g.pos(g.test_entity(2)), Hex::new(1, 0));
        g
    }

    #[test]
    fn enemy_ai_prefers_best_hit_chance() {
        // Cover beats low HP: Brask has 5 HP but stands on scrub (50%); Ada is on plain (75%).
        let mut g = b_next_to_ada_and_brask();
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_hp(2, 5);
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        assert_eq!(g.hit_chance(b, ada).chance, 75);
        assert_eq!(g.hit_chance(b, brask).chance, 50);
        assert_eq!(attack_target(&g, b), Some(ada));
        assert_eq!(threat_target(&g, 5), 1);
        assert!(threat_line_b(&g).contains(": will attack Ada [1]: 75% to hit (base 75), 4 damage;"));
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        let texts = g.test_event_texts();
        let expected = "Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT for 4 damage. Ada HP 6/10. AP left: 1.";
        assert!(texts.contains(&expected), "{texts:?}");
        assert!(!texts.iter().any(|t| t.starts_with("Blightling b attacks Brask")), "{texts:?}");
        assert_eq!(g.vitals(brask).hp, 5);
        assert_eq!(g.vitals(ada).hp, 6);

        // Brace moves the attack: Ada and Brask both have 5 HP on plain. Without brace the tie goes
        // to the lowest id, Ada; after Ada braces (55%), b attacks Brask (75%) instead.
        let mut g = b_next_to_ada_and_brask();
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_hp(2, 5);
        g.test_set_hp(1, 5);
        assert_eq!(attack_target(&g, b), Some(ada));
        assert_eq!(threat_target(&g, 5), 1);
        g.test_set_hand(1, &[Card::Brace]);
        g.test_act("play brace");
        assert_eq!(g.hit_chance(b, ada).chance, 55);
        assert_eq!(g.hit_chance(b, brask).chance, 75);
        assert_eq!(attack_target(&g, b), Some(brask));
        // Before Ada's end_turn, THREATS names Brask.
        assert_eq!(threat_target(&g, 5), 2);
        assert_eq!(
            threat_line_b(&g),
            "  Blightling b [5] at (1, -1): will attack Brask [2]: 75% to hit (base 75), 4 damage; also in range: \
             Ada [1] 55% to hit (base 75, brace -20)."
        );
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        let texts = g.test_event_texts();
        let expected =
            "Blightling b attacks Brask [2]: 75% to hit (base 75), roll 0, HIT for 4 damage. Brask HP 1/10. AP left: 1.";
        assert!(texts.contains(&expected), "{texts:?}");
        assert!(!texts.iter().any(|t| t.starts_with("Blightling b attacks Ada")), "{texts:?}");
        assert_eq!(g.vitals(ada).hp, 5);
        assert_eq!(g.vitals(brask).hp, 1);

        // The flank tie is clamped: b stands on a ridge; a flanks Ada, c flanks Brask. Ada and
        // Brask on plain below b: 75 + 10 + 15 = 100 each, clamped to 95. Equal chances, so the
        // lower HP, Ada, is chosen. (Enemy attacks cannot reach two different raw totals above 95,
        // so the raw-total case is checked with a squad attacker at the end.)
        let mut g = b_next_to_ada_and_brask();
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_terrain(Hex::new(1, -1), Terrain::Ridge);
        g.test_place(4, Hex::new(-1, 0)); // next to Ada, not to Brask
        g.test_place(6, Hex::new(2, 0)); // next to Brask, not to Ada
        g.test_set_hp(1, 5);
        let (to_ada, to_brask) = (g.hit_chance(b, ada), g.hit_chance(b, brask));
        assert_eq!((to_ada.flank, to_ada.height), (FLANK_BONUS, HEIGHT_BONUS));
        assert_eq!((to_brask.flank, to_brask.height), (FLANK_BONUS, HEIGHT_BONUS));
        const { assert!(BASE_HIT + FLANK_BONUS + HEIGHT_BONUS > MAX_HIT) };
        assert_eq!((to_ada.chance, to_brask.chance), (MAX_HIT as u32, MAX_HIT as u32));
        assert_eq!(attack_target(&g, b), Some(ada));
        assert_eq!(threat_target(&g, 5), 1);
        g.test_force_rolls(&[0]);
        // Ada ends her turn; then Blightling b acts. (c, awake next to Brask, acts after Cog.)
        g.act(&Action::EndTurn).unwrap();
        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks ")).expect("b attacks");
        assert_eq!(
            *attack,
            "Blightling b attacks Ada [1]: 95% to hit (base 75, flank +10, height +15), roll 0, HIT for 4 damage. Ada \
             HP 1/10. AP left: 1."
        );
        assert_eq!(g.vitals(brask).hp, 10);

        // With Ada's HP back above Brask's, the same clamped tie goes to Brask.
        let mut g2 = b_next_to_ada_and_brask();
        g2.test_set_terrain(Hex::new(1, -1), Terrain::Ridge);
        g2.test_place(4, Hex::new(-1, 0));
        g2.test_place(6, Hex::new(2, 0));
        g2.test_set_hp(2, 5);
        assert_eq!(attack_target(&g2, g2.test_entity(5)), Some(g2.test_entity(2)));
        assert_eq!(threat_target(&g2, 5), 2);

        // The key uses the clamped chance, not the raw total. Ada (aimed, on a ridge) attacks b
        // (flanked by Brask): 75 + 20 + 15 + 10 = 120, or c (not flanked): 75 + 20 + 15 = 110. Both
        // clamp to 95, so the lower HP wins, though b's raw total is higher.
        let mut g3 = b_next_to_ada_and_brask();
        let (ada, b, c) = (g3.test_entity(1), g3.test_entity(5), g3.test_entity(6));
        g3.test_place(6, Hex::new(-1, 0)); // next to Ada only
        g3.test_set_terrain(Hex::new(0, 0), Terrain::Ridge);
        g3.test_set_hand(1, &[Card::Aim]);
        g3.test_act("play aim");
        let (to_b, to_c) = (g3.hit_chance(ada, b), g3.hit_chance(ada, c));
        assert_eq!((to_b.flank, to_c.flank), (FLANK_BONUS, 0));
        const { assert!(BASE_HIT + AIM_BONUS + HEIGHT_BONUS > MAX_HIT) };
        assert_eq!((to_b.chance, to_c.chance), (MAX_HIT as u32, MAX_HIT as u32));
        g3.test_set_hp(6, 4);
        assert_eq!(attack_target(&g3, ada), Some(c));
        g3.test_set_hp(6, 12);
        g3.test_set_hp(5, 4);
        assert_eq!(attack_target(&g3, ada), Some(b));
    }

    /// The setup of the step-then-attack tests: game seed 1 on a plain map, Blightling a [4] moved
    /// far away to (0, -5) (so it flanks no one), Blightling b [5] at `b_at`, Ada (0, 0),
    /// Brask (1, 0), Cog (0, 1), Ada active, the next roll forced to 0. Turn order: Ada,
    /// Blightling b, Cog, Blightling c (far away, dormant), Brask.
    fn step_setup(b_at: Hex) -> Game {
        let mut g = Game::test_without_spitters(1);
        g.test_clear_map();
        g.test_place(4, Hex::new(0, -5));
        g.test_place(5, b_at);
        assert_eq!(g.test_name(g.active_unit()), "Ada");
        assert_eq!(g.pos(g.test_entity(1)), Hex::new(0, 0));
        assert_eq!(g.pos(g.test_entity(2)), Hex::new(1, 0));
        assert_eq!(g.pos(g.test_entity(3)), Hex::new(0, 1));
        assert!(g.pos(g.test_entity(6)).distance(Hex::new(0, 0)) >= 4, "Blightling c is far away");
        assert_eq!(g.vitals(g.test_entity(5)).ap, 0, "b has not acted in round 1");
        g.test_force_rolls(&[0]);
        g
    }

    /// The `threats` entry of enemy `enemy_id` in the JSON state.
    fn threat_json(g: &Game, enemy_id: u32) -> serde_json::Value {
        let snap = g.snapshot();
        let threats = snap["threats"].as_array().expect("a threats array");
        threats.iter().find(|t| t["enemy"] == enemy_id).cloned().unwrap_or_else(|| panic!("no threat: {threats:?}"))
    }

    fn hex_json(h: Hex) -> serde_json::Value {
        serde_json::to_value(h).expect("hex json")
    }

    /// Ada and Cog end their turns; Blightling b acts between them. Returns b's events of that turn.
    fn run_b_turn(g: &mut Game) -> Vec<String> {
        let first = g.events().len();
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        assert_eq!(g.test_name(g.active_unit()), "Brask");
        g.events()[first..].iter().map(|e| e.text.clone()).filter(|t| t.starts_with("Blightling b ")).collect()
    }

    #[test]
    fn enemy_hit_deals_four_damage() {
        // Plain map; b at (2, -1) is next to Brask only, who has full HP. The roll is forced to 0.
        let mut g = step_setup(Hex::new(2, -1));
        let (brask, b) = (g.test_entity(2), g.test_entity(5));
        assert_eq!(g.stats(b).damage, Game::ENEMY_DAMAGE);
        assert_eq!(Game::ENEMY_DAMAGE, 4);
        assert_eq!(g.vitals(brask).hp, 10);
        assert_eq!(g.stats(brask).max_hp, 10);

        // THREATS gives the new damage before the enemy turn.
        let line = threat_line_b(&g);
        assert!(line.ends_with(", 4 damage."), "{line}");
        assert_eq!(line, "  Blightling b [5] at (2, -1): will attack Brask [2]: 75% to hit (base 75), 4 damage.");

        let texts = run_b_turn(&mut g);
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Brask [2]: ")).expect("b attacks Brask");
        assert!(attack.contains("HIT for 4 damage. Brask HP 6/10."), "{attack}");
        assert_eq!(g.vitals(brask).hp, 6);
    }

    #[test]
    fn enemy_ai_steps_to_better_target() {
        // b at (2, -1) is next to Brask only, and Brask stands on scrub (50%). One step to (1, -1)
        // puts b next to Ada on plain (75%), with 2 AP left for the attack.
        let mut g = step_setup(Hex::new(2, -1));
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        let step = Hex::new(1, -1);
        assert_eq!(g.hit_chance(b, brask).chance, 50);
        assert_eq!(g.hit_chance_from(b, step, ada).chance, 75);
        assert_eq!(g.hit_chance_from(b, step, brask).chance, 50);
        assert_eq!(g.hit_chance_from(b, Hex::new(2, 0), brask).chance, 50);
        assert_eq!(attack_target(&g, b), Some(brask));

        // With 3 AP: step, then attack Ada. With only 2 AP: attack Brask from where it stands.
        assert_eq!(plan_attack(&g, b, 3), Some(AttackPlan { move_to: Some(step), target: ada }));
        assert_eq!(plan_attack(&g, b, 2), Some(AttackPlan { move_to: None, target: brask }));
        assert_eq!(plan_attack(&g, b, 1), None);

        // Before Ada's end_turn, THREATS shows the step.
        assert_eq!(
            threat_line_b(&g),
            "  Blightling b [5] at (2, -1): will move to (1, -1), then attack Ada [1]: 75% to hit (base 75), 4 damage; \
             also in range: Brask [2] 50% to hit (base 75, cover -25)."
        );
        let threat = threat_json(&g, 5);
        assert_eq!(threat["move_to"], hex_json(step));
        assert_eq!(threat["target"], 1);

        let texts = run_b_turn(&mut g);
        assert_eq!(
            texts,
            [
                "Blightling b moves to (1, -1). AP left: 2.",
                "Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT for 4 damage. Ada HP 6/10. AP left: 0.",
                "Blightling b ends the turn (all AP used).",
            ]
        );
        // The step and the target match THREATS.
        assert_eq!(g.pos(b), step);
        assert_eq!(g.vitals(ada).hp, 6);
        assert_eq!(g.vitals(brask).hp, 10);
    }

    #[test]
    fn enemy_ai_moves_only_for_better_odds_or_lower_hp() {
        // All plain. From (2, -1) b reaches Brask (75%); from (1, -1) Ada and Brask (75% each).
        let mut g = step_setup(Hex::new(2, -1));
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        let step = Hex::new(1, -1);
        assert_eq!(g.hit_chance(b, brask).chance, 75);
        assert_eq!(g.hit_chance_from(b, step, ada).chance, 75);
        assert_eq!(g.hit_chance_from(b, step, brask).chance, 75);

        // Same chance, same HP: Ada's lower id alone does not make b step. It attacks Brask.
        assert_eq!(plan_attack(&g, b, 3), Some(AttackPlan { move_to: None, target: brask }));
        assert_eq!(threat_json(&g, 5)["move_to"], serde_json::Value::Null);
        assert_eq!(threat_json(&g, 5)["target"], 2);
        assert_eq!(threat_line_b(&g), "  Blightling b [5] at (2, -1): will attack Brask [2]: 75% to hit (base 75), 4 damage.");
        let texts = run_b_turn(&mut g);
        assert_eq!(
            texts,
            [
                "Blightling b attacks Brask [2]: 75% to hit (base 75), roll 0, HIT for 4 damage. Brask HP 6/10. AP left: \
                 1.",
                "Blightling b ends the turn (1 AP unused, lost).",
            ]
        );
        assert_eq!(g.pos(b), Hex::new(2, -1));

        // Ada has the lower HP: the same 75% on her is worth the step.
        let mut g = step_setup(Hex::new(2, -1));
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_hp(1, 5);
        assert_eq!(g.hit_chance(b, brask).chance, 75);
        assert_eq!(g.hit_chance_from(b, step, ada).chance, 75);
        assert_eq!(plan_attack(&g, b, 3), Some(AttackPlan { move_to: Some(step), target: ada }));
        assert_eq!(threat_json(&g, 5)["move_to"], hex_json(step));
        assert_eq!(threat_json(&g, 5)["target"], 1);
        assert_eq!(
            threat_line_b(&g),
            "  Blightling b [5] at (2, -1): will move to (1, -1), then attack Ada [1]: 75% to hit (base 75), 4 damage; \
             also in range: Brask [2] 75% to hit (base 75)."
        );
        let texts = run_b_turn(&mut g);
        assert_eq!(
            texts,
            [
                "Blightling b moves to (1, -1). AP left: 2.",
                "Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT for 4 damage. Ada HP 1/10. AP left: 0.",
                "Blightling b ends the turn (all AP used).",
            ]
        );
        assert_eq!(g.pos(b), step);
        assert_eq!(g.vitals(brask).hp, 10);
    }

    #[test]
    fn enemy_ai_never_climbs_for_an_attack() {
        // Brask on scrub (50%). (1, -1) is a ridge: from there Ada would be 90%, but b stands on
        // plain, so the step would be a climb. b attacks Brask from where it stands.
        let mut g = step_setup(Hex::new(2, -1));
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        g.test_set_terrain(Hex::new(1, -1), Terrain::Ridge);
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        assert_eq!(g.hit_chance(b, brask).chance, 50);
        assert_eq!(g.hit_chance_from(b, Hex::new(1, -1), ada).describe(), "90% to hit (base 75, height +15)");
        assert_eq!(g.hit_chance_from(b, Hex::new(2, 0), brask).chance, 50);

        assert_eq!(plan_attack(&g, b, 3), Some(AttackPlan { move_to: None, target: brask }));
        assert_eq!(threat_json(&g, 5)["move_to"], serde_json::Value::Null);
        assert_eq!(threat_json(&g, 5)["target"], 2);
        assert_eq!(
            threat_line_b(&g),
            "  Blightling b [5] at (2, -1): will attack Brask [2]: 50% to hit (base 75, cover -25), 4 damage."
        );
        let texts = run_b_turn(&mut g);
        assert_eq!(
            texts,
            [
                "Blightling b attacks Brask [2]: 50% to hit (base 75, cover -25), roll 0, HIT for 4 damage. Brask HP \
                 6/10. AP left: 1.",
                "Blightling b ends the turn (1 AP unused, lost).",
            ]
        );
        assert_eq!(g.pos(b), Hex::new(2, -1));
        assert_eq!(g.vitals(ada).hp, 10);
    }

    #[test]
    fn enemy_ai_steps_along_ridge_for_height() {
        // b on a ridge at (2, -2), next to no squad unit. (2, -1) is a ridge too and next to Brask:
        // a move along the ridge, then an attack with height +15 (90%). (1, -1) on plain is next
        // to Ada and Brask, at 75% each.
        let start = Hex::new(2, -2);
        let ridge_step = Hex::new(2, -1);
        let mut g = step_setup(start);
        g.test_set_terrain(start, Terrain::Ridge);
        g.test_set_terrain(ridge_step, Terrain::Ridge);
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        assert_eq!(g.hit_chance_from(b, ridge_step, brask).describe(), "90% to hit (base 75, height +15)");
        assert_eq!(g.hit_chance_from(b, Hex::new(1, -1), ada).chance, 75);
        assert_eq!(g.hit_chance_from(b, Hex::new(1, -1), brask).chance, 75);
        assert_eq!(attack_target(&g, b), None);

        // The old path would go to (1, -1), the lowest goal hex; the plan takes the ridge instead.
        let occupied: BTreeSet<Hex> = g.living().iter().map(|e| g.pos(*e)).collect();
        let foe_hexes: Vec<Hex> = (1..=3).map(|id| g.pos(g.test_entity(id))).collect();
        assert_eq!(first_step_toward(g.map(), start, &occupied, &foe_hexes), Some(Hex::new(1, -1)));
        assert_eq!(plan_attack(&g, b, 3), Some(AttackPlan { move_to: Some(ridge_step), target: brask }));

        assert_eq!(
            threat_line_b(&g),
            "  Blightling b [5] at (2, -2): will move to (2, -1), then attack Brask [2]: 90% to hit (base 75, height \
             +15), 4 damage."
        );
        let threat = threat_json(&g, 5);
        assert_eq!(threat["move_to"], hex_json(ridge_step));
        assert_eq!(threat["target"], 2);
        assert_eq!(threat["in_range"].as_array().map(Vec::len), Some(1), "{threat}");

        let texts = run_b_turn(&mut g);
        assert_eq!(
            texts,
            [
                "Blightling b moves to (2, -1). AP left: 2.",
                "Blightling b attacks Brask [2]: 90% to hit (base 75, height +15), roll 0, HIT for 4 damage. Brask HP \
                 6/10. AP left: 0.",
                "Blightling b ends the turn (all AP used).",
            ]
        );
        assert_eq!(g.pos(b), ridge_step);
        assert_eq!(g.vitals(ada).hp, 10);
    }

    /// Game seed 1 on a plain map with Blightling b [5] placed at `at` and hunting; a and c are
    /// dead, d, e and f stay far away and dormant. Turn order: Ada, Blightling b, Cog, Brask (then
    /// d, e and f, which pass).
    fn only_blightling_b_at(at: Hex) -> Game {
        let mut g = Game::test_without_spitters(1);
        g.test_damage(4, 99);
        g.test_damage(6, 99);
        g.test_clear_map();
        g.test_place(5, at);
        g.test_wake(5);
        g
    }

    #[test]
    fn enemy_ai_climbs() {
        // Blightling b surrounded by ridges: every way to the squad starts with a climb.
        let start = Hex::new(-3, 0);
        let mut g = only_blightling_b_at(start);
        for n in start.neighbors() {
            g.test_set_terrain(n, Terrain::Ridge);
        }
        let first = g.events().len();
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        let i = texts
            .iter()
            .position(|t| t.starts_with("Blightling b climbs onto the ridge at "))
            .unwrap_or_else(|| panic!("no climb: {texts:?}"));
        assert!(texts[i].ends_with(". AP left: 1."), "{}", texts[i]);
        // The last AP: one normal step (along or down the ridge), then the turn ends.
        assert!(texts[i + 1].starts_with("Blightling b moves to "), "{texts:?}");
        assert_eq!(texts[i + 2], "Blightling b ends the turn (all AP used).");
        let b = g.test_entity(5);
        assert_eq!(g.vitals(b).ap, 0);
        assert_eq!(g.pos(b).distance(start), 2);
        assert_eq!(nearest_squad_distance(&g, b), 1);
    }

    #[test]
    fn enemy_ai_waits_below_ridge_with_1_ap() {
        // A ring of ridges 3 hexes around Blightling b: after two steps on plain, 1 AP is left,
        // which is not enough to climb.
        let start = Hex::new(-5, 0);
        let mut g = only_blightling_b_at(start);
        let ring: Vec<Hex> = g.map().iter().map(|(h, _)| h).filter(|h| h.distance(start) == 3).collect();
        for h in &ring {
            g.test_set_terrain(*h, Terrain::Ridge);
        }
        let first = g.events().len();
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        // The ring hides b from the squad: its moves are not logged (fog of war), so the two steps
        // show in its position only.
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        assert!(!texts.iter().any(|t| t.starts_with("Blightling b ")), "{texts:?}");
        let b = g.test_entity(5);
        assert_eq!(g.pos(b).distance(start), 2);
        assert!(!g.map().is_high(g.pos(b)));
        assert_ne!(g.sight(g.pos(b)), crate::vision::Sight::Visible);

        // Its next turn starts with 3 AP: now it climbs.
        g.act(&Action::EndTurn).unwrap(); // Brask; round 2 starts with Ada.
        assert_eq!(g.round(), 2);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        let climb = g
            .events()
            .iter()
            .find(|e| e.round == 2 && e.text.starts_with("Blightling b climbs onto the ridge at "))
            .unwrap_or_else(|| panic!("no climb in round 2: {:?}", g.test_event_texts()));
        assert!(climb.text.ends_with(". AP left: 1."), "{}", climb.text);
        // Climb (2 AP) plus one step (1 AP): the 4-step way to a hex next to Ada is done.
        assert_eq!(nearest_squad_distance(&g, b), 1);
        assert_eq!(g.vitals(b).ap, 0);
    }

    #[test]
    fn enemy_ai_steps_then_attacks() {
        let mut g = Game::new(1);
        g.test_clear_map();
        // Two steps from Ada: (-2, 0) -> (-1, 0) is next to Ada, then 2 AP are left for an attack.
        g.test_place(5, Hex::new(-2, 0));
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap();
        g.act(&Action::EndTurn).unwrap();
        let texts = g.test_event_texts();
        let i = texts.iter().position(|t| t.starts_with("Blightling b moves to")).expect("a step");
        assert!(texts[i + 1].starts_with("Blightling b attacks Ada [1]: "), "{}", texts[i + 1]);
        assert!(texts[i + 1].contains("roll 0, HIT for 4 damage. Ada HP 6/10."), "{}", texts[i + 1]);
        assert_eq!(g.vitals(g.test_entity(1)).hp, 6);
    }

    #[test]
    fn enemy_range_one_still_walks() {
        // Blightling b at distance 2 from Ada (and 3 from Cog and Brask) on a plain map.
        let start = Hex::new(-2, 0);
        let mut g = only_blightling_b_at(start);
        let b = g.test_entity(5);
        assert_eq!(g.stats(b).range, 1);
        assert_eq!(nearest_squad_distance(&g, b), 2);
        g.test_force_rolls(&[0]);
        let first = g.events().len();
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog (Blightling b acted right after Ada).
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        let b_texts: Vec<&str> = texts.iter().copied().filter(|t| t.starts_with("Blightling b ")).collect();
        // It steps next to Ada first, then attacks from there; no attack from distance 2.
        assert!(b_texts[0].starts_with("Blightling b moves to "), "{texts:?}");
        assert!(b_texts[0].ends_with("AP left: 2."), "{texts:?}");
        assert!(b_texts[1].starts_with("Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT"), "{texts:?}");
        assert!(!b_texts[1].contains("distance"), "{texts:?}");
        assert_eq!(g.pos(b).distance(g.pos(g.test_entity(1))), 1);
    }

    #[test]
    fn first_step_on_open_map_closes_distance() {
        let map = open_map(4);
        let occupied = BTreeSet::from([Hex::new(0, 0), Hex::new(4, 0)]);
        let step = first_step_toward(&map, Hex::new(4, 0), &occupied, &[Hex::new(0, 0)]).expect("a step");
        assert_eq!(step.distance(Hex::new(0, 0)), 3);
        // Already next to the target: no step.
        assert_eq!(first_step_toward(&map, Hex::new(1, 0), &occupied, &[Hex::new(0, 0)]), None);
    }

    #[test]
    fn first_step_none_when_walled_in() {
        let mut map = open_map(4);
        let start = Hex::new(3, 0);
        for n in start.neighbors() {
            map.set(n, Terrain::Rock);
        }
        let occupied = BTreeSet::from([Hex::new(0, 0), start]);
        assert_eq!(first_step_toward(&map, start, &occupied, &[Hex::new(0, 0)]), None);
    }

    #[test]
    fn first_step_goes_around_units() {
        let map = open_map(4);
        let start = Hex::new(2, 0);
        // Target at (0, 0). Its neighbor (1, 0), straight ahead, is taken by another unit.
        let occupied = BTreeSet::from([Hex::new(0, 0), Hex::new(1, 0), start]);
        let step = first_step_toward(&map, start, &occupied, &[Hex::new(0, 0)]).expect("a step");
        // Two free neighbors of (0, 0) are 2 steps away: (0, 1) and (1, -1). The lower `Hex`,
        // (0, 1), wins; the way there is (2, 0) -> (1, 1) -> (0, 1).
        assert_eq!(step, Hex::new(1, 1));
    }
}
