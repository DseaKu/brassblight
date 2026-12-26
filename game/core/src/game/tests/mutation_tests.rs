//! Tests of slice 7: personal mutation, levels and offers, the six bonuses, `mutate`, the late
//! blight warning and the `go` route text.

use super::*;
use crate::mutation::OFFER_SIZE;

/// The mutation state of squad unit `id`.
fn state(g: &Game, id: u32) -> &Mutation {
    g.world.get::<Mutation>(g.test_entity(id)).expect("a squad unit")
}

fn state_mut(g: &mut Game, id: u32) -> Mut<'_, Mutation> {
    let e = g.test_entity(id);
    g.world.get_mut::<Mutation>(e).expect("a squad unit")
}

fn mutation_of(g: &Game, id: u32) -> u32 {
    g.mutation(g.test_entity(id)).expect("a squad unit")
}

fn hp(g: &Game, id: u32) -> u32 {
    g.vitals(g.test_entity(id)).hp
}

/// Makes squad unit `id` active and lets it take `bonus` with a real `mutate` action.
fn give(g: &mut Game, id: u32, bonus: Bonus) -> String {
    g.test_make_active(id);
    let mut m = state_mut(g, id);
    m.level = m.bonuses.len() as u32 + 1;
    m.offer = vec![bonus];
    g.test_act(&format!("mutate {bonus}"))
}

/// Ends turns until round `round` starts. No unit takes a bonus.
fn wait_until(g: &mut Game, round: u32) {
    while g.round() < round {
        g.test_act("end_turn");
    }
}

/// Map (FNV-1a hash of all hexes with their terrain), enemy spawns, hands with draw piles, and the
/// next value of the game's rng for `seed`, as one text.
fn setup_fingerprint(seed: u64) -> String {
    let g = Game::new(seed);
    let tiles: String = g.map.iter().map(|(h, t)| format!("{h}{}", t.name())).collect();
    let hash = tiles.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let spawns: Vec<String> = (4..=9).map(|id| g.pos(g.test_entity(id)).to_string()).collect();
    let hands: Vec<String> =
        (1..=3).map(|id| format!("{} / {}", card_keys(&g.test_deck(id).hand), card_keys(&g.test_deck(id).draw))).collect();
    format!("{hash:016x} | {} | {} | {:016x}", spawns.join(" "), hands.join(" ; "), g.rng.clone().next_u64())
}

/// The values are from the code before slice 7.
#[test]
fn setup_of_seeds_1_to_5_is_unchanged() {
    let before = [
        "ca4fb0d545e93f6d | (-4, 9) (7, -10) (-10, 4) (0, 8) (-9, 8) (0, -9) | jab, brace / aim, aim, jab, aim ; empty / \
         brace, brace, aim, jab, brace, jab ; empty / aim, jab, jab, aim, brace, brace | c6c3fd0178c6ceff",
        "362d1c4623a76d10 | (-10, 9) (-6, -2) (-3, 10) (2, -8) (-1, -9) (8, -7) | jab, aim / aim, aim, jab, brace ; empty \
         / jab, brace, brace, brace, aim, jab ; empty / jab, jab, aim, brace, brace, aim | c1c33301112ec874",
        "f96f86224024ac45 | (7, 1) (-1, 8) (8, -9) (-8, 5) (2, -10) (-2, -7) | aim, aim / jab, jab, brace, aim ; empty / \
         jab, jab, brace, brace, aim, brace ; empty / brace, aim, brace, jab, aim, jab | c024c77f650b422c",
        "d167f5d03d1adf63 | (-4, 9) (-10, 9) (10, -2) (3, -10) (-5, -3) (9, 1) | aim, jab / aim, jab, brace, aim ; empty / \
         brace, brace, brace, aim, jab, jab ; empty / jab, aim, aim, jab, brace, brace | d653073e43f58edd",
        "cf6f9b7a0cf350f0 | (7, 3) (-10, 8) (-5, 10) (-7, -3) (-8, 3) (-1, 10) | jab, jab / aim, brace, aim, aim ; empty / \
         brace, brace, brace, jab, jab, aim ; empty / jab, aim, brace, aim, brace, jab | 1128f1f0c9bd57d1",
    ];
    for (seed, text) in (1..=5).zip(before) {
        assert_eq!(setup_fingerprint(seed), text, "seed {seed}");
    }
}

// ----- The late blight warning -----

#[test]
fn arrival_in_the_turn_round_is_too_late() {
    // Round 18, or round 17 with 0 kills, Ada active: the unit turns in round 20. Known hexes to the west.
    let far = |round: u32, q: i32| {
        let mut g = blight_game();
        g.round = round;
        g.test_set_blight(blight_for_round(round));
        g.test_place(1, Hex::new(-6, 0));
        g.test_place(1, Hex::new(q, 0));
        g
    };
    // (round, q, arrival round, warning): the same round is too late, one round earlier is in time.
    for (round, q, arrival, late) in
        [(18, -8, 20, true), (18, -7, 19, false), (17, -11, 20, true), (17, -8, 19, false), (18, -4, 18, false)]
    {
        let g = far(round, q);
        assert_eq!(g.landing_walk(g.test_entity(1), true).map(|(_, r)| r), Some(arrival), "q {q}");
        let warnings = g.blight_warnings();
        assert_eq!(warnings.iter().any(|w| w.unit == 1), late, "round {round}, q {q}: {warnings:?}");
        if late {
            assert_eq!((warnings[0].turn_round, warnings[0].arrival_round), (arrival, Some(arrival)));
            assert!(warnings[0].turn_round >= g.round() + 2);
        }
    }
}

