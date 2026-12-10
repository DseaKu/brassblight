//! Enemy AI. The choice of action is deterministic: no randomness, fixed tie-breaks. Enemy
//! attacks use the same hit chance (`Game::hit_chance`) and the same seeded roll as squad attacks,
//! so a squad unit that played Brace gets `brace -20` against them. Enemies have no deck, so they
//! never play cards, and only squad units can mine, so they never mine.
//!
//! On its turn an enemy repeats these rules, one action at a time:
//! 1. A squad unit within the enemy's range (hex distance <= range; every Blightling has range 1,
//!    so this means adjacent) and AP >= 2: attack the squad unit in range with the highest hit
//!    chance (cover, flank, height, distance, brace all count), tie: lowest HP, then lowest id.
//!    The hit chance compared is the final, clamped one that the roll uses, so two units at 95%
//!    are a tie.
//! 2. Otherwise, AP >= 1: take one step along a BFS shortest path, through passable unoccupied
//!    hexes (ridges included), toward the nearest hex next to any squad unit. A step from low
//!    ground onto a ridge is a climb: with AP >= 2 the enemy climbs, with less AP it ends the turn
//!    (the climb waits for its next turn). Steps along or down a ridge are normal moves.
//! 3. Otherwise (no AP left, or no step possible): end the turn.
//!
//! Enemies do not seek high ground on purpose; they climb only when a ridge lies on their path.
//! Pathing always aims for a hex next to a squad unit, whatever the enemy's range.
//!
//! The THREATS view (`Game::threats`) uses the same `attack_target`, so it names the unit that
//! each enemy will attack.

use crate::game::{Action, Game, in_reach};
use crate::hex::Hex;
use crate::map::HexMap;
use bevy_ecs::entity::Entity;
use std::cmp::Reverse;
use std::collections::BTreeSet;

/// The unit that `me` attacks when it has the AP for an attack: the living foe within
/// `in_reach(distance, range)` with the highest hit chance (`Game::hit_chance(me, foe).chance`,
/// the final clamped value; cover, flank, height, distance, brace all count), tie: lowest HP, then
/// lowest id. `None` when no foe is in range. AP does not matter here.
pub(crate) fn attack_target(game: &Game, me: Entity) -> Option<Entity> {
    let faction = game.unit(me).faction;
    let here = game.pos(me);
    let range = game.stats(me).range;
    game.living()
        .iter()
        .copied()
        .filter(|e| game.unit(*e).faction != faction && in_reach(game.pos(*e).distance(here), range))
        .min_by_key(|e| (Reverse(game.hit_chance(me, *e).chance), game.vitals(*e).hp, game.unit(*e).id))
}

