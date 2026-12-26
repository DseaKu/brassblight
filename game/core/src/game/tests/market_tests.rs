//! Tests of slice 14: the mech models and the traits of the market in an expedition, and the text for the
//! number of bonuses to choose.

use super::*;

/// `Game::new(1)` with this member in place 1, on a plain map with all enemies far away.
fn game_with(model: Model, skill: Option<Trait>, upgrades: &[Upgrade]) -> Game {
    let mut squad = Game::basic_squad();
    squad[0] = SquadMember { model, skill, upgrades: upgrades.to_vec(), ..squad[0].clone() };
    let mut g = Game::build(1, Planet::Rustmoor, &squad, false);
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

#[test]
fn a_new_game_has_the_start_squad() {
    let member = |name: &str, model| SquadMember { name: name.to_string(), model, skill: None, upgrades: Vec::new() };
    let squad = [member("Ada", Model::Strider), member("Brask", Model::Bulwark), member("Cog", Model::Tinker)];
    for seed in 1..=5 {
        let (a, b) = (Game::new(seed), Game::with_squad(seed, &squad));
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.render_text(), b.render_text());
        assert_eq!(a.events(), b.events());
        assert_eq!(a.rng.clone().next_u64(), b.rng.clone().next_u64());
    }
}

#[test]
fn each_model_gives_its_stats_and_deck_in_each_place() {
    for model in Model::ALL {
        for seat in 0..3 {
            let mut squad = Game::basic_squad();
            squad[seat].model = model;
            let g = Game::with_squad(1, &squad);
            let id = seat as u32 + 1;
            let e = g.test_entity(id);
            assert_eq!((g.stats(e), g.vitals(e).hp), (model.stats(), model.stats().max_hp), "{model} in place {id}");
            assert_eq!(g.test_deck(id).all_cards(), sorted(&model.deck()), "{model} in place {id}");
            let unit = unit_json(&g, id);
            assert_eq!((&unit["mech"], &unit["trait"]), (&model.key().into(), &serde_json::Value::Null));
            let line = format!("      mech: {model} | trait: none");
            assert!(g.render_text_compact().lines().any(|l| l == line), "{line}");
        }
    }
}

#[test]
fn the_range_and_the_damage_come_from_the_mech() {
    // A strider reaches 4 hexes in each place. A ripper reaches 1 hex and does 4 damage.
    let mut g = game_with(Model::Ripper, None, &[]);
    g.test_place(4, Hex::new(-3, 0));
    assert!(!g.legal_actions_raw().contains(&Action::Attack { target: 4 }));
    g.test_place(4, Hex::new(-1, 0));
    g.test_force_rolls(&[0]);
    assert!(g.test_act("attack 4").contains("HIT for 4 damage"));
    let mut g = game_with(Model::Strider, None, &[]);
    g.test_place(4, Hex::new(-4, 0));
    assert!(g.legal_actions_raw().contains(&Action::Attack { target: 4 }));
}

#[test]
fn upgrades_add_to_the_values_of_the_model() {
    let max_hp = |model, upgrades: &[Upgrade]| {
        let g = game_with(model, None, upgrades);
        let e = g.test_entity(1);
        (g.stats(e).max_hp, g.vitals(e).hp)
    };
    assert_eq!(max_hp(Model::Rampart, &[]), (15, 15));
    assert_eq!(max_hp(Model::Rampart, &[Upgrade::Plating]), (18, 18));
    let mut g = game_with(Model::Ripper, None, &[Upgrade::Piston]);
    g.test_place(4, Hex::new(-1, 0));
    g.test_force_rolls(&[0]);
    assert!(g.test_act("attack 4").contains("HIT for 5 damage"));
}

#[test]
fn a_gunner_has_5_to_hit_on_attack_jab_and_harpoon() {
    let mut g = game_with(Model::Strider, Some(Trait::Gunner), &[Upgrade::Lens]);
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hand(1, &[Card::Jab, Card::Harpoon]);
    for action in ["attack 4", "play jab 4", "play harpoon 4"] {
        let info = info_for(&g, action);
        assert_eq!(info.hit_chance, Some(85), "{action}");
        assert!(info.description.contains("85% to hit (base 75, lens +5, gunner +5)"), "{}", info.description);
    }
    // It adds to Lens Eye too, and it does not help another unit.
    let ada = g.test_entity(1);
    g.world.get_mut::<Mutation>(ada).unwrap().bonuses = vec![Bonus::Eye];
    let hit = g.hit_chance(ada, g.test_entity(4));
    assert_eq!(hit.describe(), "95% to hit (base 75, mutation +10, lens +5, gunner +5)");
    assert_eq!(g.hit_chance(g.test_entity(2), g.test_entity(4)).gunner, 0);
    // Roll 79 hits only with the trait.
    let mut g = game_with(Model::Strider, Some(Trait::Gunner), &[]);
    g.test_place(4, Hex::new(-1, 0));
    g.test_force_rolls(&[79]);
    assert!(g.test_act("attack 4").contains("(base 75, gunner +5), roll 79, HIT"));
    assert_eq!(unit_json(&g, 1)["trait"], "gunner");
}