/// The turn round in the warning is the real one, with and without kills. HP and Regrowth do not
/// change it.
#[test]
fn warning_shows_the_real_turn_round() {
    let mut rounds = Vec::new();
    for (kills, regrow) in [(0, false), (1, false), (2, false), (3, false), (0, true), (2, true)] {
        // Ridges around Ada: `go` knows no route, so she always has a warning.
        let mut g = open_game();
        let here = Hex::new(-4, 0);
        g.test_place(1, here);
        for n in here.neighbors() {
            g.test_set_terrain(n, Terrain::Ridge);
        }
        state_mut(&mut g, 1).kills = kills;
        g.test_set_hp(1, 3);
        if regrow {
            give(&mut g, 1, Bonus::Regrow);
        }
        let predicted = g.blight_warnings().iter().find(|w| w.unit == 1).expect("a warning").turn_round;
        while !g.is_turned(g.test_entity(1)) {
            g.test_act("end_turn");
        }
        let turned = g.events().iter().find(|e| e.text.contains(" mutates completely at ")).expect("an event").round;
        assert_eq!(turned, predicted, "{kills} kills, regrow {regrow}");
        rounds.push(predicted);
    }
    assert_eq!(rounds, [20, 18, 16, 14, 20, 16]);
}

// ----- Personal mutation -----

#[test]
fn a_kill_adds_mutation_to_the_killer_only() {
    let mut g = open_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hp(4, 3);
    g.test_force_rolls(&[0]);
    g.test_act("attack 4");
    assert_eq!([1, 2, 3].map(|id| mutation_of(&g, id)), [KILL_MUTATION, 0, 0]);
    assert!(g.test_event_texts().contains(&"Ada gets +2 mutation for the kill: mutation 2/15."));
    assert!(state(&g, 1).offer.is_empty(), "level 1 is at 3");

    // A jab kill counts too, and here it brings level 1.
    g.test_place(5, Hex::new(-1, 0));
    g.test_set_hp(5, 1);
    g.test_make_active(1);
    g.test_set_hand(1, &[Card::Jab]);
    g.test_force_rolls(&[0]);
    g.test_act("play jab 5");
    assert_eq!([1, 2, 3].map(|id| mutation_of(&g, id)), [4, 0, 0]);
    assert_eq!((state(&g, 1).kills, state(&g, 1).level, state(&g, 1).offer.len()), (2, 1, OFFER_SIZE));
    // A hit without a kill, and a death without a killer, change nothing.
    g.test_damage(6, 99);
    assert_eq!(([1, 2, 3].map(|id| mutation_of(&g, id)), g.kills()), ([4, 0, 0], 3));
    // Enemies have no mutation.
    assert_eq!(g.mutation(g.test_entity(7)), None);
}

#[test]
fn two_kills_turn_a_unit_four_rounds_earlier() {
    let mut g = open_game();
    state_mut(&mut g, 1).kills = 2;
    // Round 15: Ada turns in round 16; the warning says so.
    wait_until(&mut g, 15);
    assert_eq!(
        lines_with(&g, "BLIGHT WARNING"),
        [
            "BLIGHT WARNING: Ada [1] (mutation 14) turns into an enemy in round 16, at the start of its turn, before it \
             can act; stands on the landing zone"
        ]
    );
    // Brask and Cog are far away, so Ada cannot reach them before round 20.
    g.test_place(2, Hex::new(-12, 0));
    g.test_place(3, Hex::new(-12, 1));
    for id in [2, 3] {
        g.test_set_hp(id, 99);
    }
    while g.outcome().is_none() {
        g.test_act("end_turn");
    }
    let turned = |name: &str| {
        let text = format!("{name} mutates completely at ");
        g.events().iter().find(|e| e.text.starts_with(&text)).expect("a turned pilot").round
    };
    assert_eq!((turned("Ada"), turned("Brask"), turned("Cog")), (16, 20, 20));
}

// ----- Levels and offers -----

#[test]
fn levels_3_6_and_9_give_an_offer_of_three_new_bonuses() {
    for seed in 1..=10 {
        let mut g = Game::new(seed);
        for (round, level) in [(8, 1), (11, 2), (14, 3)] {
            wait_until(&mut g, round - 1);
            assert!((1..=3).all(|id| state(&g, id).offer.is_empty()), "seed {seed}, round {}", g.round());
            wait_until(&mut g, round);
            for id in 1..=3 {
                let m = state(&g, id).clone();
                assert_eq!((mutation_of(&g, id), m.level), (3 * level, level));
                assert_eq!(m.offer.len(), OFFER_SIZE);
                assert!(m.offer.iter().enumerate().all(|(i, b)| !m.has(*b) && !m.offer[..i].contains(b)), "{m:?}");
                let name = g.unit(g.test_entity(id)).name.clone();
                let note = " (level effect, not the bonus: its hits now ignore 1 carapace point of the apex)";
                let carapace = if level == 1 { note } else { "" };
                let text = format!(
                    "{name} reaches mutation level {level} (mutation {0} = blight {0} + 0 from kills + 0 from pods){carapace}. \
                     Choose: {1}. {name} can choose in any squad turn (0 AP).",
                    3 * level,
                    m.offer_actions(Some(id))
                );
                assert!(g.test_event_texts().contains(&text.as_str()), "{text}");
                g.test_make_active(id);
                g.test_act(&format!("mutate {}", m.offer[seed as usize % OFFER_SIZE]));
                assert!(state(&g, id).offer.is_empty());
            }
        }
        assert!((1..=3).all(|id| state(&g, id).bonuses.len() == 3));
    }
}

#[test]
fn two_open_levels_show_one_offer_at_a_time() {
    let mut g = open_game();
    wait_until(&mut g, 10);
    let first = state(&g, 1).offer.clone();
    wait_until(&mut g, 11);
    // Level 2 is reached, and the offer of level 1 is still the same.
    assert_eq!((state(&g, 1).level, &state(&g, 1).offer), (2, &first));
    let note = "Ada can choose in any squad turn (0 AP).";
    let offer = state(&g, 1).offer_actions(Some(1));
    let text = format!(
        "Ada reaches mutation level 2 (mutation 6 = blight 6 + 0 from kills + 0 from pods). Choose the bonus of level 1 \
         first: {offer}. {note}"
    );
    assert!(g.test_event_texts().contains(&text.as_str()), "{:?}", g.test_event_texts());
    // The choice opens the second offer at once, without the chosen bonus.
    g.test_act(&format!("mutate {}", first[0]));
    let second = state(&g, 1).offer.clone();
    assert_eq!(second.len(), OFFER_SIZE);
    assert!(!second.contains(&first[0]));
    let text = format!("Ada also has the bonus of mutation level 2. Choose: {}. {note}", state(&g, 1).offer_actions(Some(1)));
    assert_eq!(*g.test_event_texts().last().unwrap(), text);
    g.test_act(&format!("mutate {}", second[2]));
    assert!(state(&g, 1).offer.is_empty());
    assert_eq!(state(&g, 1).bonuses, [first[0], second[2]]);
    assert_eq!(active_name(&g), "Ada", "a mutate never ends the turn");
}

