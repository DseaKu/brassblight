//! Tests of slice 10: the complete mutation, turned pilots, the discard range. The start of the apex
//! hunt out of sight is in `apex_tests`.

use super::*;

fn hp(g: &Game, id: u32) -> u32 {
    g.vitals(g.test_entity(id)).hp
}

/// The mutation of Cog is 15 (blight 13 and 1 kill), then Ada ends her turn: Cog turns and acts. Then
/// Brask is active.
fn turn_cog(g: &mut Game) {
    g.test_set_blight(TURN_LIMIT - KILL_MUTATION);
    g.test_set_kills(3, 1);
    g.test_act("end_turn");
    assert!(g.is_turned(g.test_entity(3)), "{:?}", g.test_event_texts());
}

fn unit_json(g: &Game, id: u32) -> Option<serde_json::Value> {
    g.snapshot()["units"].as_array().unwrap().iter().find(|u| u["id"] == id).cloned()
}

fn has_event(g: &Game, text: &str) -> bool {
    g.test_event_texts().contains(&text)
}

// ----- The discard range -----

/// Ada (active) at (0, 0) and an awake Blightling f in sight of Brask, `distance` hexes from Ada.
fn awake_enemy_at_distance(distance: i32) -> Game {
    let mut g = open_game();
    g.test_place(2, Hex::new(-4, 0));
    g.test_place(9, Hex::new(-distance, 0));
    g.test_wake(9);
    g.test_make_active(1);
    assert!(g.awake_enemy_in_sight());
    g.test_set_hand(1, &[Card::Aim, Card::Jab]);
    g
}

#[test]
fn a_unit_discards_only_with_an_awake_enemy_within_6_hexes() {
    assert_eq!(DISCARD_RANGE, 6);
    let mut g = awake_enemy_at_distance(7);
    assert_eq!(g.hand_fate(3), HandFate::KeepNoEnemy);
    assert!(g.action_notes().is_empty(), "{:?}", g.action_notes());
    g.test_act("end_turn");
    assert_eq!(g.test_deck(1).hand, [Card::Aim, Card::Jab]);
    assert!(has_event(&g, "Ada keeps the unplayed hand (no awake enemy in sight within 6 hexes): aim, jab."));

    let mut g = awake_enemy_at_distance(6);
    assert_eq!(g.hand_fate(3), HandFate::Discard);
    let why = "(Blightling f [9] is awake, 6 hexes away): aim, jab";
    assert!(g.action_notes()[0].starts_with(&format!("HAND NOTE: at end of turn these cards would be discarded {why}")));
    g.test_act("end_turn");
    assert!(g.test_deck(1).hand.is_empty());
    assert!(has_event(&g, &format!("Ada discards the unplayed hand {why}.")));
}

#[test]
fn a_discard_names_the_nearest_awake_enemy_in_sight() {
    let why = |g: &Game| {
        let mut g = g.test_clone();
        let note = g.action_notes()[0].clone();
        let note = note.strip_prefix("HAND NOTE: at end of turn these cards would be discarded ").unwrap().to_string();
        g.test_act("end_turn");
        let event = g.test_event_texts().into_iter().find_map(|t| t.strip_prefix("Ada discards the unplayed hand "));
        let part = |t: &str| t.split_once("): ").unwrap().0.to_string() + ")";
        assert_eq!(part(event.unwrap()), part(&note), "the note and the event name the same enemy");
        part(&note)
    };
    let mut g = awake_enemy_at_distance(6);
    assert_eq!(why(&g), "(Blightling f [9] is awake, 6 hexes away)");
    // A nearer dormant enemy does not count, a nearer awake one does.
    g.test_place(5, Hex::new(5, -5));
    assert!(g.is_dormant(g.test_entity(5)) && g.in_sight(g.test_entity(5)));
    assert_eq!(why(&g), "(Blightling f [9] is awake, 6 hexes away)");
    g.test_wake(5);
    assert_eq!(why(&g), "(Blightling b [5] is awake, 5 hexes away)");
    // The same distance: the lowest id.
    g.test_place(4, Hex::new(5, -4));
    g.test_wake(4);
    assert_eq!(why(&g), "(Blightling a [4] is awake, 5 hexes away)");
    // An awake enemy next to Ada.
    g.test_place(6, Hex::new(0, -1));
    g.test_wake(6);
    assert_eq!(why(&g), "(Blightling c [6] is awake, 1 hex away)");

    // An awake enemy behind a rock, out of sight, is nearer than the one in sight.
    let mut g = awake_enemy_at_distance(6);
    g.test_place(4, Hex::new(5, 0));
    g.test_wake(4);
    for h in [Hex::new(2, 0), Hex::new(4, 0), Hex::new(4, 1), Hex::new(5, -1)] {
        g.test_set_terrain(h, Terrain::Rock);
    }
    assert!(!g.in_sight(g.test_entity(4)) && !g.is_dormant(g.test_entity(4)));
    assert_eq!(why(&g), "(Blightling f [9] is awake, 6 hexes away)");
}