#[test]
fn a_veteran_has_2_more_max_hp() {
    let mut g = game_with(Model::Rampart, Some(Trait::Veteran), &[Upgrade::Plating]);
    let e = g.test_entity(1);
    assert_eq!((g.stats(e).max_hp, g.vitals(e).hp), (20, 20));
    // It adds to Thick Hide.
    let mut m = g.world.get_mut::<Mutation>(e).unwrap();
    (m.level, m.offer) = (1, vec![Bonus::Hide]);
    // A rampart is slow: another unit is active at the start.
    g.test_make_active(1);
    g.test_act("mutate hide");
    assert_eq!((g.stats(e).max_hp, g.vitals(e).hp), (24, 24));
}

#[test]
fn a_mechanic_repairs_6_hp() {
    let mut g = game_with(Model::Strider, Some(Trait::Mechanic), &[]);
    let legend = |g: &Game| g.render_text().lines().find(|l| l.starts_with("Legend: ")).unwrap().to_string();
    assert_eq!(g.snapshot()["repair"]["hp"], 6);
    assert!(legend(&g).contains("repair (2 AP, +6 HP for the active unit itself)"), "{}", legend(&g));
    g.test_set_hp(1, 2);
    assert_eq!(info_for(&g, "repair").description, "Repair Ada [1]: restore 6 HP (2 -> 8); max HP 10.");
    assert!(g.test_act("repair").contains("+6 HP. Ada HP 8/10"));
    // Not above the max HP.
    g.test_set_ap(1, 3);
    assert_eq!(info_for(&g, "repair").description, "Repair Ada [1]: restore 2 HP (8 -> 10); max HP 10.");
    assert!(g.test_act("repair").contains("+2 HP. Ada HP 10/10"));
    // The state shows the value of the active unit: another unit restores 4 HP.
    g.test_make_active(2);
    g.test_set_hp(2, 2);
    assert_eq!(g.snapshot()["repair"]["hp"], 4);
    assert!(legend(&g).contains("repair (2 AP, +4 HP "), "{}", legend(&g));
    assert!(g.test_act("repair").contains("+4 HP. Brask HP 6/10"));
}

#[test]
fn a_turned_pilot_keeps_the_trait_and_the_mech() {
    let mut g = game_with(Model::Ripper, Some(Trait::Gunner), &[]);
    let ada = g.test_entity(1);
    g.turn_pilot(ada);
    assert_eq!(g.stats(ada), Model::Ripper.stats());
    assert_eq!(g.hit_chance(ada, g.test_entity(2)).gunner, GUNNER_HIT);
    let unit = unit_json(&g, 1);
    assert_eq!((&unit["mech"], &unit["trait"]), (&"ripper".into(), &"gunner".into()));
    assert!(g.render_text().contains("\n      mech: ripper | trait: gunner\n"));
    // A Blightling has no mech and no trait.
    g.test_place(4, Hex::new(-2, 0));
    assert!(unit_json(&g, 4)["mech"].is_null() && unit_json(&g, 4)["trait"].is_null());
}

#[test]
fn an_open_offer_shows_the_number_of_bonuses_to_choose() {
    let mut g = game_with(Model::Strider, None, &[]);
    let ada = g.test_entity(1);
    let line = |g: &Game| g.render_text().lines().find(|l| l.starts_with("  [1] ")).unwrap().to_string();
    let choose = |g: &mut Game| {
        let key = g.offer(ada)[0];
        g.test_act(&format!("mutate {key}"));
    };
    g.test_set_blight(9);
    g.update_mutation_level(ada);
    for left in [", 3 bonuses to choose)", ", 2 bonuses to choose)", ", 1 bonus to choose)"] {
        let text = format!("mutation 9/15, turns in 6 rounds, counting only the blight: each kill or pod makes it shorter (level 3 of 3{left}");
        assert!(line(&g).contains(&text), "{text}: {}", line(&g));
        let brief = format!("  mutation 9/15, turns in 6 rounds at the latest (level 3 of 3{left}");
        assert!(g.render_text_compact().contains(&brief), "{brief}");
        choose(&mut g);
    }
    assert!(line(&g).contains(", counting only the blight: each kill or pod makes it shorter (level 3 of 3) "), "{}", line(&g));
    assert!(g.render_text_compact().contains("  mutation 9/15, turns in 6 rounds at the latest (level 3 of 3) "));
    // Also for an unstable unit.
    let mut g = game_with(Model::Strider, None, &[]);
    g.test_set_blight(13);
    g.update_mutation_level(ada);
    let text = "mutation 13, turns in 2 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3, 3 bonuses to choose)";
    assert!(line(&g).contains(text), "{}", line(&g));
}
