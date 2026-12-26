//! Tests of slice 21: the escape device (`escape`, the turn order, the outcome, the materials, the warning) and
//! the results of the squad units (`UnitReport`). The return to the ship is in the tests of `campaign`.

use super::*;

const FAR: Hex = Hex::new(5, 0);

/// `Game::new(1)` in which the mechs of these units have the escape device, on a plain map with all enemies far
/// away.
fn game_with_device(ids: &[u32]) -> Game {
    let mut squad = Game::basic_squad();
    for id in ids {
        squad[*id as usize - 1].upgrades = vec![Upgrade::Escape];
    }
    let mut g = Game::build(1, Planet::Rustmoor, &squad, false);
    g.test_clear_map();
    let east = [(11, 0), (11, -3), (11, -6), (11, -9), (8, 3), (5, 6)];
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip(east) {
        g.test_place(id, Hex::new(q, r));
    }
    g
}

fn leave(g: &mut Game, id: u32, action: &str) -> String {
    g.test_make_active(id);
    g.test_act(action)
}

fn fates(g: &Game) -> Vec<(u32, Fate)> {
    g.unit_reports().iter().map(|r| (r.id, r.fate)).collect()
}

#[test]
fn escape_needs_the_device_and_1_ap() {
    let mut g = game_with_device(&[2]);
    assert_eq!(active_name(&g), "Ada");
    assert!(!action_texts(&g).contains(&"escape".to_string()));
    let err = g.test_rejection("escape");
    let no_device = "the mech of Ada has no escape device (on the ship: 'research escape', then 'fit escape <unit id>')";
    assert!(err.contains(no_device), "{err}");
    g.test_make_active(2);
    assert!(action_texts(&g).contains(&"escape".to_string()));
    g.test_set_ap(2, 0);
    assert!(!action_texts(&g).contains(&"escape".to_string()));
    let err = g.test_rejection("escape");
    assert!(err.contains("Brask has 0 AP, an escape needs 1"), "{err}");
    assert!(g.unit_reports().is_empty() && g.escaped().is_empty());
    assert!(Action::parse("escape 1").unwrap_err().contains("escape takes no arguments"));
    assert_eq!(Action::parse("escape").unwrap().to_string(), "escape");
}

#[test]
fn an_enemy_cannot_escape() {
    let mut g = game_with_device(&[1]);
    let ada = g.test_entity(1);
    g.turn_pilot(ada);
    g.test_make_active(1);
    assert!(g.test_rejection("escape").contains("Turned Ada cannot escape"));
    assert!(!g.legal_actions_raw().contains(&Action::Escape));
}

#[test]
fn escape_removes_the_unit_from_any_hex_and_the_next_unit_gets_its_turn() {
    let mut g = game_with_device(&[1]);
    g.test_place(1, FAR);
    assert!(!g.is_landing(FAR));
    let info = info_for(&g, "escape");
    assert_eq!(info.ap_cost, 1);
    let effect = "Ada leaves the map; the device is used; an escape carries no materials";
    assert!(info.description.starts_with(effect), "{}", info.description);
    let cost = "the device is used; an escape carries no materials and does not count for VICTORY";
    assert_eq!(info.warning.as_deref(), Some(cost));

    // The same turn order as after an extraction from the same place in the order.
    let mut other = game_with_device(&[1]);
    other.test_act("extract");
    let msg = g.test_act("escape");
    assert!(msg.starts_with("Ada escapes from (5, 0) and leaves the planet. The escape device of Ada is used."), "{msg}");
    assert_eq!(active_name(&g), active_name(&other));
    assert_eq!((active_name(&g), g.active_ap()), ("Cog", other.active_ap()));
    assert!(g.entity_by_id(1).is_none() && g.unit_at(FAR).is_none());
    assert_eq!((g.outcome(), g.escaped_ids(), g.extracted_ids()), (None, vec![1], vec![]));
    assert_eq!(g.snapshot()["escaped"], serde_json::json!([1]));
    assert!(g.render_text().contains(" | extracted: none | escaped: Ada\n"), "{}", g.render_text());
}