#[test]
fn an_enemy_that_comes_near_during_the_turn_keeps_the_hand_below_2_ap() {
    let mut g = awake_enemy_at_distance(7);
    g.test_act("move -1 0");
    // 6 hexes now, but 7 at the turn start: discard at 2 AP or more, keep below.
    assert_eq!((g.hand_fate(2), g.hand_fate(1)), (HandFate::Discard, HandFate::KeepNewSight));
    g.test_set_ap(1, 1);
    let keeps = "Ending the turn now keeps the hand (no awake enemy in sight was within 6 hexes at the start of the turn).";
    assert!(g.action_notes().iter().any(|n| n.ends_with(keeps)), "{:?}", g.action_notes());
    g.test_act("end_turn");
    assert_eq!(g.test_deck(1).hand, [Card::Aim, Card::Jab]);
}

#[test]
fn a_unit_that_salvages_far_from_awake_enemies_keeps_the_new_cards() {
    let mut g = awake_enemy_at_distance(7);
    g.wrecks = vec![Wreck { pos: ORIGIN, content: Card::Harpoon, salvaged: false }];
    g.test_act("salvage");
    assert_eq!(g.test_deck(1).discard.iter().filter(|c| **c != Card::Harpoon).count(), 2, "the old hand is discarded");
    g.test_act("end_turn");
    assert_eq!(g.test_deck(1).hand, [Card::Harpoon, Card::Harpoon]);
}

// ----- Unstable, then turned -----

#[test]
fn an_unstable_unit_loses_no_hp() {
    for blight in MUTATION_LIMIT..TURN_LIMIT {
        let mut g = open_game();
        g.test_set_blight(blight);
        for _ in 0..3 {
            g.test_act("end_turn");
        }
        assert_eq!((active_name(&g), g.round()), ("Ada", 2));
        assert_eq!([1, 2, 3].map(|id| hp(&g, id)), [10, 10, 10], "blight {blight}");
        assert!((1..=3).all(|id| !g.is_turned(g.test_entity(id))));
    }
}

#[test]
fn a_unit_at_the_turn_limit_turns_at_its_turn_start_and_acts() {
    let mut g = open_game();
    g.test_set_hp(3, 7);
    g.test_set_hp(1, 9);
    let stats = |g: &Game| {
        let s = g.stats(g.test_entity(3));
        (s.max_hp, s.damage, s.range, s.speed, s.max_ap)
    };
    let before = stats(&g);
    let watch = g.batch_watch();
    // Ada has the lowest HP of the two units next to Cog, so Cog attacks her in the same turn.
    g.test_force_rolls(&[0]);
    turn_cog(&mut g);
    let cog = g.test_entity(3);
    assert!(has_event(&g, "Cog mutates completely at (0, 1) and turns into an enemy: Turned Cog [3]."));
    assert_eq!(hp(&g, 1), 9 - before.1, "{:?}", g.test_event_texts());
    assert_eq!((active_name(&g), g.round()), ("Brask", 1));
    assert_eq!((hp(&g, 3), stats(&g)), (7, before));
    assert_eq!((g.unit(cog).faction, g.label(cog), g.glyph(cog)), (Faction::Enemy, "Turned Cog [3]".to_string(), 'Z'));
    assert!(g.deck(cog).is_none() && !g.is_unaware(cog));
    assert_eq!(g.outcome(), None);
    let why = g.batch_stop_reason(&watch).unwrap();
    assert!(why.contains("Cog turned into an enemy") && !why.contains("came into sight"), "{why}");

    // The views treat it as an awake enemy.
    let text = g.render_text();
    let line = text.lines().find(|l| l.starts_with("  [3] ")).unwrap();
    assert!(line.contains("Turned Cog") && line.contains("map 'Z'") && line.ends_with("  hunting, turned"), "{line}");
    assert!(text.contains("1 in sight, 6 out of sight"), "{text}");
    assert!(threat_line(&text, "Turned Cog [3]").contains("will attack Ada [1]"));
    let json = unit_json(&g, 3).unwrap();
    assert_eq!((&json["name"], &json["faction"]), (&"Turned Cog".into(), &"enemy".into()));
    assert_eq!(json["statuses"], serde_json::json!(["hunting", "turned"]));
    assert_eq!(json["mutations"], serde_json::json!([]));
    assert!(["cards", "mutation", "mutation_level", "mutation_offer"].iter().all(|k| json[*k].is_null()), "{json}");
    assert!(action_texts(&g).contains(&"attack 3".to_string()), "{:?}", action_texts(&g));
    // A clone (used by tests) is the same game.
    assert_eq!(g.test_clone().snapshot(), g.snapshot());
}