#[test]
fn same_seed_and_actions_give_the_same_offers() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        let mut offers = Vec::new();
        while g.round() < 15 && g.outcome().is_none() {
            let action = g.legal_actions_raw().into_iter().find(|a| matches!(a, Action::Mutate { target: None, .. }));
            if action.is_some() {
                offers.push(g.offer(g.active_unit()).to_vec());
            }
            g.act(&action.unwrap_or(Action::EndTurn)).unwrap();
        }
        (offers, g)
    };
    let mut different = BTreeSet::new();
    for seed in 1..=5 {
        let ((a, ga), (b, gb)) = (run(seed), run(seed));
        assert_eq!(a.len(), 9);
        assert_eq!(a, b);
        assert_eq!(ga.snapshot(), gb.snapshot());
        assert_eq!(ga.events(), gb.events());
        different.insert(format!("{a:?}"));
    }
    assert!(different.len() > 1, "the seed changes the offers");
}

#[test]
fn offers_do_not_use_the_game_rng() {
    let mut g = open_game();
    wait_until(&mut g, 5);
    let before = g.rng.clone().next_u64();
    for e in [1, 2, 3].map(|id| g.test_entity(id)) {
        for _ in 0..3 {
            g.count_kill(e);
        }
    }
    assert!((1..=3).all(|id| state(&g, id).offer.len() == OFFER_SIZE));
    let first = state(&g, 1).offer[0];
    g.test_act(&format!("mutate {first}"));
    assert_eq!(g.rng.clone().next_u64(), before);
}

// ----- The mutate action -----

#[test]
fn parse_mutate() {
    for bonus in Bonus::ALL {
        for (target, text) in [(None, format!("mutate {bonus}")), (Some(2), format!("mutate {bonus} 2"))] {
            let action = Action::Mutate { bonus, target };
            assert_eq!((action.to_string(), action.ap_cost()), (text.clone(), 0));
            assert_eq!(Action::parse(&text), Ok(action));
        }
    }
    let help = "Use 'mutate <key>' for the active unit, e.g. 'mutate hide', or 'mutate <key> <unit id>' for another squad \
                unit, e.g. 'mutate hide 2'.";
    assert_eq!(Action::parse("mutate claw Brask").unwrap_err(), format!("bad unit id: Brask. {help}"));
    assert_eq!(Action::parse("mutate claw 2 3").unwrap_err(), format!("'mutate claw 2 3' has too many arguments. {help}"));
    assert!(Action::parse("mutate wings 2").unwrap_err().ends_with(help));
    let err = Action::parse("mutate wings").unwrap_err();
    assert!(err.starts_with("unknown bonus 'wings'. Valid keys: hide, claw, eye, plates, heart, regrow."), "{err}");
    let err = Action::parse("mutate").unwrap_err();
    assert!(err.starts_with("'mutate' needs one bonus key. Valid keys: hide,"), "{err}");
}

#[test]
fn mutate_outside_the_offer_is_rejected() {
    let mut g = open_game();
    assert_eq!(
        g.test_rejection("mutate hide"),
        "'mutate hide' is not a legal action now: Ada has no bonus to choose now (mutation 0, next at 3). Call the \
         actions tool for the list."
    );
    give(&mut g, 1, Bonus::Claw);
    let mut m = state_mut(&mut g, 1);
    m.level = 2;
    m.offer = vec![Bonus::Hide, Bonus::Eye, Bonus::Heart];
    let before = g.snapshot();
    assert_eq!(
        g.test_rejection("mutate plates"),
        "'mutate plates' is not a legal action now: 'plates' is not in the offer; Offer of Ada: hide, eye, heart. Call the \
         actions tool for the list."
    );
    let err = g.test_rejection("mutate claw");
    assert!(err.contains(": Ada already has 'claw' (Brass Claw); Offer of Ada: hide, eye, heart."), "{err}");
    assert_eq!(g.snapshot(), before, "no AP and no other value changes");
    // An offer of another unit does not count without its id.
    let mut m = state_mut(&mut g, 3);
    m.level = 1;
    m.offer = vec![Bonus::Plates];
    assert!(g.test_rejection("mutate plates").contains("not in the offer"));
}

#[test]
fn mutate_is_listed_first_and_blocks_nothing() {
    let mut g = open_game();
    let before = action_texts(&g);
    assert_eq!(g.mutation_note(), None);
    let mut m = state_mut(&mut g, 1);
    m.level = 1;
    m.offer = vec![Bonus::Hide, Bonus::Claw, Bonus::Eye];
    let with = action_texts(&g);
    assert_eq!(with[..3], ["mutate hide", "mutate claw", "mutate eye"]);
    assert_eq!(with[3..], before, "all other actions stay");
    assert_eq!(with.last().unwrap(), "end_turn");
    let info = info_for(&g, "mutate hide");
    assert_eq!((info.ap_cost, info.hit_chance), (0, None));
    assert_eq!(info.description, "Choose the bonus Thick Hide: +4 max HP and +4 HP, at once.");
    assert_eq!(g.mutation_note().unwrap(), "MUTATION: free bonus to choose now (0 AP): Ada ('mutate <key>').");
    // The offer stays after other actions, in the turns of the other units and in the next turn.
    g.test_act("move -1 0");
    g.test_act("end_turn");
    assert_eq!(active_name(&g), "Cog");
    assert_eq!(g.mutation_note().unwrap(), "MUTATION: free bonus to choose now (0 AP): Ada ('mutate <key> 1').");
    assert_eq!(action_texts(&g)[..3], ["mutate hide 1", "mutate claw 1", "mutate eye 1"]);
    wait_until(&mut g, 2);
    assert_eq!(action_texts(&g)[..3], ["mutate hide", "mutate claw", "mutate eye"]);
    // The choice costs no AP.
    let ap = g.active_ap();
    g.test_act("mutate claw");
    assert_eq!(g.active_ap(), ap);
    assert_eq!(g.mutation_note(), None);
}

