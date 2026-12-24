//! Tests of slice 15: the planets with their terrain and their apex, the mark `(lethal)`, the carapace note
//! and the names in the texts about mutation offers. The balance numbers are in `apex_tests`.

use super::*;
use crate::mission::{BRASSBACK, GEARHORN, SPOREMAW};

/// An expedition of the first squad on `planet`, on a plain map: Ada is active, the Blightlings are far
/// away, and the roaming apex is on `at`.
fn plain_game(planet: Planet, at: Hex) -> Game {
    let mut g = Game::on_planet(1, planet, &Game::basic_squad());
    g.test_clear_map();
    let east = [(11, 0), (11, -3), (11, -6), (11, -9), (8, 3), (5, 6)];
    // The apex moves out of the way first.
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip(east) {
        g.test_place(id, Hex::new(q, r));
    }
    g.test_place(APEX_ID, at);
    g
}

/// Opens an offer of level 1 for this unit.
fn set_offer(g: &mut Game, id: u32, offer: &[Bonus]) {
    let e = g.test_entity(id);
    let mut m = g.world.get_mut::<Mutation>(e).unwrap();
    (m.level, m.offer) = (1, offer.to_vec());
}

// ----- Planets -----

#[test]
fn a_new_game_is_an_expedition_on_rustmoor() {
    for seed in 1..=20 {
        let squad = Game::basic_squad();
        let (a, b, c) = (Game::new(seed), Game::on_planet(seed, Planet::Rustmoor, &squad), Game::with_squad(seed, &squad));
        for other in [&b, &c] {
            assert_eq!(a.snapshot(), other.snapshot(), "seed {seed}");
            assert_eq!(a.render_text(), other.render_text());
            assert_eq!(a.events(), other.events());
        }
        assert_eq!(a.planet(), Planet::Rustmoor);
    }
}

#[test]
fn each_planet_has_its_apex_with_its_values() {
    let table = [
        (Planet::Rustmoor, BRASSBACK, "Brassback", (4, 1, 1, 2)),
        (Planet::Fumefen, SPOREMAW, "Sporemaw", (3, 2, 0, 2)),
        (Planet::Ironreach, GEARHORN, "Gearhorn", (5, 1, 3, 3)),
    ];
    assert_eq!((BRASSBACK.hp, BRASSBACK.damage), (28, 6));
    // The limits of the tuning.
    assert!((28..=48).contains(&SPOREMAW.hp) && (4..=6).contains(&SPOREMAW.damage));
    assert!((28..=40).contains(&GEARHORN.hp) && (6..=7).contains(&GEARHORN.damage));
    for (planet, kind, name, values) in table {
        assert_eq!((kind.name, (kind.speed, kind.range, kind.carapace, kind.parts)), (name, values));
        let g = Game::on_planet(3, planet, &Game::basic_squad());
        let e = g.test_entity(APEX_ID);
        let s = g.stats(e);
        assert_eq!((g.unit(e).name.as_str(), g.glyph(e), g.apex_name()), (name, 'A', name));
        assert_eq!((s.max_hp, s.damage, s.speed, s.range, s.max_ap), (kind.hp, kind.damage, kind.speed, kind.range, 3));
        assert_eq!(g.units.iter().filter(|u| g.unit(**u).name.starts_with("Blightling ")).count(), 6);
        // The texts have this apex and no other one.
        let text = g.render_text();
        for part in [
            format!("\nPLANET: {} | apex: {name}\n", planet.name()),
            format!("(goal: destroy the {name}, then extract)"),
            format!("APEX: the {name} [10] (map 'A') is the target of the hunt: HP {}, damage {}, ", kind.hp, kind.damage),
            format!("Goal: destroy the {name}, then"),
            format!("APEX SIGN: the {name} is to the "),
            format!("the destroyed {name} = +{} apex parts", kind.parts),
        ] {
            assert!(text.contains(&part), "{part}: {text}");
        }
        assert!(g.render_text_compact().contains(&format!("\nPLANET: {} ", planet.name())));
        assert!(g.events()[0].text.contains(&format!("The apex monster {name} roams")));
        for (_, other, _, _) in table.iter().filter(|t| t.0 != planet) {
            assert!(!text.contains(other.name), "{}: {text}", other.name);
        }
        let snap = g.snapshot();
        assert_eq!((&snap["planet"], &snap["apex"]["name"]), (&planet.key().into(), &name.into()));
    }
}

