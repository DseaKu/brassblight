//! Tests of slice 12: the sources of the materials, the four mech upgrades, the stop of `go` at the start
//! of the hunt and the note about an open turn at 0 AP.

use super::*;

/// `Game::new(1)` in which the mech of Ada has these upgrades, on a plain map with all enemies far away.
fn game_with(upgrades: &[Upgrade]) -> Game {
    game_on(Planet::Rustmoor, upgrades)
}

/// `game_with` on this planet.
fn game_on(planet: Planet, upgrades: &[Upgrade]) -> Game {
    let mut squad = Game::basic_squad();
    squad[0].upgrades = upgrades.to_vec();
    let mut g = Game::on_planet(1, planet, &squad);
    g.test_clear_map();
    let east = [(11, 0), (11, -3), (11, -6), (11, -9), (8, 3), (5, 6)];
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip(east) {
        g.test_place(id, Hex::new(q, r));
    }
    g
}

fn unit_json(g: &Game, id: u32) -> serde_json::Value {
    g.snapshot()["units"].as_array().unwrap().iter().find(|u| u["id"] == id).cloned().expect("a unit in sight")
}

// ----- go and the hunt -----

/// The roaming apex at (-6, 0) behind a wall of rock; Ada at (0, 0) walks along r = 0.
fn hidden_apex_behind_a_wall() -> Game {
    let mut g = game_with(&[]);
    for r in -9..=12 {
        g.test_set_terrain(Hex::new(-4, r), Terrain::Rock);
    }
    g.test_place(APEX_ID, Hex::new(-6, 0));
    let e = g.test_entity(APEX_ID);
    assert!(g.is_roaming(e) && !g.in_sight(e));
    g
}

#[test]
fn go_stops_when_a_hidden_apex_starts_to_hunt() {
    let mut g = hidden_apex_behind_a_wall();
    let first = g.events().len();
    // The second step is at distance 4 from the apex. Without the stop, Ada walks a third step.
    let msg = g.test_act("go -3 0");
    assert_eq!(
        msg,
        "Ada goes toward (-3, 0): 2 steps, now at (-2, 0), AP left: 1. Stopped: the Brassback starts hunting."
    );
    let e = g.test_entity(APEX_ID);
    assert!(!g.is_roaming(e) && !g.in_sight(e));
    for text in &g.test_event_texts()[first..] {
        assert!(!text.contains("(-6, 0)") && !text.contains("Brassback [10]"), "{text}");
    }
    assert_eq!(active_name(&g), "Ada");
}

#[test]
fn go_continues_when_a_hidden_apex_hunts_already() {
    let mut g = hidden_apex_behind_a_wall();
    g.test_wake(APEX_ID);
    let msg = g.test_act("go -3 0");
    assert_eq!(msg, "Ada goes toward (-3, 0): 3 steps, now at (-3, 0), AP left: 0. Stopped: reached (-3, 0); out of AP.");
}

#[test]
fn go_names_an_apex_in_sight_that_wakes_only_once() {
    let mut g = game_with(&[]);
    g.test_place(APEX_ID, Hex::new(-5, 0));
    assert!(g.in_sight(g.test_entity(APEX_ID)));
    let msg = g.test_act("go -3 0");
    assert!(msg.ends_with(" 1 step, now at (-1, 0), AP left: 2. Stopped: enemy woke: Brassback [10]."), "{msg}");
}

// ----- The open turn -----

#[test]
fn the_open_turn_at_0_ap_has_a_note() {
    let mut g = game_with(&[]);
    assert_eq!(g.open_turn_note(), None);
    // Outside the landing zone at the turn start, then back with the last AP.
    g.test_place(1, Hex::new(-3, 0));
    g.test_make_active(1);
    g.test_act("go 0 0");
    assert_eq!(g.active_ap(), Some((0, 3)));
    let note = g.open_turn_note().expect("a note");
    assert!(note.contains("Ada has 0 AP") && note.contains("The turn stays open for 'extract'"), "{note}");
    assert!(note.ends_with("Use 'extract' or 'end_turn'."), "{note}");
    g.test_act("end_turn");
    assert_eq!(g.open_turn_note(), None);
}