/// The estimate of each unit names the round in which it really turns, in each turn of a game without new
/// kills: before the blight starts, while it rises, and up to the last round.
#[test]
fn the_turn_estimate_names_the_round_in_which_the_unit_turns() {
    // (unit, kills, estimate in round 1): the blight is 1 in round 6, so the mutation is 15 in round 20 - 2 per kill.
    let units = [(1, 1, 17), (2, 3, 13), (3, 0, 19)];
    let mut g = open_game();
    for (id, kills, rounds) in units {
        state_mut(&mut g, id).kills = kills;
        assert_eq!(g.turns_in(g.test_entity(id)), Some(rounds), "unit {id}");
    }
    // Each squad turn until round 14, in which Brask turns.
    let brask = g.test_entity(2);
    while g.round() < 14 {
        let round = g.round();
        for (id, _, rounds) in units {
            let expected = 1 + rounds - round;
            assert_eq!(g.turns_in(g.test_entity(id)), Some(expected), "unit {id}, round {round}");
            let snap = g.snapshot();
            let unit = snap["units"].as_array().unwrap().iter().find(|u| u["id"] == id).unwrap();
            assert_eq!(unit["turns_in"], expected);
        }
        assert!(!g.is_turned(brask));
        // The estimate is 1 in the round before the turn.
        assert_eq!(g.turns_in(brask) == Some(1), round == 13);
        g.test_act("end_turn");
    }
    assert_eq!((active_name(&g), g.is_turned(brask), g.turns_in(brask)), ("Ada", false, Some(0)));
    while !g.is_turned(brask) {
        g.test_act("end_turn");
    }
    // Brask has the last turn of the round, so the round of the event counts.
    let turned = g.events().iter().find(|e| e.text.starts_with("Brask mutates completely at ")).expect("an event").round;
    assert_eq!((turned, g.turns_in(brask)), (14, None));
}

#[test]
fn the_turn_estimate_is_never_before_the_next_turn_of_the_unit() {
    // Mutation 15 after a kill: the active unit turns in the next round, a unit still to act in this round.
    let mut g = open_game();
    g.test_set_blight(TURN_LIMIT);
    assert_eq!([1, 2].map(|id| g.turns_in(g.test_entity(id))), [Some(1), Some(0)]);
    let line = |g: &Game, id: u32| lines_with(g, &format!("  [{id}] ")).remove(0);
    assert!(line(&g, 1).contains("mutation 15, turns in 1 round (unstable"), "{}", line(&g, 1));
    assert!(line(&g, 2).contains("mutation 15, turns in this round (unstable"), "{}", line(&g, 2));
    // The same round as in the BLIGHT WARNING.
    for w in g.blight_warnings() {
        assert_eq!(Some(w.turn_round - g.round()), g.turns_in(g.test_entity(w.unit)));
    }
    // One round before the limit; an enemy has no estimate.
    g.test_set_blight(TURN_LIMIT - 1);
    assert!(line(&g, 2).contains("mutation 14, turns in 1 round, counting only the blight: each kill or pod makes it shorter (unstable"), "{}", line(&g, 2));
    assert_eq!(g.turns_in(g.test_entity(4)), None);
}

#[test]
fn state_and_rules_show_the_mutation() {
    let mut g = open_game();
    let line = |g: &Game, id: u32| lines_with(g, &format!("  [{id}] ")).remove(0);
    assert!(line(&g, 1).ends_with("  range 4  mutation 0/15, turns in 19 rounds, counting only the blight: each kill or pod makes it shorter (level 0, next at 3) <- active"), "{}", line(&g, 1));
    g.test_set_blight(1);
    state_mut(&mut g, 3).kills = 2;
    let cog = g.test_entity(3);
    g.update_mutation_level(cog);
    let text = "  mutation 5/15, turns in 10 rounds, counting only the blight: each kill or pod makes it shorter (level 1, next at 6, 1 bonus to choose)  level ignores 1 apex carapace";
    assert!(line(&g, 3).ends_with(text), "{}", line(&g, 3));
    let offer = state(&g, 3).offer.clone();
    // Cog is not active, so the actions have its id.
    let shown = format!("      bonuses: none | offer: {}", state(&g, 3).offer_actions(Some(3)));
    assert!(g.render_text_compact().lines().any(|l| l == shown), "{shown}");
    let json = |g: &Game, id: u32| g.snapshot()["units"].as_array().unwrap().iter().find(|u| u["id"] == id).unwrap().clone();
    let unit = json(&g, 3);
    assert_eq!((&unit["mutation"], &unit["mutation_level"]), (&serde_json::json!(5), &serde_json::json!(1)));
    assert_eq!(unit["mutations"], serde_json::json!([]));
    assert_eq!(unit["mutation_offer"], serde_json::json!(offer.iter().map(|b| b.key()).collect::<Vec<_>>()));
    g.test_make_active(3);
    g.test_act(&format!("mutate {}", offer[1]));
    let unit = json(&g, 3);
    assert_eq!(unit["mutations"], serde_json::json!([offer[1].key()]));
    assert_eq!(unit["mutation_offer"], serde_json::json!([]));
    // At level 3 (the last bonus level), then unstable, then at the turn limit and above.
    g.test_set_blight(5);
    let shows = |g: &Game, text: &str| assert!(line(g, 3).contains(text), "{text}: {}", line(g, 3));
    shows(&g, "mutation 9/15, turns in 6 rounds, counting only the blight: each kill or pod makes it shorter (level 3 of 3)");
    g.test_set_blight(7);
    shows(&g, "mutation 11/15, turns in 4 rounds, counting only the blight: each kill or pod makes it shorter (level 3 of 3)");
    g.test_set_blight(9);
    shows(&g, "mutation 13, turns in 2 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3)");
    // Regrowth is off from mutation 12 on.
    g.test_set_blight(8);
    shows(&g, "mutation 12, turns in 3 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3)");
    state_mut(&mut g, 3).bonuses = vec![Bonus::Regrow];
    shows(&g, "mutation 12, turns in 3 rounds, counting only the blight: each kill or pod makes it shorter (unstable, turns at 15, level 3; Regrowth is off)");
    g.test_set_blight(12);
    shows(&g, "mutation 16, turns in 1 round (unstable, turns at the start of its next turn, level 3; Regrowth is off)");
    g.test_set_blight(5);
    assert!(!line(&g, 3).contains("Regrowth is off"), "{}", line(&g, 3));
    // Enemies have no mutation.
    g.test_place(4, Hex::new(-5, 0));
    assert!(json(&g, 4)["mutation"].is_null() && json(&g, 4)["mutation_offer"].is_null());
    assert!(!line(&g, 4).contains("mutation"), "{}", line(&g, 4));

    let rule = lines_with(&g, "MUTATION: ").remove(0);
    assert!(rule.contains("At mutation 3, 6, 9 the unit reaches a mutation level."), "{rule}");
    for bonus in Bonus::ALL {
        assert!(rule.contains(&format!("{bonus} = {}: {}", bonus.name(), bonus.effect())), "{rule}");
    }
}

