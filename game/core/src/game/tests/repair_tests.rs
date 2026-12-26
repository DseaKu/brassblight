//! Tests of slice 11: the basic action `repair`, the kill warning in the strike previews, and the
//! corrected texts of Regrowth, the bonus levels and the blight warning.

use super::*;

fn hp(g: &Game, id: u32) -> u32 {
    g.vitals(g.test_entity(id)).hp
}

fn can_repair(g: &Game) -> bool {
    let listed = action_texts(g).contains(&"repair".to_string());
    // The JSON state says the same as the action list.
    assert_eq!(g.snapshot()["repair"]["legal"], listed);
    listed
}

/// `open_game` with Ada (active) at (0, 0) and `hp` HP.
fn damaged_ada(hp: u32) -> Game {
    let mut g = open_game();
    g.test_set_hp(1, hp);
    g
}

/// `damaged_ada`, and a Blightling f in sight of the squad, `distance` hexes from Ada.
fn enemy_at_distance(distance: i32, awake: bool) -> Game {
    let mut g = damaged_ada(2);
    // Brask gives the sight.
    g.test_place(2, Hex::new(-3, 0));
    g.test_place(9, Hex::new(-distance, 0));
    if awake {
        g.test_wake(9);
    } else {
        g.test_set_dormant(9);
    }
    g.test_make_active(1);
    assert!(g.in_sight(g.test_entity(9)));
    assert_eq!(g.awake_enemy_in_sight(), awake);
    g
}

// ----- The repair action -----

#[test]
fn repair_restores_hp_and_costs_ap() {
    let mut g = damaged_ada(2);
    assert_eq!(Action::parse("repair"), Ok(Action::Repair));
    assert_eq!((Action::Repair.to_string(), Action::Repair.ap_cost()), ("repair".to_string(), REPAIR_AP));
    let info = info_for(&g, "repair");
    assert_eq!((info.ap_cost, info.hit_chance), (REPAIR_AP, None));
    assert_eq!(info.description, format!("Repair Ada [1]: restore {REPAIR_HP} HP (2 -> {}); max HP 10.", 2 + REPAIR_HP));
    let rng = g.rng.clone().next_u64();
    let msg = g.test_act("repair");
    assert_eq!(msg, format!("Ada repairs itself: +{REPAIR_HP} HP. Ada HP {}/10. AP left: {}.", 2 + REPAIR_HP, 3 - REPAIR_AP));
    assert!(g.test_event_texts().contains(&msg.as_str()), "it is logged");
    assert_eq!((hp(&g, 1), g.active_ap()), (2 + REPAIR_HP, Some((3 - REPAIR_AP, 3))));
    assert_eq!(g.rng.clone().next_u64(), rng, "no randomness");
}

#[test]
fn repair_does_not_go_above_max_hp() {
    let mut g = damaged_ada(9);
    assert_eq!(info_for(&g, "repair").description, "Repair Ada [1]: restore 1 HP (9 -> 10); max HP 10.");
    assert!(g.test_act("repair").starts_with("Ada repairs itself: +1 HP. Ada HP 10/10."));
    assert_eq!(hp(&g, 1), 10);
}

#[test]
fn repair_with_the_last_ap_ends_the_turn() {
    let mut g = damaged_ada(2);
    g.test_set_ap(1, REPAIR_AP);
    g.test_act("repair");
    assert_eq!(active_name(&g), "Cog");
}

#[test]
fn repair_is_not_legal_at_full_hp_or_with_1_ap() {
    let mut g = open_game();
    assert!(!can_repair(&g));
    assert_eq!(
        g.test_rejection("repair"),
        "'repair' is not a legal action now: Ada has full HP (10/10). Call the actions tool for the list."
    );
    let mut g = damaged_ada(2);
    assert!(can_repair(&g));
    g.test_set_ap(1, 1);
    assert!(!can_repair(&g));
    assert!(g.test_rejection("repair").contains(": Ada has 1 AP, a repair needs 2."));
    assert_eq!((hp(&g, 1), g.active_ap()), (2, Some((1, 3))), "a rejection changes nothing");
    let err = Action::parse("repair 2").unwrap_err();
    assert!(err.contains("repair takes no arguments"), "{err}");
}

#[test]
fn repair_needs_a_distance_of_7_to_an_awake_enemy_in_sight() {
    let mut g = enemy_at_distance(6, true);
    assert!(!can_repair(&g));
    let err = g.test_rejection("repair");
    assert!(err.contains("the awake enemy Blightling f [9] is too near (distance 6)"), "{err}");
    assert!(can_repair(&enemy_at_distance(7, true)));
}

#[test]
fn a_dormant_enemy_does_not_stop_a_repair() {
    let mut g = enemy_at_distance(6, false);
    assert!(can_repair(&g));
    g.test_act("repair");
    assert_eq!(hp(&g, 1), 2 + REPAIR_HP);
}

/// The notes about a missing `repair`.
fn repair_notes(g: &Game) -> Vec<String> {
    g.action_notes().into_iter().filter(|n| n.starts_with("NOTE: no repair")).collect()
}