// ----- Materials -----

#[test]
fn each_source_gives_its_materials() {
    let mut g = game_with(&[]);
    assert_eq!(g.materials(), Materials::default());
    g.test_set_terrain(Hex::new(0, -1), Terrain::Rock);
    g.test_act("mine 0 -1");
    assert_eq!(g.materials(), Materials::new(1, 0, 0));
    g.wrecks = vec![Wreck { pos: ORIGIN, content: Card::Patch, salvaged: false }];
    assert!(info_for(&g, "salvage").description.ends_with("+2 squad minerals."));
    g.test_act("salvage");
    assert_eq!(g.materials(), Materials::new(3, 0, 0));
    // A Blightling, killed with a real attack.
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hp(4, 1);
    g.test_make_active(1);
    g.test_force_rolls(&[0]);
    g.test_act("attack 4");
    assert_eq!(g.materials(), Materials::new(3, 1, 0));
    let text = "The squad collects 1 bio material. Squad materials: minerals 3, bio material 1, apex parts 0.";
    assert!(g.test_event_texts().contains(&text), "{:?}", g.test_event_texts());
    g.test_damage(APEX_ID, APEX_HP);
    assert_eq!(g.materials(), Materials::new(3, 1, 2));
    let snap = g.snapshot();
    assert_eq!((&snap["minerals"], &snap["bio"], &snap["apex_parts"]), (&3.into(), &1.into(), &2.into()));
    // A turned pilot and a dead squad unit give nothing.
    let cog = g.test_entity(3);
    g.turn_pilot(cog);
    g.test_damage(3, 99);
    g.test_damage(2, 99);
    assert_eq!(g.materials(), Materials::new(3, 1, 2));
}

// ----- Upgrades -----

#[test]
fn upgrades_do_not_change_the_rest_of_the_game() {
    let mut squad = Game::basic_squad();
    squad[1].upgrades = vec![Upgrade::Plating, Upgrade::Piercer];
    for seed in 1..=5 {
        let (a, b) = (Game::new(seed), Game::with_squad(seed, &squad));
        assert_eq!(a.snapshot()["tiles"], b.snapshot()["tiles"]);
        assert_eq!(a.wrecks(), b.wrecks());
        assert_eq!(a.rng.clone().next_u64(), b.rng.clone().next_u64());
        assert_eq!(a.events(), b.events());
    }
}

#[test]
fn plating_gives_3_max_hp_to_one_mech() {
    let g = game_with(&[Upgrade::Plating]);
    for (id, hp) in [(1, 13), (2, 10), (3, 10)] {
        let e = g.test_entity(id);
        assert_eq!((g.vitals(e).hp, g.stats(e).max_hp), (hp, hp), "unit {id}");
    }
    let line = "      upgrades: plating";
    assert_eq!(g.render_text().lines().filter(|l| *l == line).count(), 1);
    assert_eq!(unit_json(&g, 1)["upgrades"], serde_json::json!(["plating"]));
    assert_eq!(unit_json(&g, 2)["upgrades"], serde_json::json!([]));
    assert!(!game_with(&[]).render_text().contains("      upgrades: "));
}

#[test]
fn lens_gives_5_to_hit_on_attack_jab_and_harpoon() {
    let mut g = game_with(&[Upgrade::Lens]);
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hand(1, &[Card::Jab, Card::Harpoon]);
    for action in ["attack 4", "play jab 4", "play harpoon 4"] {
        let info = info_for(&g, action);
        assert_eq!(info.hit_chance, Some(80), "{action}");
        assert!(info.description.contains("80% to hit (base 75, lens +5)"), "{}", info.description);
    }
    // Roll 79 hits only with the lens.
    g.test_force_rolls(&[79]);
    assert!(g.test_act("attack 4").contains("roll 79, HIT"));
    // It adds to Lens Eye, and it does not help another unit.
    let ada = g.test_entity(1);
    g.world.get_mut::<Mutation>(ada).unwrap().bonuses = vec![Bonus::Eye];
    let hit = g.hit_chance(ada, g.test_entity(4));
    assert_eq!(hit.describe(), "90% to hit (base 75, mutation +10, lens +5)");
    assert_eq!(g.hit_chance(g.test_entity(2), g.test_entity(4)).lens, 0);
}