// ----- Slice 29: choose for any squad unit -----

/// Gives squad unit `id` the reached level `level` and this open offer.
fn open(g: &mut Game, id: u32, level: u32, offer: &[Bonus]) {
    let mut m = state_mut(g, id);
    (m.level, m.offer) = (level, offer.to_vec());
}

fn stats_of(g: &Game, id: u32) -> Stats {
    g.stats(g.test_entity(id))
}

#[test]
fn a_unit_that_is_not_active_gets_the_bonus_at_once() {
    let mut g = open_game();
    open(&mut g, 2, 1, &[Bonus::Hide, Bonus::Claw, Bonus::Eye]);
    g.test_set_hp(2, 5);
    let (ap, order, max_hp, turn) = (g.active_ap(), g.order.clone(), stats_of(&g, 2).max_hp, g.turn_number());
    let ada = format!("{:?}", stats_of(&g, 1));
    let info = info_for(&g, "mutate hide 2");
    assert_eq!((info.ap_cost, info.description.as_str()), (0, "Choose the bonus Thick Hide for Brask [2]: +4 max HP and +4 HP, at once."));
    let msg = g.test_act("mutate hide 2");
    assert_eq!(msg, "Brask mutates: Thick Hide (+4 max HP and +4 HP, at once).");
    assert_eq!(g.test_event_texts().last(), Some(&msg.as_str()));
    assert_eq!((hp(&g, 2), stats_of(&g, 2).max_hp), (9, max_hp + 4));
    assert_eq!((state(&g, 2).bonuses.clone(), state(&g, 2).offer.len()), (vec![Bonus::Hide], 0));
    // Ada stays active with the same AP and values.
    assert_eq!((active_name(&g), g.active_ap(), g.order.clone(), g.turn_number()), ("Ada", ap, order, turn));
    assert_eq!((format!("{:?}", stats_of(&g, 1)), state(&g, 1).bonuses.len()), (ada, 0));
}

#[test]
fn heart_before_the_turn_of_the_unit_gives_the_ap_in_this_turn() {
    let mut g = open_game();
    open(&mut g, 3, 1, &[Bonus::Heart]);
    let order = g.order.clone();
    g.test_act("mutate heart 3");
    assert_eq!((active_name(&g), g.active_ap(), g.order.clone()), ("Ada", Some((3, 3)), order.clone()));
    g.test_act("end_turn");
    // The same order in this round: Cog acts next, now with 4 AP.
    assert_eq!((g.round(), active_name(&g), g.active_ap(), g.order.clone()), (1, "Cog", Some((4, 4)), order));
    // From the next round on, Cog is slower than Brask.
    wait_until(&mut g, 2);
    let squad: Vec<&str> = names_in_order(&g).into_iter().filter(|n| !n.starts_with("Blightling")).collect();
    assert_eq!(squad, ["Ada", "Brask", "Cog"]);
}

#[test]
fn the_second_offer_comes_after_the_first_choice_for_another_unit() {
    let mut g = open_game();
    open(&mut g, 2, 2, &[Bonus::Hide, Bonus::Claw, Bonus::Eye]);
    g.test_act("mutate claw 2");
    let m = state(&g, 2).clone();
    assert_eq!((m.bonuses.clone(), m.offer.len()), (vec![Bonus::Claw], OFFER_SIZE));
    assert!(!m.offer.contains(&Bonus::Claw));
    let text = format!(
        "Brask also has the bonus of mutation level 2. Choose: {}. Brask can choose in any squad turn (0 AP).",
        m.offer_actions(Some(2))
    );
    assert_eq!(g.test_event_texts().last(), Some(&text.as_str()));
    g.test_act(&format!("mutate {} 2", m.offer[1]));
    assert_eq!((state(&g, 2).bonuses.len(), state(&g, 2).offer.len(), active_name(&g)), (2, 0, "Ada"));
}

#[test]
fn the_own_id_is_the_same_as_no_id() {
    let run = |action: &str| {
        let mut g = open_game();
        open(&mut g, 1, 2, &[Bonus::Hide, Bonus::Claw, Bonus::Eye]);
        assert_eq!(g.why_not(&Action::parse(action).unwrap()), None);
        let msg = g.test_act(action);
        (msg, g.snapshot(), g.events().to_vec())
    };
    assert_eq!(run("mutate claw 1"), run("mutate claw"));
}