/// The next action for the active unit (an enemy). It is always a legal action.
pub(crate) fn choose_action(game: &Game) -> Action {
    let me = game.active_unit();
    let faction = game.unit(me).faction;
    let here = game.pos(me);
    let ap = game.vitals(me).ap;
    let foes: Vec<Entity> = game.living().iter().copied().filter(|e| game.unit(*e).faction != faction).collect();

    if ap >= Action::ATTACK_AP
        && let Some(t) = attack_target(game, me)
    {
        return Action::Attack { target: game.unit(t).id };
    }

    if ap >= Action::MOVE_AP {
        let occupied: BTreeSet<Hex> = game.living().iter().map(|e| game.pos(*e)).collect();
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
    use crate::cards::Card;
    use crate::game::{FLANK_BONUS, Faction, HEIGHT_BONUS};
    use crate::map::Terrain;
    use crate::rng::Rng;

    fn open_map(radius: i32) -> HexMap {
        let mut map = HexMap::generate(radius, &mut Rng::new(1));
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
        let mut g = Game::new(1);
        // An open map, so a path surely exists.
        g.test_clear_map();
        let b = g.test_entity(5);
        let before = nearest_squad_distance(&g, b);
        assert!(before >= 3, "Blightling b starts far away");

        // Ada and Cog end their turns; then Blightling b (speed 4) acts automatically.
        g.act(&Action::EndTurn).unwrap();
        g.act(&Action::EndTurn).unwrap();
        assert_eq!(g.test_name(g.active_unit()), "Brask");

        let after = nearest_squad_distance(&g, b);
        assert!(after < before, "distance {before} -> {after}");
        // 3 AP = 3 steps, unless it got next to a squad unit earlier.
        assert!(after == before - 3 || after == 1, "distance {before} -> {after}");
        assert!(g.test_event_texts().iter().any(|t| t.starts_with("Blightling b moves to")));
        assert_eq!(g.vitals(b).ap, 0);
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
        g.test_set_hp(2, 4);
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
        assert_eq!(g.vitals(g.test_entity(2)).hp, 2);
        assert_eq!(g.vitals(g.test_entity(1)).hp, 6);
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2)).describe();
        let expected =
            format!("Blightling b attacks Brask [2]: {hit}, roll 0, HIT for 2 damage. Brask HP 2/10. AP left: 1.");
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
        assert_eq!(g.vitals(g.test_entity(1)).hp, 3);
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
        g.test_set_hp(2, 4);
        // Brask stands on scrub: cover applies to enemy attacks too. Ada stands on scrub as well,
        // so both have the same hit chance and the lower HP picks Brask.
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        g.test_set_terrain(Hex::new(0, 0), Terrain::Scrub);
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2));
        assert_eq!(hit.cover, -25);
        assert_eq!(hit.chance, g.hit_chance(g.test_entity(5), g.test_entity(1)).chance);
        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.

        let texts = g.test_event_texts();
        let expected = format!("Blightling b attacks Brask [2]: {}, roll 99, MISS. AP left: 1.", hit.describe());
        assert!(expected.contains("(base 75, cover -25"), "{expected}");
        assert!(texts.contains(&expected.as_str()), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("MISS")));
        // No damage; the attack still cost 2 AP, so 1 AP is left and lost.
        assert_eq!(g.vitals(g.test_entity(2)).hp, 4);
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
        g.test_set_hp(2, 4);
        g.test_set_terrain(Hex::new(1, 0), Terrain::Ridge);
        g.test_set_terrain(Hex::new(0, 0), Terrain::Ridge);
        let hit = g.hit_chance(g.test_entity(5), g.test_entity(2));
        assert_eq!(hit.height, -HEIGHT_BONUS);
        assert_eq!(hit.chance, g.hit_chance(g.test_entity(5), g.test_entity(1)).chance);
        g.test_force_rolls(&[99]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.

        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks Brask [2]: ")).expect("b attacks Brask");
        assert!(attack.contains("height -15"), "{attack}");
        assert!(attack.contains("MISS"), "{attack}");
        assert_eq!(*attack, format!("Blightling b attacks Brask [2]: {}, roll 99, MISS. AP left: 1.", hit.describe()));
        assert_eq!(g.vitals(g.test_entity(2)).hp, 4);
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
    /// Brask (1, 0), not next to Cog (0, 1). Ada is active; b acts right after Cog. Blightling a
    /// (which acts first in round 1 and ends at (1, 1), next to Brask) is moved far away, so it
    /// does not flank Brask for b.
    fn b_next_to_ada_and_brask() -> Game {
        let mut g = Game::new(1);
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
        // Cover beats low HP: Brask has 4 HP but stands on scrub (50%); Ada is on plain (75%).
        let mut g = b_next_to_ada_and_brask();
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_hp(2, 4);
        g.test_set_terrain(Hex::new(1, 0), Terrain::Scrub);
        assert_eq!(g.hit_chance(b, ada).chance, 75);
        assert_eq!(g.hit_chance(b, brask).chance, 50);
        assert_eq!(attack_target(&g, b), Some(ada));
        assert_eq!(threat_target(&g, 5), 1);
        assert!(threat_line_b(&g).contains(": will attack Ada [1]: 75% to hit (base 75), 2 damage;"));
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
        let texts = g.test_event_texts();
        let expected = "Blightling b attacks Ada [1]: 75% to hit (base 75), roll 0, HIT for 2 damage. Ada HP 8/10. AP left: 1.";
        assert!(texts.contains(&expected), "{texts:?}");
        assert!(!texts.iter().any(|t| t.starts_with("Blightling b attacks Brask")), "{texts:?}");
        assert_eq!(g.vitals(brask).hp, 4);
        assert_eq!(g.vitals(ada).hp, 8);

        // Brace moves the attack: Ada and Brask both have 4 HP on plain. Without brace the tie goes
        // to the lowest id, Ada; after Ada braces (55%), b attacks Brask (75%) instead.
        let mut g = b_next_to_ada_and_brask();
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_hp(2, 4);
        g.test_set_hp(1, 4);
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
            "  Blightling b [5] at (1, -1): will attack Brask [2]: 75% to hit (base 75), 2 damage; also in range: \
             Ada [1] 55% to hit (base 75, brace -20)."
        );
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
        let texts = g.test_event_texts();
        let expected =
            "Blightling b attacks Brask [2]: 75% to hit (base 75), roll 0, HIT for 2 damage. Brask HP 2/10. AP left: 1.";
        assert!(texts.contains(&expected), "{texts:?}");
        assert!(!texts.iter().any(|t| t.starts_with("Blightling b attacks Ada")), "{texts:?}");
        assert_eq!(g.vitals(ada).hp, 4);
        assert_eq!(g.vitals(brask).hp, 2);

        // The flank tie is clamped: b stands on a ridge; a flanks Ada, c flanks Brask. Ada on a
        // ridge too: 75 + 20 = 95. Brask on plain below b: 75 + 20 + 15 = 110, clamped to 95.
        // Equal chances, so the lower HP, Ada, is chosen, though Brask's raw total is higher.
        let mut g = b_next_to_ada_and_brask();
        let (ada, brask, b) = (g.test_entity(1), g.test_entity(2), g.test_entity(5));
        g.test_set_terrain(Hex::new(1, -1), Terrain::Ridge);
        g.test_set_terrain(Hex::new(0, 0), Terrain::Ridge);
        g.test_place(4, Hex::new(-1, 0)); // next to Ada, not to Brask
        g.test_place(6, Hex::new(2, 0)); // next to Brask, not to Ada
        g.test_set_hp(1, 4);
        let (to_ada, to_brask) = (g.hit_chance(b, ada), g.hit_chance(b, brask));
        assert_eq!((to_ada.flank, to_ada.height), (FLANK_BONUS, 0));
        assert_eq!((to_brask.flank, to_brask.height), (FLANK_BONUS, HEIGHT_BONUS));
        assert_eq!((to_ada.chance, to_brask.chance), (95, 95));
        assert_eq!(attack_target(&g, b), Some(ada));
        assert_eq!(threat_target(&g, 5), 1);
        g.test_force_rolls(&[0]);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
        let texts = g.test_event_texts();
        let attack = texts.iter().find(|t| t.starts_with("Blightling b attacks ")).expect("b attacks");
        assert_eq!(
            *attack,
            "Blightling b attacks Ada [1]: 95% to hit (base 75, flank +20), roll 0, HIT for 2 damage. Ada HP 2/10. AP \
             left: 1."
        );
        assert_eq!(g.vitals(brask).hp, 10);

        // With Ada's HP back above Brask's, the same clamped tie goes to Brask.
        let mut g2 = b_next_to_ada_and_brask();
        g2.test_set_terrain(Hex::new(1, -1), Terrain::Ridge);
        g2.test_set_terrain(Hex::new(0, 0), Terrain::Ridge);
        g2.test_place(4, Hex::new(-1, 0));
        g2.test_place(6, Hex::new(2, 0));
        g2.test_set_hp(2, 4);
        assert_eq!(attack_target(&g2, g2.test_entity(5)), Some(g2.test_entity(2)));
        assert_eq!(threat_target(&g2, 5), 2);
    }

    /// Game seed 1 on a plain map with only Blightling b [5] left of the enemies, placed at `at`.
    /// Turn order: Ada, Cog, Blightling b, Brask.
    fn only_blightling_b_at(at: Hex) -> Game {
        let mut g = Game::new(1);
        g.test_damage(4, 99);
        g.test_damage(6, 99);
        g.test_clear_map();
        g.test_place(5, at);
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
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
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
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
        let texts: Vec<&str> = g.events()[first..].iter().map(|e| e.text.as_str()).collect();
        let b_texts: Vec<&str> = texts.iter().copied().filter(|t| t.starts_with("Blightling b ")).collect();
        assert_eq!(b_texts.len(), 3, "{texts:?}");
        assert!(b_texts[0].starts_with("Blightling b moves to ") && b_texts[0].ends_with("AP left: 2."));
        assert!(b_texts[1].starts_with("Blightling b moves to ") && b_texts[1].ends_with("AP left: 1."));
        assert_eq!(b_texts[2], "Blightling b ends the turn (1 AP unused, lost).");
        let b = g.test_entity(5);
        assert_eq!(g.pos(b).distance(start), 2);

        // Its next turn starts with 3 AP: now it climbs.
        g.act(&Action::EndTurn).unwrap(); // Brask; round 2 starts with Ada.
        assert_eq!(g.round(), 2);
        g.act(&Action::EndTurn).unwrap(); // Ada
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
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
        assert!(texts[i + 1].contains("roll 0, HIT for 2 damage. Ada HP 8/10."), "{}", texts[i + 1]);
        assert_eq!(g.vitals(g.test_entity(1)).hp, 8);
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
        g.act(&Action::EndTurn).unwrap(); // Cog; then Blightling b acts.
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