#[test]
fn the_rules_explain_the_carapace_and_the_range_of_the_planet() {
    let rules = |planet: Planet| Game::on_planet(1, planet, &Game::basic_squad()).apex_rules();
    let rustmoor = rules(Planet::Rustmoor);
    assert!(rustmoor.contains("does 1 less damage") && !rustmoor.contains("RANGE:"), "{rustmoor}");
    assert!(rustmoor.contains("does 2, 3 damage at mutation level 0, 1."), "{rustmoor}");
    let ironreach = rules(Planet::Ironreach);
    assert!(ironreach.contains("does 3 less damage") && !ironreach.contains("RANGE:"), "{ironreach}");
    assert!(ironreach.contains("does 1, 1, 2, 3 damage at mutation level 0, 1, 2, 3."), "{ironreach}");
    let fumefen = rules(Planet::Fumefen);
    assert!(fumefen.contains("RANGE: the Sporemaw attacks a squad unit up to 2 hexes away"), "{fumefen}");
    assert!(fumefen.contains("the Sporemaw has no carapace") && !fumefen.contains("less damage"), "{fumefen}");
}

#[test]
fn the_planet_sets_the_terrain() {
    let count = |planet: Planet, t: Terrain| -> usize {
        (1..=20).map(|seed| Game::generate_map(planet, &mut Rng::new(seed)).iter().filter(|(_, x)| *x == t).count()).sum()
    };
    let [rustmoor, fumefen, ironreach] = Planet::ALL.map(|p| (count(p, Terrain::Scrub), count(p, Terrain::Ridge)));
    assert!(fumefen.0 > rustmoor.0 && rustmoor.0 > ironreach.0, "scrub: {rustmoor:?} {fumefen:?} {ironreach:?}");
    assert!(ironreach.1 > rustmoor.1 && rustmoor.1 > fumefen.1, "ridge: {rustmoor:?} {fumefen:?} {ironreach:?}");
}

#[test]
fn same_seed_planet_and_actions_give_the_same_result() {
    let run = |seed: u64, planet: Planet| {
        let mut g = Game::on_planet(seed, planet, &Game::basic_squad());
        let mut rng = Rng::new(seed + 50);
        for _ in 0..150 {
            // The squad does not leave the map, so that it meets enemies.
            let legal: Vec<Action> = g.legal_actions_raw().into_iter().filter(|a| *a != Action::Extract).collect();
            if g.outcome().is_some() {
                break;
            }
            g.act(&legal[rng.below(legal.len() as u32) as usize]).unwrap();
        }
        (g.snapshot(), g.render_text(), g.events().to_vec())
    };
    for seed in 1..=3 {
        let [a, b, c] = Planet::ALL.map(|p| run(seed, p));
        assert!(a == run(seed, Planet::Rustmoor) && b == run(seed, Planet::Fumefen) && c == run(seed, Planet::Ironreach));
        assert!(a.0 != b.0 && b.0 != c.0 && a.0 != c.0, "seed {seed}");
    }
}

#[test]
fn the_sporemaw_attacks_from_distance_2() {
    let mut g = plain_game(Planet::Fumefen, Hex::new(-3, 0));
    g.test_wake(APEX_ID);
    // At distance 3 from Ada: 1 step (1 AP), then the attack (2 AP) from distance 2.
    let line = threat_line(&g.render_text(), "Sporemaw [10]");
    let expected = format!("then attack Ada [1]: 65% to hit (base 75, distance -10), {} damage", SPOREMAW.damage);
    assert!(line.contains(&expected), "{line}");
    let ada = g.vitals(g.test_entity(1)).hp;
    g.test_make_active(APEX_ID);
    g.test_force_rolls(&[0]);
    g.run_enemy_turns();
    let at = g.pos(g.test_entity(APEX_ID));
    assert_eq!(at.distance(g.pos(g.test_entity(1))), 2);
    let hit = format!("roll 0, HIT for {} damage.", SPOREMAW.damage);
    let texts = g.test_event_texts();
    assert!(texts.iter().any(|t| t.starts_with("Sporemaw attacks Ada [1]: 65% to hit") && t.contains(&hit)), "{texts:?}");
    assert_eq!(g.vitals(g.test_entity(1)).hp, ada - SPOREMAW.damage);
    // The Brassback has range 1: at the same distance it cannot attack.
    let mut g = plain_game(Planet::Rustmoor, Hex::new(-3, 0));
    g.test_wake(APEX_ID);
    assert!(threat_line(&g.render_text(), "Brassback [10]").contains("no squad unit in range 1"));
}