#[test]
fn a_wrong_mutate_for_another_unit_is_rejected_with_a_reason() {
    let mut g = open_game();
    open(&mut g, 2, 1, &[Bonus::Hide, Bonus::Claw, Bonus::Eye]);
    state_mut(&mut g, 2).bonuses = vec![Bonus::Heart];
    let before = (g.snapshot(), g.events().len());
    let offer = "Brask [2] has an open offer: hide, claw, eye (use 'mutate <key> 2' in any squad turn)";
    let nothing = "has no bonus to choose now (mutation 0, next at 3)";
    for (action, reason) in [
        ("mutate claw 99", format!("no squad unit on the map has id 99; Ada {nothing}; {offer}")),
        // An enemy out of sight: the same words as for an unknown id.
        ("mutate claw 4", format!("no squad unit on the map has id 4; Ada {nothing}; {offer}")),
        ("mutate claw 3", format!("Cog {nothing}; {offer}")),
        ("mutate claw 1", format!("Ada {nothing}; {offer}")),
        ("mutate plates 2", "'plates' is not in the offer; Offer of Brask: hide, claw, eye".to_string()),
        ("mutate heart 2", "Brask already has 'heart' (Steam Heart); Offer of Brask: hide, claw, eye".to_string()),
    ] {
        let end = "Call the actions tool for the list.";
        assert_eq!(g.test_rejection(action), format!("'{action}' is not a legal action now: {reason}. {end}"));
        assert_eq!((g.snapshot(), g.events().len()), before, "{action}");
    }
}

#[test]
fn the_active_unit_is_first_and_units_off_the_map_have_no_choice() {
    let mut g = open_game();
    for id in 1..=3 {
        open(&mut g, id, 1, &[Bonus::Hide, Bonus::Claw]);
    }
    let choices = |g: &Game| -> Vec<String> {
        action_texts(g).into_iter().filter(|a| a.starts_with("mutate ")).collect()
    };
    let all = ["mutate hide", "mutate claw", "mutate hide 2", "mutate claw 2", "mutate hide 3", "mutate claw 3"];
    assert_eq!(choices(&g), all);
    assert_eq!(action_texts(&g)[..6], all, "before all other actions");
    let note = "MUTATION: free bonus to choose now (0 AP): Ada ('mutate <key>'), Brask ('mutate <key> 2'), Cog ('mutate <key> 3').";
    assert_eq!(g.mutation_note().unwrap(), note);
    // In the turn of Cog: Cog first, then by id.
    g.test_act("end_turn");
    let cog = ["mutate hide", "mutate claw", "mutate hide 1", "mutate claw 1", "mutate hide 2", "mutate claw 2"];
    assert_eq!((active_name(&g), choices(&g)), ("Cog", cog.map(String::from).to_vec()));

    // Extracted.
    let mut extracted = open_game();
    open(&mut extracted, 1, 1, &[Bonus::Hide]);
    extracted.test_act("extract");
    // Dead.
    let mut dead = open_game();
    open(&mut dead, 2, 1, &[Bonus::Hide]);
    dead.test_damage(2, 99);
    // Turned.
    let mut turned = open_game();
    open(&mut turned, 3, 1, &[Bonus::Hide]);
    turned.turn_pilot(turned.test_entity(3));
    for (mut g, id) in [(extracted, 1), (dead, 2), (turned, 3)] {
        assert_eq!((choices(&g), g.mutation_note()), (Vec::new(), None), "{id}");
        let err = g.test_rejection(&format!("mutate hide {id}"));
        assert!(err.contains(&format!("no squad unit on the map has id {id}")), "{err}");
    }
}

#[test]
fn an_enemy_has_no_mutate_actions_in_its_turn() {
    let mut g = open_game();
    open(&mut g, 1, 1, &[Bonus::Hide]);
    g.test_wake(4);
    g.test_make_active(4);
    assert!(!g.legal_actions_raw().iter().any(|a| matches!(a, Action::Mutate { .. })));
}

#[test]
fn the_same_seed_and_choices_for_other_units_give_the_same_state() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        let mut others = 0;
        while g.round() < 15 && g.outcome().is_none() {
            // The last choice in the list: for another unit, when one has an offer.
            let action = g.legal_actions_raw().into_iter().rfind(|a| matches!(a, Action::Mutate { .. }));
            others += usize::from(matches!(action, Some(Action::Mutate { target: Some(_), .. })));
            g.act(&action.unwrap_or(Action::EndTurn)).unwrap();
        }
        (others, g.snapshot(), g.events().to_vec())
    };
    for seed in 1..=3 {
        let first = run(seed);
        assert!(first.0 >= 6, "{}", first.0);
        assert_eq!(first, run(seed), "seed {seed}");
    }
}

/// Regrowth for a unit that is still to act heals in this round, before the blight rises again.
#[test]
fn the_regrowth_text_counts_the_next_turn_of_the_unit() {
    let mut g = open_game();
    (g.round, g.blight) = (16, 11);
    for id in [1, 3] {
        open(&mut g, id, 1, &[Bonus::Regrow]);
    }
    let text = |action: &str| info_for(&g, action).description;
    assert!(text("mutate regrow").contains("the blight makes it 12 before the next turn of Ada"), "{}", text("mutate regrow"));
    assert!(text("mutate regrow 3").ends_with("(Cog has mutation 11 now)."), "{}", text("mutate regrow 3"));
}

#[test]
fn units_shows_the_carapace_points_that_the_level_ignores() {
    // (planet, blight, points): the carapace is 1, 0 and 3.
    for (planet, blight, points) in [
        (Planet::Rustmoor, 2, 0),
        (Planet::Rustmoor, 3, 1),
        (Planet::Rustmoor, 9, 1),
        (Planet::Rustmoor, 13, 1),
        (Planet::Fumefen, 9, 0),
        (Planet::Ironreach, 2, 0),
        (Planet::Ironreach, 6, 2),
        (Planet::Ironreach, 9, 3),
    ] {
        let mut g = Game::on_planet(1, planet, &Game::basic_squad());
        g.test_set_blight(blight);
        for text in [g.render_text(), g.render_text_compact()] {
            for id in 1..=3 {
                let start = format!("  [{id}] ");
                let line = text.lines().find(|l| l.starts_with(&start)).expect("a line in UNITS");
                let shown = line.contains(&format!(")  level ignores {points} apex carapace"));
                assert_eq!((shown, line.contains("level ignores")), (points > 0, points > 0), "{planet} {blight}: {line}");
            }
        }
    }
}

// ----- The six bonuses -----