#[test]
fn a_kill_to_the_turn_limit_turns_the_unit_only_at_its_next_turn() {
    let mut g = open_game();
    g.test_set_blight(TURN_LIMIT - KILL_MUTATION);
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hp(4, 1);
    g.test_force_rolls(&[0]);
    g.test_act("attack 4");
    let text = "Ada gets +2 mutation for the kill: mutation 15 (limit 15: Ada turns into an enemy at the start of its next \
                turn).";
    assert!(has_event(&g, text), "{:?}", g.test_event_texts());
    let ada = g.test_entity(1);
    assert_eq!((active_name(&g), g.active_ap(), g.mutation(ada)), ("Ada", Some((1, 3)), Some(15)));
    assert!(!g.is_turned(ada) && action_texts(&g).contains(&"extract".to_string()));
    // It can also extract in this turn.
    let mut other = g.test_clone();
    other.test_act("extract");
    assert_eq!(other.extracted(), ["Ada"]);

    g.test_act("end_turn");
    g.test_act("end_turn");
    assert!(!g.is_turned(ada) && g.round() == 1);
    g.test_act("end_turn");
    assert!(g.is_turned(ada) && g.round() == 2);
}

#[test]
fn a_unit_without_kills_turns_at_blight_15() {
    let mut g = open_game();
    g.round = 19;
    g.test_set_blight(14);
    // Ada is alone and far away, so she does not reach the others in her turn.
    g.test_place(1, Hex::new(-12, 0));
    g.test_act("end_turn");
    g.test_act("end_turn");
    assert!((1..=3).all(|id| !g.is_turned(g.test_entity(id))));
    g.test_act("end_turn");
    assert_eq!((g.round(), g.blight()), (20, (15, 15)));
    let texts = g.test_event_texts();
    for name in ["Ada", "Cog", "Brask"] {
        assert!(texts.iter().any(|t| t.starts_with(&format!("{name} mutates completely at "))), "{name}: {texts:?}");
    }
}

#[test]
fn a_turned_pilot_keeps_its_bonuses_but_does_not_regrow() {
    let mut g = open_game();
    let cog = g.test_entity(3);
    g.world.get_mut::<Mutation>(cog).unwrap().bonuses = vec![Bonus::Regrow, Bonus::Plates, Bonus::Heart];
    g.world.get_mut::<Stats>(cog).unwrap().max_ap = 4;
    g.test_set_hp(3, 5);
    g.test_set_hp(1, 9);
    g.test_force_rolls(&[99, 99]);
    turn_cog(&mut g);
    assert_eq!(hp(&g, 3), 5);
    let shown = "      bonuses: regrow, plates, heart";
    assert!(g.render_text().lines().any(|l| l == shown), "{}", g.render_text());
    assert_eq!(unit_json(&g, 3).unwrap()["mutations"], serde_json::json!(["regrow", "plates", "heart"]));
    // 4 AP: two attacks in one turn, and THREATS says so.
    assert_eq!(g.test_event_texts().iter().filter(|t| t.starts_with("Turned Cog attacks ")).count(), 2);
    let threat = threat_line(&g.render_text(), "Turned Cog [3]");
    assert!(threat.contains("; it can attack 2 times (4 AP)"), "{threat}");
    // Scale Plates work against the squad.
    assert_eq!(g.damage_on(g.test_entity(1), cog, 3), 2);
}