#[test]
fn a_note_names_the_awake_enemy_that_stops_a_repair() {
    for distance in [5, 6] {
        let g = enemy_at_distance(distance, true);
        assert_eq!(repair_notes(&g), [format!("NOTE: no repair: Blightling f [9] is awake, {distance} hexes away.")]);
    }
    // The nearest awake enemy, as in the discard line.
    let mut g = enemy_at_distance(6, true);
    g.test_place(8, Hex::new(-4, 0));
    g.test_wake(8);
    g.test_make_active(1);
    assert_eq!(repair_notes(&g), ["NOTE: no repair: Blightling e [8] is awake, 4 hexes away."]);
    assert_eq!(g.discard_reason(g.test_entity(1)), " (Blightling e [8] is awake, 4 hexes away)");
}

#[test]
fn no_repair_note_without_a_repair_that_only_an_enemy_stops() {
    // The repair is legal: the enemy is far away or dormant.
    for g in [enemy_at_distance(7, true), enemy_at_distance(6, false), damaged_ada(2)] {
        assert!(can_repair(&g) && repair_notes(&g).is_empty(), "{:?}", g.action_notes());
    }
    // Full HP, or too few AP.
    let mut g = enemy_at_distance(6, true);
    g.test_set_hp(1, 10);
    assert!(repair_notes(&g).is_empty(), "{:?}", g.action_notes());
    let mut g = enemy_at_distance(6, true);
    g.test_set_ap(1, REPAIR_AP - 1);
    assert!(repair_notes(&g).is_empty(), "{:?}", g.action_notes());
    g.test_set_ap(1, REPAIR_AP);
    assert_eq!(repair_notes(&g).len(), 1);
}

/// The rule is about enemies in sight: a hidden one changes nothing, also not the text.
#[test]
fn a_hidden_awake_enemy_does_not_stop_a_repair() {
    let mut g = damaged_ada(2);
    for r in -9..=12 {
        g.test_set_terrain(Hex::new(-2, r), Terrain::Rock);
    }
    g.test_place(9, Hex::new(-5, 0));
    g.test_wake(9);
    assert!(!g.in_sight(g.test_entity(9)));
    assert!(can_repair(&g));
}

#[test]
fn enemies_and_turned_pilots_never_repair() {
    let mut g = open_game();
    // Far away from the others, below max HP and with full AP.
    g.test_place(3, Hex::new(-12, 12));
    g.test_set_hp(3, 1);
    let cog = g.test_entity(3);
    g.turn_pilot(cog);
    for id in [3, 4] {
        g.test_set_hp(id, 1);
        g.test_make_active(id);
        assert!(!g.legal_actions_raw().contains(&Action::Repair), "unit {id}");
        assert!(g.test_rejection("repair").contains(" cannot repair."), "unit {id}");
    }
}

#[test]
fn the_state_and_the_rules_explain_repair() {
    let g = open_game();
    assert_eq!(
        g.snapshot()["repair"],
        serde_json::json!({ "ap_cost": REPAIR_AP, "hp": REPAIR_HP, "enemy_range": DISCARD_RANGE, "legal": false })
    );
    let rules = lines_with(&g, "RULES: ").remove(0);
    let part = format!("repair = {REPAIR_AP} AP, squad only, on any hex: the unit restores up to {REPAIR_HP} HP to itself");
    assert!(rules.contains(&part), "{rules}");
    let legend = lines_with(&g, "Legend: ").remove(0);
    assert!(legend.contains(&format!("repair ({REPAIR_AP} AP, +{REPAIR_HP} HP ")), "{legend}");
}

#[test]
fn same_seed_and_actions_give_the_same_game_with_repair() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        for id in [1, 2, 3] {
            g.test_set_hp(id, 3);
        }
        let mut repairs = 0;
        while g.round() < 12 && g.outcome().is_none() {
            let legal = g.legal_actions_raw();
            let first = |f: fn(&Action) -> bool| legal.iter().find(|a| f(a)).cloned();
            let action = first(|a| matches!(a, Action::Repair | Action::Attack { .. }))
                .or_else(|| first(|a| matches!(a, Action::Move { .. })))
                .unwrap_or(Action::EndTurn);
            repairs += u32::from(action == Action::Repair);
            g.act(&action).unwrap();
        }
        assert!(repairs >= 3, "seed {seed}: {repairs}");
        g
    };
    for seed in 1..=5 {
        let (a, b) = (run(seed), run(seed));
        assert_eq!(a.events(), b.events(), "seed {seed}");
        assert_eq!(a.snapshot(), b.snapshot(), "seed {seed}");
    }
}

// ----- The kill warning -----

/// Ada (active) with `kills` kills at this blight, next to Blightling a with `enemy_hp` HP. The round
/// fits the blight.
fn before_a_kill(blight: u32, kills: u32, enemy_hp: u32) -> Game {
    let mut g = open_game();
    g.round = MUTATION_PER_ROUND_AFTER + blight;
    g.test_set_blight(blight);
    g.test_set_kills(1, kills);
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hp(4, enemy_hp);
    g.test_set_hand(1, &[Card::Jab, Card::Harpoon]);
    g.test_make_active(1);
    g
}