#[test]
fn hide_adds_hp_at_once() {
    let mut g = open_game();
    g.test_set_hp(1, 5);
    let msg = give(&mut g, 1, Bonus::Hide);
    assert_eq!(msg, "Ada mutates: Thick Hide (+4 max HP and +4 HP, at once).");
    assert_eq!((hp(&g, 1), g.stats(g.test_entity(1)).max_hp), (9, 14));
}

#[test]
fn claw_adds_damage_to_the_attack_but_not_to_jab() {
    let mut g = open_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hand(1, &[Card::Jab]);
    give(&mut g, 1, Bonus::Claw);
    assert!(info_for(&g, "attack 4").description.contains(", 4 damage, "));
    assert!(info_for(&g, "play jab 4").description.contains(", 1 damage, "));
    g.test_force_rolls(&[0, 0]);
    assert!(g.test_act("attack 4").contains("HIT for 4 damage. Blightling a HP 8/12."));
    assert!(g.test_act("play jab 4").contains("HIT for 1 damage. Blightling a HP 7/12."));
}

#[test]
fn eye_adds_hit_chance_to_attack_and_jab() {
    let mut g = open_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hand(1, &[Card::Jab]);
    give(&mut g, 1, Bonus::Eye);
    for action in ["attack 4", "play jab 4"] {
        let info = info_for(&g, action);
        assert_eq!(info.hit_chance, Some(85));
        assert!(info.description.ends_with("85% to hit (base 75, mutation +10)."), "{}", info.description);
    }
    // The roll uses it: 84 hits.
    g.test_force_rolls(&[84]);
    assert!(g.test_act("attack 4").contains("HIT for 3 damage"));
    // Attacks on Ada and attacks of other units do not get it.
    assert_eq!(g.hit_chance(g.test_entity(4), g.test_entity(1)).mutation, 0);
    // The sum is clamped after the mutation part.
    let hit = HitChance::new(BASE_HIT, 0, 0, HEIGHT_BONUS, 0, 0, 0).with_mutation(10);
    assert_eq!((hit.chance, hit.mutation), (MAX_HIT as u32, 10));
    let hit = HitChance::new(BASE_HIT, COVER_SCRUB, 0, -HEIGHT_BONUS, -30, 0, BRACE_MODIFIER).with_mutation(10);
    assert_eq!(hit.chance, clamp_hit(BASE_HIT + COVER_SCRUB - HEIGHT_BONUS - 30 + BRACE_MODIFIER + 10));
}

#[test]
fn plates_take_one_damage_off_each_enemy_hit() {
    for (plates, damage) in [(false, 4), (true, 3)] {
        let mut g = open_game();
        if plates {
            give(&mut g, 1, Bonus::Plates);
        }
        // Blightling b acts right after Ada; only Ada is next to it.
        g.test_place(5, Hex::new(-1, 0));
        let line = threat_line(&g.render_text(), "Blightling b [5]");
        assert!(line.contains("will attack Ada [1]") && line.contains(&format!(", {damage} damage")), "{line}");
        g.test_force_rolls(&[0]);
        g.test_act("end_turn");
        assert_eq!(hp(&g, 1), 10 - damage);
        assert!(g.test_event_texts().iter().any(|t| t.contains(&format!("HIT for {damage} damage. Ada HP {}/10", 10 - damage))));
    }
    // At least 1 damage.
    let mut g = open_game();
    give(&mut g, 1, Bonus::Plates);
    let enemy = g.test_entity(5);
    assert_eq!([1, 2, 4].map(|n| g.damage_on(enemy, g.test_entity(1), n)), [1, 1, 3]);
    assert_eq!(g.damage_on(enemy, g.test_entity(2), 4), 4);
}

#[test]
fn heart_gives_ap_next_turn_and_less_speed_next_round() {
    let mut g = open_game();
    assert_eq!(names_in_order(&g).iter().filter(|n| !n.starts_with("Blightling")).count(), 3);
    g.test_act("end_turn");
    assert_eq!(active_name(&g), "Cog");
    let order = g.order.clone();
    give(&mut g, 3, Bonus::Heart);
    // This turn: 3 AP and the same order.
    assert_eq!(g.active_ap(), Some((3, 4)));
    assert_eq!(g.order, order);
    // Next round: Cog has speed 2 (4 before) and acts after Brask, with 4 AP.
    wait_until(&mut g, 2);
    let squad: Vec<&str> = names_in_order(&g).into_iter().filter(|n| !n.starts_with("Blightling")).collect();
    assert_eq!(squad, ["Ada", "Brask", "Cog"]);
    assert_eq!(g.stats(g.test_entity(3)).speed, 2);
    while active_name(&g) != "Cog" {
        g.test_act("end_turn");
    }
    assert_eq!(g.active_ap(), Some((4, 4)));
    assert!(g.test_act("go 0 6").contains(": 4 steps"));
}

#[test]
fn regrow_heals_up_to_max_hp_and_stops_at_the_limit() {
    let mut g = open_game();
    g.test_set_hp(1, 8);
    give(&mut g, 1, Bonus::Regrow);
    assert_eq!(hp(&g, 1), 8, "it starts at the next turn");
    for (round, expected) in [(2, 9), (3, 10), (4, 10)] {
        wait_until(&mut g, round);
        assert_eq!((active_name(&g), hp(&g, 1)), ("Ada", expected));
    }
    let texts = g.test_event_texts();
    assert!(texts.contains(&"Ada regrows: +1 HP. Ada HP 9/10."), "{texts:?}");
    assert_eq!(texts.iter().filter(|t| t.contains(" regrows: ")).count(), 2, "no line at max HP");
    // An unstable unit (here by kills: mutation 12) does not heal and loses no HP.
    g.test_set_hp(1, 5);
    state_mut(&mut g, 1).kills = 6;
    wait_until(&mut g, 5);
    assert_eq!((mutation_of(&g, 1), hp(&g, 1)), (12, 5));
    assert_eq!(g.test_event_texts().iter().filter(|t| t.contains(" regrows: ")).count(), 2);
}

// ----- Batch stop and go route -----