#[test]
fn the_events_and_the_outcome_name_the_apex_and_give_its_parts() {
    for planet in Planet::ALL {
        let name = planet.apex().name;
        let mut g = plain_game(planet, Hex::new(-5, 0));
        let watch = g.batch_watch();
        g.test_act("move -1 0");
        assert!(g.test_event_texts().contains(&format!("{name} [10] at (-5, 0) notices the squad and starts hunting.").as_str()));
        assert_eq!(g.batch_stop_reason(&watch).unwrap(), format!("enemy woke: {name} [10]"));
        let mut retreat = g.test_clone();
        retreat.test_place(1, Hex::new(0, 0));
        g.test_place(1, Hex::new(0, 0));
        g.test_damage(APEX_ID, 99);
        assert!(g.test_event_texts().contains(&format!("The {name} is destroyed. Return to the landing zone.").as_str()));
        for g in [&mut g, &mut retreat] {
            for id in 1..=3 {
                g.test_make_active(id);
                g.test_act("extract");
            }
        }
        assert_eq!((g.outcome(), g.materials()), (Some(Outcome::Victory), Materials::new(0, 0, planet.apex().parts)));
        assert!(g.outcome_reason().starts_with(&format!("the {name} is destroyed and 3 squad units")));
        assert_eq!((retreat.outcome(), retreat.materials()), (Some(Outcome::Retreat), Materials::default()));
        assert!(retreat.outcome_reason().contains(&format!("but the {name} is alive")));
    }
}

// ----- Carapace -----

#[test]
fn the_carapace_note_says_when_it_has_no_effect() {
    // (planet, mutation level, note of an attack, note of a jab)
    let cases = [
        (
            Planet::Rustmoor,
            1,
            ", carapace 1: no effect (Ada has mutation level 1; each level ignores 1 carapace point)",
            ", carapace 1: no effect (Ada has mutation level 1; each level ignores 1 carapace point)",
        ),
        (
            Planet::Rustmoor,
            2,
            ", carapace 1: no effect (Ada has mutation level 2; each level ignores 1 carapace point)",
            ", carapace 1: no effect (Ada has mutation level 2; each level ignores 1 carapace point)",
        ),
        (
            Planet::Ironreach,
            2,
            " (carapace 3, mutation level 2 ignores 2: damage -1)",
            ", carapace 3: no effect (minimum 1 damage)",
        ),
        (
            Planet::Ironreach,
            3,
            ", carapace 3: no effect (Ada has mutation level 3; each level ignores 1 carapace point)",
            ", carapace 3: no effect (Ada has mutation level 3; each level ignores 1 carapace point)",
        ),
        (Planet::Fumefen, 0, "", ""),
    ];
    for (planet, level, attack, jab) in cases {
        let mut g = plain_game(planet, Hex::new(-1, 0));
        g.test_set_hand(1, &[Card::Jab]);
        g.test_set_blight(3 * level);
        let damage = apex::hit_damage(Game::SQUAD_DAMAGE, planet.apex().carapace, level);
        let info = info_for(&g, "attack 10").description;
        assert!(info.contains(&format!(", {damage} damage{attack}, ")), "{planet} {level}: {info}");
        let info = info_for(&g, "play jab 10").description;
        assert!(info.contains(&format!(", 1 damage{jab}, ")), "{planet} {level}: {info}");
        g.test_force_rolls(&[0, 0]);
        let msg = g.test_act("attack 10");
        assert!(msg.contains(&format!("HIT for {damage} damage{attack}. ")), "{planet} {level}: {msg}");
        let msg = g.test_act("play jab 10");
        assert!(msg.contains(&format!("HIT for 1 damage{jab}. ")), "{planet} {level}: {msg}");
    }
    // A harpoon has nothing to ignore on the Sporemaw.
    let mut g = plain_game(Planet::Fumefen, Hex::new(-1, 0));
    g.test_set_hand(1, &[Card::Harpoon]);
    let info = info_for(&g, "play harpoon 10").description;
    assert!(info.contains(&format!(", {HARPOON_DAMAGE} damage, ")), "{info}");
}