/// The part of a preview after the hit chance, without the space. Empty when there is none.
fn warning(g: &Game, action: &str) -> String {
    let text = info_for(g, action).description;
    text.split_once(").").expect("a hit chance").1.trim_start().to_string()
}

const TURNS: &str = "[a kill gives Ada mutation 15: Ada turns at the start of its next turn, before it can act]";

#[test]
fn the_kill_warning_shows_only_for_a_hit_that_can_kill() {
    // (enemy HP, warning for attack (3 damage), jab (1 damage), harpoon (4 damage))
    for (enemy_hp, shown) in
        [(1, [true, true, true]), (3, [true, false, true]), (4, [false, false, true]), (5, [false, false, false])]
    {
        let g = before_a_kill(9, 2, enemy_hp);
        for (action, shown) in ["attack 4", "play jab 4", "play harpoon 4"].into_iter().zip(shown) {
            assert_eq!(warning(&g, action), if shown { TURNS } else { "" }, "{action}, {enemy_hp} HP");
        }
    }
}

/// Scale Plates of a turned pilot take damage off, so the hit does not kill.
#[test]
fn the_kill_warning_uses_the_real_damage() {
    let mut g = before_a_kill(9, 2, 12);
    let cog = g.test_entity(3);
    g.turn_pilot(cog);
    g.test_set_hp(3, 3);
    assert_eq!(warning(&g, "attack 3"), TURNS);
    g.world.get_mut::<Mutation>(cog).unwrap().bonuses = vec![Bonus::Plates];
    assert_eq!(warning(&g, "attack 3"), "");
}

#[test]
fn the_kill_warning_names_the_mutation_after_the_kill() {
    // Below 12 after the kill: nothing. Then unstable, and Regrowth stops.
    assert_eq!(warning(&before_a_kill(9, 0, 1), "attack 4"), "");
    let mut g = before_a_kill(10, 0, 1);
    assert_eq!(warning(&g, "attack 4"), "[a kill gives Ada mutation 12: unstable]");
    let ada = g.test_entity(1);
    g.world.get_mut::<Mutation>(ada).unwrap().bonuses = vec![Bonus::Regrow];
    assert_eq!(warning(&g, "attack 4"), "[a kill gives Ada mutation 12: unstable, Regrowth stops]");
    // With mutation 12 before the kill, Regrowth is off already.
    g.test_set_kills(1, 1);
    assert!(warning(&g, "attack 4").starts_with("[a kill gives Ada mutation 14: unstable, Regrowth stays off, "));
}

#[test]
fn the_kill_warning_includes_the_blight_rise_at_the_next_round() {
    // Mutation 14 after the kill, and 15 at the next round start.
    let mut g = before_a_kill(10, 1, 1);
    assert_eq!(
        warning(&g, "attack 4"),
        "[a kill gives Ada mutation 14: unstable, the blight makes it 15 at the start of the next round, Ada turns at \
         the start of its next turn, before it can act]"
    );
    // The real game agrees.
    let ada = g.test_entity(1);
    g.test_force_rolls(&[0]);
    g.test_act("attack 4");
    assert_eq!(g.mutation(ada), Some(14));
    while !g.is_turned(ada) {
        assert_eq!(g.round(), MUTATION_PER_ROUND_AFTER + 10);
        g.test_act("end_turn");
    }
    assert_eq!(g.round(), MUTATION_PER_ROUND_AFTER + 11);

    // Before the blight rises there is no rise in the next round: mutation 14 is not a turn.
    let mut g = before_a_kill(0, 6, 1);
    g.round = MUTATION_PER_ROUND_AFTER - 1;
    assert_eq!(warning(&g, "attack 4"), "[a kill gives Ada mutation 14: unstable]");
    // The first rise comes at the end of round MUTATION_PER_ROUND_AFTER.
    g.round = MUTATION_PER_ROUND_AFTER;
    assert!(warning(&g, "attack 4").contains("the blight makes it 15"));
}

// ----- Texts -----

#[test]
fn the_regrow_text_shows_the_mutation_and_the_limit() {
    let text = |blight: u32| {
        let mut g = open_game();
        g.round = MUTATION_PER_ROUND_AFTER + blight;
        g.test_set_blight(blight);
        let ada = g.test_entity(1);
        let mut m = g.world.get_mut::<Mutation>(ada).unwrap();
        (m.level, m.offer) = (1, vec![Bonus::Regrow]);
        info_for(&g, "mutate regrow").description
    };
    let effect = "Choose the bonus Regrowth: +1 HP at the start of each turn, up to max HP; it works only below mutation 12";
    assert_eq!(text(5), format!("{effect} (Ada has mutation 5 now)."));
    assert_eq!(
        text(11),
        format!(
            "{effect} (Ada has mutation 11 now; the blight makes it 12 before the next turn of Ada, so it will not heal)."
        )
    );
    assert_eq!(
        text(12),
        "Choose the bonus Regrowth: no effect: it works only below mutation 12, and Ada has mutation 12 now."
    );
}