#[test]
fn batch_stop_names_a_new_mutation_level() {
    let mut g = open_game();
    wait_until(&mut g, 7);
    g.test_act("end_turn");
    g.test_act("end_turn");
    let watch = g.batch_watch();
    g.test_act("end_turn");
    assert_eq!(g.round(), 8);
    assert_eq!(
        g.batch_stop_reason(&watch).unwrap(),
        "Ada [1] reached mutation level 1; Brask [2] reached mutation level 1; Cog [3] reached mutation level 1"
    );
    // The choice itself, and a round without a new level, do not stop a batch.
    let watch = g.batch_watch();
    let first = state(&g, 1).offer[0];
    g.test_act(&format!("mutate {first}"));
    assert_eq!(g.batch_stop_reason(&watch), None);
    wait_until(&mut g, 9);
    assert_eq!(g.batch_stop_reason(&watch), None);
}

#[test]
fn go_shows_the_route_only_on_a_longer_path() {
    // Straight: no route text.
    let mut g = open_game();
    assert_eq!(g.test_act("go -4 0"), "Ada goes toward (-4, 0): 3 steps, now at (-3, 0), AP left: 0. Stopped: out of AP.");
    // A wall of rock at q = -2: the walk to (-4, 0) goes around it.
    let mut g = open_game();
    for r in -1..=3 {
        g.test_set_terrain(Hex::new(-2, r), Terrain::Rock);
    }
    let path = g.go_path(Hex::new(-4, 0)).unwrap().len();
    assert!(path > 4, "{path}");
    let msg = g.test_act("go -4 0");
    let route = format!(" AP left: 0. Whole route: {path} steps, 3 done (straight distance 4). Stopped: out of AP.");
    assert!(msg.contains(&route), "{msg}");
}

// ----- Measurements -----

/// A script that takes the first offered bonus, attacks when it can, walks to an enemy in sight,
/// follows the signs, and goes home to extract after the kills, at a blight warning or from round 17
/// on.
fn hunt_policy(g: &Game) -> Action {
    let legal = g.legal_actions_raw();
    // Each unit chooses in its own turn, so the numbers stay comparable with the slices before 29.
    if matches!(legal[0], Action::Mutate { target: None, .. }) {
        return legal[0].clone();
    }
    let me = g.active_unit();
    let (here, ap) = (g.pos(me), g.vitals(me).ap);
    // The goal of slice 7 was 3 kills.
    let home = g.kills() >= 3 || g.round() >= 17 || !g.blight_warnings().is_empty();
    if home && legal.contains(&Action::Extract) {
        return Action::Extract;
    }
    if let Some(a) = legal.iter().find(|a| matches!(a, Action::Attack { .. })) {
        return a.clone();
    }
    let reach: Vec<(Hex, u32)> =
        g.go_reachable().into_iter().filter(|(h, _)| *h != here).map(|(h, (steps, _))| (h, steps)).collect();
    let now = || reach.iter().filter(|(_, steps)| *steps <= ap);
    if home {
        let landing = reach.iter().filter(|(h, _)| g.is_landing(*h)).min_by_key(|(h, steps)| (*steps, *h));
        let nearer = || now().filter(|(h, _)| h.distance(ORIGIN) < here.distance(ORIGIN)).min_by_key(|(h, _)| (h.distance(ORIGIN), *h));
        return landing.or_else(nearer).map_or(Action::EndTurn, |(to, _)| Action::Go { to: *to });
    }
    let foes: Vec<Hex> = g.enemies_in_sight().into_iter().map(|e| g.pos(e)).collect();
    if foes.is_empty() {
        return far_sign_policy(g);
    }
    // How many hexes `h` is too far away for an attack on the nearest enemy.
    let gap = |h: Hex| foes.iter().map(|f| (f.distance(h) - g.stats(me).range as i32).max(0)).min().unwrap_or(0);
    now()
        .min_by_key(|(h, steps)| (gap(*h), *steps, *h))
        .filter(|(h, _)| gap(*h) < gap(here))
        .map_or(Action::EndTurn, |(to, _)| Action::Go { to: *to })
}

/// Slice 7 numbers for seeds 1-20 with this enemy damage (run with `--nocapture` to see them).
fn measure(enemy_damage: u32) {
    let (mut first_choice, mut lost, mut deaths, mut combat_deaths) = (Vec::new(), 0, 0, 0);
    let mut outcomes = std::collections::BTreeMap::new();
    for seed in 1..=20 {
        let mut g = Game::new(seed);
        for id in 4..=9 {
            let e = g.test_entity(id);
            g.world.get_mut::<Stats>(e).unwrap().damage = enemy_damage;
        }
        for _ in 0..1000 {
            if g.outcome().is_some() {
                break;
            }
            let action = hunt_policy(&g);
            g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        }
        let outcome = g.outcome().unwrap_or_else(|| panic!("seed {seed} does not end"));
        *outcomes.entry(outcome.to_string()).or_insert(0) += 1;
        first_choice.extend(g.events().iter().find(|e| e.text.contains(" mutates: ")).map(|e| e.round as i32));
        deaths += 3 - g.extracted.len();
        let texts = g.test_event_texts();
        for (i, text) in texts.iter().enumerate().filter(|(_, t)| t.starts_with("Blightling")) {
            if let Some((_, rest)) = text.split_once("HIT for ") {
                lost += rest.split(' ').next().unwrap().parse::<u32>().unwrap();
                combat_deaths += u32::from(texts.get(i + 1).is_some_and(|t| t.ends_with(" is destroyed.")));
            }
        }
    }
    println!(
        "slice 7, enemy damage {enemy_damage}, seeds 1-20: first choice in round {:?} (min, median, max) in {} seeds; \
         combat damage to the squad {lost}; squad deaths {deaths} ({combat_deaths} in combat); outcomes {outcomes:?}",
        spread(first_choice.clone()),
        first_choice.len()
    );
    assert!(first_choice.len() >= 15, "{first_choice:?}");
}

#[test]
fn slice7_measurements_enemy_damage_3() {
    measure(3);
}

#[test]
fn slice7_measurements_enemy_damage_4() {
    measure(Game::ENEMY_DAMAGE);
}