#[test]
fn piston_gives_1_damage_to_the_basic_attack_only() {
    let mut g = game_with(&[Upgrade::Piston]);
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hand(1, &[Card::Jab]);
    g.test_force_rolls(&[0, 0]);
    assert!(g.test_act("attack 4").contains("HIT for 4 damage"));
    assert!(g.test_act("play jab 4").contains("HIT for 1 damage"));
    // It adds to the bonus claw.
    let mut g = game_with(&[Upgrade::Piston]);
    let ada = g.test_entity(1);
    let mut m = g.world.get_mut::<Mutation>(ada).unwrap();
    (m.level, m.offer) = (1, vec![Bonus::Claw]);
    g.test_act("mutate claw");
    assert_eq!(g.stats(ada).damage, 5);
}

#[test]
fn piercer_ignores_1_carapace_point() {
    // (planet, upgrades, mutation level, damage of the attack, note)
    let (rustmoor, ironreach) = (Planet::Rustmoor, Planet::Ironreach);
    let cases = [
        (rustmoor, vec![], 0, 2, " (carapace 1: damage -1)"),
        (rustmoor, vec![Upgrade::Piercer], 0, 3, ", carapace 1: no effect (piercer ignores it)"),
        (
            rustmoor,
            vec![Upgrade::Piercer],
            1,
            3,
            ", carapace 1: no effect (Ada has mutation level 1; each level ignores 1 carapace point)",
        ),
        (rustmoor, vec![Upgrade::Piercer, Upgrade::Piston], 0, 4, ", carapace 1: no effect (piercer ignores it)"),
        // The Gearhorn has carapace 3, so the mutation level and the piercer can both apply.
        (
            ironreach,
            vec![Upgrade::Piercer],
            1,
            2,
            " (carapace 3, mutation level 1 ignores 1, piercer ignores 1: damage -1)",
        ),
        (
            ironreach,
            vec![Upgrade::Piercer],
            2,
            3,
            ", carapace 3: no effect (mutation level 2 and piercer ignore it)",
        ),
        (
            ironreach,
            vec![Upgrade::Piercer],
            3,
            3,
            ", carapace 3: no effect (Ada has mutation level 3; each level ignores 1 carapace point)",
        ),
    ];
    for (planet, upgrades, level, damage, note) in cases {
        let mut g = game_on(planet, &upgrades);
        g.test_place(APEX_ID, Hex::new(-1, 0));
        g.test_set_blight(3 * level);
        let info = info_for(&g, "attack 10");
        assert!(info.description.contains(&format!(", {damage} damage{note}, ")), "{upgrades:?}: {}", info.description);
        g.test_force_rolls(&[0]);
        let msg = g.test_act("attack 10");
        assert!(msg.contains(&format!("HIT for {damage} damage{note}.")), "{upgrades:?}: {msg}");
    }
}

#[test]
fn a_turned_pilot_keeps_the_upgrades() {
    let mut g = game_with(&[Upgrade::Lens, Upgrade::Plating]);
    let ada = g.test_entity(1);
    g.turn_pilot(ada);
    assert_eq!(g.stats(ada).max_hp, 13);
    assert_eq!(g.hit_chance(ada, g.test_entity(2)).lens, LENS_HIT);
    assert_eq!(unit_json(&g, 1)["upgrades"], serde_json::json!(["lens", "plating"]));
    assert!(g.render_text().contains("\n      upgrades: lens, plating\n"));
}