// ----- Lethal attacks -----

#[test]
fn a_lethal_attack_has_a_mark_at_the_exact_hp_limit() {
    // Blightling a next to Ada (0, 0) and Brask (1, 0). (HP of both, Scale Plates, lethal)
    let damage = Game::ENEMY_DAMAGE;
    let cases = [(damage, false, true), (damage + 1, false, false), (damage - 1, true, true), (damage, true, false)];
    for (hp, plates, lethal) in cases {
        let mut g = open_game();
        g.test_place(4, Hex::new(1, -1));
        g.test_wake(4);
        for id in [1, 2] {
            g.test_set_hp(id, hp);
            if plates {
                let e = g.test_entity(id);
                g.world.get_mut::<Mutation>(e).unwrap().bonuses.push(Bonus::Plates);
            }
        }
        let line = threat_line(&g.render_text(), "Blightling a [4]");
        let (target, also) = line.split_once("; also in range: ").unwrap_or_else(|| panic!("{line}"));
        let shown = damage - u32::from(plates);
        let mark = if lethal { " (lethal)" } else { "" };
        assert!(target.ends_with(&format!(", {shown} damage{mark}")), "HP {hp}, plates {plates}: {line}");
        assert_eq!(also.contains("(lethal)"), lethal, "HP {hp}, plates {plates}: {line}");
        let json = threat_json(&g, 4);
        assert_eq!(json["lethal"], lethal, "{json}");
        let in_range = json["in_range"].as_array().unwrap();
        assert!(in_range.len() >= 2 && in_range.iter().filter(|u| u["unit"] != 3).all(|u| u["lethal"] == lethal), "{json}");
    }
    // Without a target nothing is lethal.
    let mut g = open_game();
    g.test_place(4, Hex::new(-5, 0));
    assert_eq!(threat_json(&g, 4)["lethal"], false);
}

// ----- Mutation offers -----

#[test]
fn an_offer_event_names_the_unit_that_chooses() {
    let mut g = open_game();
    g.test_set_blight(3);
    for id in 1..=3 {
        let e = g.test_entity(id);
        g.update_mutation_level(e);
    }
    let texts = g.test_event_texts();
    for name in ["Ada", "Brask", "Cog"] {
        let end = format!(" {name} chooses in the turn of {name} (0 AP).");
        assert!(texts.iter().any(|t| t.starts_with(&format!("{name} reaches mutation level 1 (its hits now ignore 1 carapace point). ")) && t.ends_with(&end)), "{texts:?}");
    }
}

#[test]
fn a_rejected_mutate_names_each_other_unit_with_an_offer() {
    let mut g = open_game();
    set_offer(&mut g, 2, &[Bonus::Claw, Bonus::Eye, Bonus::Heart]);
    let err = g.test_rejection("mutate claw");
    let brask = "; Brask [2] has an open offer: claw, eye, heart (Brask chooses in the turn of Brask)";
    assert!(err.contains(&format!("Ada has no bonus to choose now (mutation 0, next at 3){brask}.")), "{err}");
    assert!(!err.contains("Cog"), "{err}");
    // Ada has an offer too, and Cog.
    set_offer(&mut g, 1, &[Bonus::Hide]);
    set_offer(&mut g, 3, &[Bonus::Regrow]);
    let err = g.test_rejection("mutate claw");
    let cog = "; Cog [3] has an open offer: regrow (Cog chooses in the turn of Cog)";
    assert!(err.contains(&format!("'claw' is not in the offer; Offer of Ada: hide{brask}{cog}.")), "{err}");
}