#[test]
fn the_kill_of_a_turned_pilot_is_a_normal_kill() {
    let mut g = open_game();
    g.test_force_rolls(&[99]);
    turn_cog(&mut g);
    g.test_make_active(1);
    g.test_set_blight(0);
    g.test_set_hp(3, 1);
    g.test_force_rolls(&[0]);
    g.test_act("attack 3");
    assert!(g.entity_by_id(3).is_none());
    assert!(has_event(&g, "Turned Cog is destroyed."));
    assert_eq!((g.kills(), g.mutation(g.test_entity(1)), g.mutation(g.test_entity(2))), (1, Some(2), Some(0)));
    assert_eq!(g.outcome(), None);
}

#[test]
fn a_turned_pilot_does_not_count_for_the_result() {
    // All units turn: a defeat.
    let mut g = open_game();
    g.test_set_blight(TURN_LIMIT);
    g.test_act("end_turn");
    assert_eq!(g.outcome(), Some(Outcome::Defeat));
    assert_eq!(
        *g.test_event_texts().last().unwrap(),
        "DEFEAT: all squad units are destroyed or turned. Materials lost: minerals 0, bio material 0, apex parts 0."
    );
    // The views still work after the game is over.
    assert!(g.render_text().starts_with("GAME OVER: DEFEAT"));
    assert_eq!(g.snapshot()["outcome"], "defeat");
    assert!(g.legal_actions().is_empty());
    // One unit extracted before: a retreat, or a victory after the apex kill.
    for (apex_dead, outcome) in [(false, Outcome::Retreat), (true, Outcome::Victory)] {
        let mut g = open_game();
        if apex_dead {
            kill_apex(&mut g);
        }
        g.test_set_blight(TURN_LIMIT);
        g.test_act("extract");
        assert_eq!(g.outcome(), Some(outcome), "{:?}", g.test_event_texts());
        assert_eq!(g.extracted(), ["Ada"]);
    }
}

#[test]
fn a_turned_pilot_out_of_sight_is_hidden() {
    let mut g = open_game();
    g.test_place(3, Hex::new(-12, 12));
    turn_cog(&mut g);
    // The change is always logged, with the hex. Its turn is not.
    let texts = g.test_event_texts();
    assert_eq!(texts.iter().filter(|t| t.contains("Turned Cog")).count(), 1, "{texts:?}");
    assert!(has_event(&g, "Cog mutates completely at (-12, 12) and turns into an enemy: Turned Cog [3]."));
    let cog = g.test_entity(3);
    assert!(!g.in_sight(cog), "the squad has no sight from it");
    assert!(g.pos(cog) != Hex::new(-12, 12), "it hunts");
    let text = g.render_text();
    assert!(!text.contains("Turned Cog"), "{text}");
    assert!(lines_with(&g, "  [3] ").is_empty());
    assert!(lines_with(&g, "  r=").iter().all(|l| !l.contains('Z')), "{text}");
    assert!(unit_json(&g, 3).is_none() && !g.snapshot().to_string().contains("Turned"));
    assert_eq!(g.snapshot()["hidden_enemies"], 7);
}

#[test]
fn same_seed_and_actions_give_the_same_game_with_turned_pilots() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        while g.outcome().is_none() {
            g.test_act("end_turn");
        }
        g
    };
    for seed in 1..=5 {
        let (a, b) = (run(seed), run(seed));
        assert_eq!(a.events(), b.events(), "seed {seed}");
        assert_eq!(a.snapshot(), b.snapshot(), "seed {seed}");
        assert_eq!(a.render_text(), b.render_text(), "seed {seed}");
        assert!(a.test_event_texts().iter().any(|t| t.contains(" mutates completely at ")), "seed {seed}");
    }
}