#[test]
fn all_units_escape_is_a_retreat_without_materials() {
    for apex_dead in [false, true] {
        let mut g = game_with_device(&[1, 2, 3]);
        g.test_damage(4, 99);
        if apex_dead {
            kill_apex(&mut g);
        }
        for id in [1, 2, 3] {
            leave(&mut g, id, "escape");
        }
        assert_eq!(g.outcome(), Some(Outcome::Retreat), "apex dead: {apex_dead}");
        assert!(!g.carries_materials());
        assert_eq!(g.apex_destroyed(), apex_dead);
        assert_eq!(fates(&g), [(1, Fate::Escaped), (2, Fate::Escaped), (3, Fate::Escaped)]);
        let reason = g.outcome_reason();
        let state = if apex_dead { "destroyed" } else { "alive" };
        let start = format!("3 squad units escaped, no unit extracted, and the Brassback is {state}.");
        assert!(reason.starts_with(&start), "{reason}");
        for part in ["An escape does not count for VICTORY.", "Materials lost: minerals 0, bio material 1, "] {
            assert!(reason.contains(part), "{part}: {reason}");
        }
    }
}

#[test]
fn one_extraction_and_one_escape_with_a_dead_apex_is_a_victory() {
    let mut g = game_with_device(&[3]);
    kill_apex(&mut g);
    g.test_damage(2, 99);
    leave(&mut g, 3, "escape");
    leave(&mut g, 1, "extract");
    assert_eq!(g.outcome(), Some(Outcome::Victory));
    assert!(g.carries_materials());
    assert_eq!(fates(&g), [(1, Fate::Extracted), (2, Fate::Dead), (3, Fate::Escaped)]);
    let reason = g.outcome_reason();
    assert!(reason.contains("1 squad unit extracted. 1 squad unit escaped (an escape does not count for VICTORY)."), "{reason}");
}

#[test]
fn one_escape_and_two_dead_units_is_a_retreat() {
    let mut g = game_with_device(&[1]);
    g.test_damage(2, 99);
    g.test_damage(3, 99);
    g.test_act("escape");
    assert_eq!(g.outcome(), Some(Outcome::Retreat));
    assert!(g.outcome_reason().starts_with("1 squad unit escaped, no unit extracted,"), "{}", g.outcome_reason());
}

#[test]
fn the_blight_warning_names_the_escape_only_with_the_device() {
    for (ids, end) in [(&[][..], None), (&[1][..], Some("; it has the escape device: use 'escape' (1 AP) before round 2"))] {
        let mut g = game_with_device(ids);
        g.test_place(1, FAR);
        // Mutation 16: Ada turns at the start of its next turn.
        g.test_set_kills(1, 8);
        let lines = g.blight_warning_lines();
        assert_eq!(lines.len(), 1, "{lines:?}");
        match end {
            Some(end) => assert!(lines[0].ends_with(end), "{lines:?}"),
            None => assert!(!lines[0].contains("escape"), "{lines:?}"),
        }
        // At 0 AP no turn is left before Ada turns.
        g.test_set_ap(1, 0);
        let late = g.blight_warning_lines()[0].ends_with("; it has the escape device, but no turn is left for 'escape'");
        assert_eq!(late, end.is_some());
    }
}

#[test]
fn the_unit_report_has_the_values_at_the_moment_the_unit_leaves() {
    let mut g = game_with_device(&[1]);
    g.test_set_blight(3);
    g.test_set_kills(1, 1);
    // Healing does not lower the damage taken.
    g.test_damage(1, 4);
    g.test_set_hp(1, 10);
    g.test_damage(1, 3);
    // Damage over the HP counts only the HP that the unit had.
    g.test_damage(2, 99);
    g.test_set_kills(3, 6);
    let cog = g.test_entity(3);
    g.turn_pilot(cog);
    // The turned pilot is an enemy: this damage does not count, and its fate stays.
    g.test_damage(3, 99);
    g.test_act("escape");
    let report = |id, name: &str, fate, damage_taken, mutation, kills| UnitReport {
        id,
        name: name.to_string(),
        fate,
        round: 1,
        damage_taken,
        mutation,
        mutation_level: mutation::level_for(mutation),
        kills,
        pods: 0,
    };
    let reports = g.unit_reports();
    assert_eq!(
        reports,
        [
            report(1, "Ada", Fate::Escaped, 7, 5, 1),
            report(2, "Brask", Fate::Dead, 10, 3, 0),
            report(3, "Cog", Fate::Turned, 0, 15, 6),
        ]
    );
    assert_eq!([0, 1, 2].map(|i| reports[i].mutation_level), [1, 1, 3]);
    assert_eq!(
        reports[0].to_string(),
        "Ada [1]: escaped in round 1 | damage taken 7 | mutation 5 (level 1) | kills 1 | pods 0"
    );
}
