//! Tests of slice 20: the steam trap (`play trap <q> <r>`, the trigger, the damage, the kill, the texts, THREATS)
//! and the carapace text of a new mutation level. The numbers of the scripts are in `apex_tests`.

use super::*;

const HERE: Hex = Hex::new(0, 0);
/// The hex of most traps: next to Ada on (0, 0), on the way of an enemy from the west.
const WEST: Hex = Hex::new(-1, 0);

/// A plain map on `planet` with Ada active on (0, 0) and 3 uses of trap. The Blightlings are far in the east
/// and dormant, the apex is on `apex_at`.
fn trap_game(planet: Planet, apex_at: Hex) -> Game {
    let mut g = Game::on_planet(1, planet, &Game::basic_squad());
    g.test_clear_map();
    // The apex moves out of the way first.
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    g.test_place(APEX_ID, apex_at);
    (g.wrecks, g.caches) = (Vec::new(), Vec::new());
    g.test_set_items(1, &[Card::Trap; 3]);
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((3, 3))));
    g
}

/// `trap_game` with a roaming apex far away and the hunting Blightling a [4] on `at`.
fn blightling_game(at: Hex) -> Game {
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    g.test_place(4, at);
    g.test_wake(4);
    g
}

fn add_trap(g: &mut Game, pos: Hex, owner: u32) {
    let owner_name = g.unit(g.test_entity(owner)).name.clone();
    g.traps.push(Trap { pos, owner, owner_name });
}

/// Runs the turn of enemy `id` and the enemy turns after it. Returns the new events.
fn run_turn_of(g: &mut Game, id: u32) -> Vec<String> {
    let first = g.events().len();
    g.test_make_active(id);
    g.run_enemy_turns();
    g.events()[first..].iter().map(|e| e.text.clone()).collect()
}

fn hp(g: &Game, id: u32) -> u32 {
    g.vitals(g.test_entity(id)).hp
}

/// The event of a trap at `at` that hits the unit `label` with `hp` of `max` HP.
fn snap(at: Hex, label: &str, hp: u32, max: u32) -> String {
    let left = hp.saturating_sub(TRAP_DAMAGE);
    format!("The trap at {at} snaps: {label} takes {TRAP_DAMAGE} damage. HP {left}/{max}.")
}

fn has(texts: &[String], text: &str) -> bool {
    texts.iter().any(|t| t == text)
}

// ----- The action -----

#[test]
fn play_trap_removes_1_use_and_1_ap() {
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    let info = info_for(&g, "play trap -1 0");
    assert_eq!((info.ap_cost, info.hit_chance, info.warning.clone()), (1, None, None));
    assert!(info.description.contains(&format!("takes {TRAP_DAMAGE} damage")), "{}", info.description);
    let msg = g.test_act("play trap -1 0");
    assert_eq!(msg, "Ada places a trap at (-1, 0). AP left: 2.");
    assert!(g.test_event_texts().contains(&msg.as_str()));
    assert_eq!(g.active_ap(), Some((2, 3)));
    assert_eq!(g.test_deck(1).items, [Card::Trap; 2]);
    assert!(g.test_deck(1).discard.iter().all(|c| !c.is_item()));
    assert_eq!(g.traps(), [Trap { pos: WEST, owner: 1, owner_name: "Ada".to_string() }]);
    // The trap stays on the map.
    for _ in 0..6 {
        g.test_act("end_turn");
    }
    assert_eq!(g.traps().len(), 1);
}

#[test]
fn the_list_has_each_legal_target_hex() {
    let traps = |g: &Game| -> Vec<String> { action_texts(g).into_iter().filter(|a| a.starts_with("play trap")).collect() };
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    // Brask is on (1, 0) and Cog on (0, 1).
    let free: Vec<String> = HERE
        .neighbors()
        .into_iter()
        .filter(|h| g.unit_at(*h).is_none())
        .map(|h| format!("play trap {} {}", h.q, h.r))
        .collect();
    assert_eq!((traps(&g), free.len()), (free, 4));
    // A ridge is passable, a rock is not.
    g.test_set_terrain(WEST, Terrain::Ridge);
    g.test_set_terrain(Hex::new(0, -1), Terrain::Rock);
    assert_eq!(traps(&g).len(), 3);
    assert!(traps(&g).contains(&"play trap -1 0".to_string()));
    g.test_act("play trap -1 0");
    assert_eq!(traps(&g).len(), 2);
    // Each listed action is accepted.
    for action in traps(&g) {
        assert!(g.test_clone().test_act(&action).starts_with("Ada places a trap at "));
    }
    g.test_set_items(1, &[]);
    assert!(traps(&g).is_empty());
}

#[test]
fn play_trap_is_illegal_on_these_hexes() {
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    g.test_set_terrain(Hex::new(0, -1), Terrain::Rock);
    g.test_act("play trap -1 0");
    let before = (g.snapshot(), g.test_deck(1).clone());
    for (action, reason) in [
        ("play trap -2 0", "(-2, 0) is not adjacent to Ada at (0, 0) (distance 2)"),
        ("play trap 0 0", "(0, 0) is not adjacent to Ada at (0, 0) (distance 0)"),
        ("play trap 0 -1", "(0, -1) is rock"),
        ("play trap 1 0", "(1, 0) is occupied by Brask"),
        ("play trap -1 0", "a trap is already at (-1, 0)"),
        ("play trap 40 0", "(40, 0) is off the map"),
        ("play trap -9 0", "(-9, 0) has not been seen yet"),
    ] {
        let err = g.test_rejection(action);
        assert!(err.starts_with(&format!("'{action}' is not a legal action now: ")) && err.contains(reason), "{err}");
    }
    assert_eq!((g.snapshot(), g.test_deck(1).clone()), before);
    g.test_set_ap(1, 0);
    assert!(g.test_rejection("play trap 1 -1").contains("Ada has 0 AP, a one-use item needs 1"));
    g.test_set_ap(1, 3);
    g.test_set_items(1, &[]);
    assert!(g.test_rejection("play trap 1 -1").contains("Ada has no one-use item 'trap' (items: none)"));
}

#[test]
fn play_trap_parses_with_two_coordinates_only() {
    let action = Action::PlaceTrap { at: Hex::new(2, -1) };
    assert_eq!(action.to_string(), "play trap 2 -1");
    for text in ["play trap 2 -1", "play trap (2, -1)"] {
        assert_eq!(Action::parse(text), Ok(action.clone()));
    }
    for text in ["play trap", "play trap 2", "play trap 2 -1 4", "play trap a b"] {
        assert!(Action::parse(text).unwrap_err().contains("Use 'play trap <q> <r>'"), "{text}");
    }
}

// ----- The trigger -----

#[test]
fn an_enemy_move_next_to_a_trap_triggers_it_and_ends_the_turn() {
    let mut g = blightling_game(Hex::new(-4, 0));
    g.test_act("play trap -1 0");
    let texts = run_turn_of(&mut g, 4);
    // It stops with AP for a third move, next to the trap, and it does not attack.
    assert_eq!(
        texts[1..5],
        [
            "Blightling a moves to (-2, 0). AP left: 1.",
            snap(WEST, "Blightling a [4]", 12, 12).as_str(),
            "Blightling a ends the turn (all AP used).",
            texts[4].as_str(),
        ]
    );
    assert!(!texts.iter().any(|t| t.contains(" attacks ")), "{texts:?}");
    assert_eq!((g.pos(g.test_entity(4)), g.vitals(g.test_entity(4)).ap), (Hex::new(-2, 0), 0));
    assert!(g.traps().is_empty(), "a trap snaps one time");
    // Without the trap, it attacks Ada from a hex next to her in the same turn.
    let mut g = blightling_game(Hex::new(-2, 0));
    assert!(run_turn_of(&mut g, 4).iter().any(|t| t.starts_with("Blightling a attacks ")));
    let mut g = blightling_game(Hex::new(-2, 0));
    // The trap is not next to its start hex, only next to the hex of its step.
    add_trap(&mut g, Hex::new(0, -1), 1);
    let texts = run_turn_of(&mut g, 4);
    assert!(texts.iter().any(|t| t.starts_with("The trap at (0, -1) snaps: Blightling a [4]")), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains(" attacks ")), "{texts:?}");
}

#[test]
fn a_climb_triggers_a_trap() {
    let start = Hex::new(-4, 0);
    let mut g = blightling_game(start);
    for h in start.neighbors() {
        g.test_set_terrain(h, Terrain::Rock);
    }
    g.test_set_terrain(Hex::new(-3, 0), Terrain::Ridge);
    add_trap(&mut g, Hex::new(-2, 0), 1);
    let texts = run_turn_of(&mut g, 4);
    let snap = snap(Hex::new(-2, 0), "Blightling a [4]", 12, 12);
    assert!(has(&texts, "Blightling a climbs onto the ridge at (-3, 0). AP left: 1.") && has(&texts, &snap), "{texts:?}");
}

#[test]
fn a_squad_move_triggers_no_trap() {
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    g.test_act("play trap -1 0");
    g.test_act("move -1 0");
    g.test_act("move -2 0");
    assert_eq!((g.traps().len(), hp(&g, 1)), (1, 10));
    assert!(!g.test_event_texts().iter().any(|t| t.contains(" snaps: ")));
}

#[test]
fn an_enemy_that_does_not_move_triggers_no_trap() {
    // Next to Ada and next to the trap: it attacks from where it stands.
    let mut g = blightling_game(WEST);
    add_trap(&mut g, Hex::new(-2, 0), 1);
    let texts = run_turn_of(&mut g, 4);
    assert!(texts.iter().any(|t| t.starts_with("Blightling a attacks Ada ")), "{texts:?}");
    assert_eq!(g.traps().len(), 1);
}

#[test]
fn one_move_triggers_only_one_trap() {
    // Both traps are next to (-3, 0): the lowest hex snaps.
    let mut g = blightling_game(Hex::new(-4, 0));
    let (low, high) = (Hex::new(-3, -1), Hex::new(-2, 0));
    add_trap(&mut g, high, 1);
    add_trap(&mut g, low, 1);
    run_turn_of(&mut g, 4);
    assert_eq!((g.traps().iter().map(|t| t.pos).collect::<Vec<_>>(), hp(&g, 4)), (vec![high], 12 - TRAP_DAMAGE));
    // A trap on the hex of the enemy comes first.
    let mut g = blightling_game(Hex::new(-4, 0));
    add_trap(&mut g, low, 1);
    add_trap(&mut g, Hex::new(-3, 0), 1);
    run_turn_of(&mut g, 4);
    assert_eq!(g.traps().iter().map(|t| t.pos).collect::<Vec<_>>(), [low]);
}

#[test]
fn a_trap_ignores_the_carapace() {
    for planet in [Planet::Rustmoor, Planet::Ironreach] {
        let kind = planet.apex();
        assert!(kind.carapace > 0);
        let mut g = trap_game(planet, Hex::new(-6, 0));
        g.test_wake(APEX_ID);
        // On the hex of its first step.
        add_trap(&mut g, Hex::new(-5, 0), 1);
        let texts = run_turn_of(&mut g, APEX_ID);
        let snap = format!(
            "The trap at (-5, 0) snaps: {} [10] takes {TRAP_DAMAGE} damage. HP {}/{}.",
            kind.name,
            kind.hp - TRAP_DAMAGE,
            kind.hp
        );
        assert!(has(&texts, &snap), "{snap}: {texts:?}");
        assert_eq!(hp(&g, APEX_ID), kind.hp - TRAP_DAMAGE);
        assert!(!texts.iter().any(|t| t.contains(" attacks ")), "{texts:?}");
    }
}

#[test]
fn a_trap_starts_the_hunt_of_a_roaming_apex() {
    // Out of sight: the trap event has the hex, the hunt event has none.
    let start = Hex::new(-9, 0);
    let mut g = trap_game(Planet::Rustmoor, start);
    let e = g.test_entity(APEX_ID);
    g.world.get_mut::<Apex>(e).unwrap().waypoint = Some(Hex::new(-11, 0));
    add_trap(&mut g, Hex::new(-10, 0), 1);
    assert!(g.is_roaming(e) && !g.in_sight(e));
    let watch = g.batch_watch();
    let texts = run_turn_of(&mut g, APEX_ID);
    let (after, max) = (APEX_HP - TRAP_DAMAGE, APEX_HP);
    assert_eq!(
        texts[..2],
        [
            format!("The trap at (-10, 0) snaps: Brassback [10] takes {TRAP_DAMAGE} damage. HP {after}/{max}."),
            "The Brassback is hit by the trap and starts hunting (out of sight).".to_string(),
        ]
    );
    assert!(!g.is_roaming(e));
    assert_eq!((g.apex_state(), g.pos(e)), (ApexState::Hunting, Hex::new(-10, 0)));
    assert_eq!(g.batch_stop_reason(&watch).unwrap(), "the Brassback starts hunting");
}

#[test]
fn a_turned_pilot_triggers_a_trap() {
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    g.test_act("play trap -1 0");
    // Brask has range 1, so he walks toward Ada.
    g.test_place(2, Hex::new(-4, 0));
    let brask = g.test_entity(2);
    g.turn_pilot(brask);
    let max = hp(&g, 2);
    let texts = run_turn_of(&mut g, 2);
    assert!(has(&texts, &snap(WEST, "Turned Brask [2]", max, max)), "{texts:?}");
    assert!(!texts.iter().any(|t| t.starts_with("Turned Brask attacks ")), "{texts:?}");
}

// ----- The kill -----

/// The enemy is the active unit when it dies. The next unit gets a full turn, also at the end of a round.
#[test]
fn a_trap_kills_an_active_enemy_and_the_next_unit_gets_its_turn() {
    for last_in_the_round in [false, true] {
        let mut g = blightling_game(Hex::new(-4, 0));
        g.test_set_hp(4, TRAP_DAMAGE);
        g.test_act("play trap -1 0");
        let a = g.test_entity(4);
        if last_in_the_round {
            g.order.retain(|e| *e != a);
            g.order.push(a);
        }
        let i = g.order.iter().position(|e| *e == a).unwrap();
        let next = g.order[i + 1..].iter().find(|e| g.unit(**e).faction == Faction::Squad);
        assert_eq!(next.is_none(), last_in_the_round);
        let next = next.or(g.order.first()).map(|e| g.unit(*e).name.clone()).unwrap();
        let round = g.round() + u32::from(last_in_the_round);
        let (units, turn) = (g.units.len(), g.turn_number());
        let texts = run_turn_of(&mut g, 4);
        for text in [
            &snap(WEST, "Blightling a [4]", TRAP_DAMAGE, 12),
            "Blightling a is destroyed.",
            "Ada gets +2 mutation for the kill: mutation 2/15.",
            &format!("Round {round}: {next}'s turn (3 AP)."),
        ] {
            assert!(has(&texts, text), "{text}: {texts:?}");
        }
        assert!(texts.iter().any(|t| t.starts_with("The squad collects ")), "{texts:?}");
        assert_eq!((active_name(&g), g.active_ap(), g.round()), (next.as_str(), Some((3, 3)), round));
        assert_eq!((g.units.len(), g.order.len(), g.kills()), (units - 1, units - 1, 1));
        assert!(g.turn_number() > turn);
        // The game goes on.
        for _ in 0..6 {
            g.test_act("end_turn");
        }
    }
}

#[test]
fn a_trap_kills_a_hunting_and_a_roaming_apex() {
    for hunts in [true, false] {
        let mut g = trap_game(Planet::Rustmoor, Hex::new(-9, 0));
        let e = g.test_entity(APEX_ID);
        g.world.get_mut::<Apex>(e).unwrap().waypoint = Some(Hex::new(-7, 0));
        if hunts {
            g.test_wake(APEX_ID);
        }
        g.test_set_hp(APEX_ID, 1);
        add_trap(&mut g, Hex::new(-8, 0), 1);
        let i = g.order.iter().position(|x| *x == e).unwrap();
        let next = g.order[i + 1..].iter().find(|x| g.unit(**x).faction == Faction::Squad).or(g.order.first());
        let next = next.map(|x| g.unit(*x).name.clone()).unwrap();
        let texts = run_turn_of(&mut g, APEX_ID);
        assert!(has(&texts, "The Brassback is destroyed. Return to the landing zone."), "{texts:?}");
        assert!(texts.iter().any(|t| t.contains("apex parts")), "{texts:?}");
        assert_eq!((g.apex_state(), g.outcome(), g.kills()), (ApexState::Dead, None, 1));
        assert_eq!((active_name(&g), g.active_ap()), (next.as_str(), Some((3, 3))));
        // The squad can win now.
        for _ in 0..3 {
            g.test_act("extract");
        }
        assert_eq!(g.outcome(), Some(Outcome::Victory));
    }
}

#[test]
fn the_owner_gets_the_kill_mutation() {
    let mutations = |g: &Game| [1, 2, 3].map(|id| g.mutation(g.test_entity(id)));
    let mut g = blightling_game(Hex::new(-4, 0));
    g.test_set_hp(4, 1);
    add_trap(&mut g, WEST, 3);
    run_turn_of(&mut g, 4);
    assert_eq!(mutations(&g), [Some(0), Some(0), Some(KILL_MUTATION)]);
    // The owner left the map: nobody gets the mutation, but the squad gets the materials.
    let mut g = blightling_game(Hex::new(-4, 0));
    g.test_set_hp(4, 1);
    g.test_act("play trap -1 0");
    g.test_act("extract");
    let bio = g.materials.bio;
    let texts = run_turn_of(&mut g, 4);
    assert!(!texts.iter().any(|t| t.contains("for the kill")), "{texts:?}");
    assert_eq!([2, 3].map(|id| g.mutation(g.test_entity(id))), [Some(0); 2]);
    assert_eq!((g.kills(), g.materials.bio), (1, bio + gear::BLIGHTLING_BIO));
    // The owner turned into an enemy: it gets nothing either.
    let mut g = blightling_game(Hex::new(-4, 0));
    g.test_set_hp(4, 1);
    g.test_act("play trap -1 0");
    let ada = g.test_entity(1);
    g.turn_pilot(ada);
    let texts = run_turn_of(&mut g, 4);
    assert!(!texts.iter().any(|t| t.contains("for the kill")), "{texts:?}");
    assert_eq!(g.kills(), 1);
}

// ----- Text, JSON and THREATS -----

#[test]
fn the_state_shows_the_traps() {
    let mut g = trap_game(Planet::Rustmoor, Hex::new(-12, 12));
    assert!(lines_with(&g, "TRAPS: ").is_empty());
    assert_eq!(g.snapshot()["traps"], serde_json::json!([]));
    assert_eq!(lines_with(&g, "      items: "), ["      items: trap x3"]);
    g.test_act("play trap -1 0");
    g.test_act("play trap 0 -1");
    let line = "TRAPS: (-1, 0) placed by Ada [1]; (0, -1) placed by Ada [1]";
    assert_eq!(lines_with(&g, "TRAPS: "), [line]);
    assert!(g.render_text_compact().lines().any(|l| l == line));
    assert_eq!(
        g.snapshot()["traps"],
        serde_json::json!([{ "pos": { "q": -1, "r": 0 }, "owner": 1 }, { "pos": { "q": 0, "r": -1 }, "owner": 1 }])
    );
    // The map: T also on the landing zone and on a wreck; a unit hides it.
    assert_eq!((g.map_glyph(WEST), g.map_glyph(Hex::new(0, -1))), ('T', 'T'));
    g.wrecks = vec![Wreck { pos: WEST, content: Card::Harpoon, salvaged: false }];
    assert_eq!(g.map_glyph(WEST), 'T');
    g.test_act("move -1 0");
    assert_eq!(g.map_glyph(WEST), '1');
    let text = g.render_text();
    let damage = format!("takes {TRAP_DAMAGE} damage");
    for part in ["   T steam trap of the squad", "\nSTEAM TRAP: 'play trap <q> <r>' (1 AP and 1 use)", &damage] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(!text.to_lowercase().contains("bore"), "{text}");
}

#[test]
fn threats_shows_the_stop_by_a_trap() {
    let mut g = blightling_game(Hex::new(-2, 0));
    g.test_set_hp(1, 1);
    let line = |g: &Game| threat_line(&g.render_text(), "Blightling a [4]");
    assert!(line(&g).contains("then attack Ada [1]") && line(&g).contains("(lethal)"), "{}", line(&g));
    assert!(threat_json(&g, 4)["trap"].is_null());
    let step = g.threats().iter().find(|t| g.unit(t.enemy).id == 4).and_then(|t| t.move_to).unwrap();
    // The trap is next to the hex of the step.
    g.test_act("play trap 0 -1");
    assert_eq!(step.distance(Hex::new(0, -1)), 1);
    assert_eq!(
        line(&g),
        format!("  Blightling a [4] at (-2, 0): moves toward the squad up to {step}, no attack [trap at (0, -1) stops it].")
    );
    let json = threat_json(&g, 4);
    assert_eq!(json["trap"], serde_json::json!({ "q": 0, "r": -1 }));
    assert!(json["target"].is_null() && json["move_to"].is_null() && json["lethal"] == false, "{json}");
    assert_eq!(json["in_range"], serde_json::json!([]));
    // An enemy that attacks from where it stands does not trigger the trap.
    let mut g = blightling_game(WEST);
    add_trap(&mut g, Hex::new(-2, 0), 1);
    assert!(line(&g).contains("will attack Ada [1]"), "{}", line(&g));
}

/// The trap in THREATS is the trap that snaps, on real maps and with traps on random hexes.
#[test]
fn the_threat_and_the_turn_of_the_enemy_agree() {
    let (mut stopped, mut free) = (0, 0);
    for seed in 1..=150 {
        let mut g = Game::test_without_apex(seed);
        let mut rng = Rng::new(seed);
        let near = |rng: &mut Rng, radius: u32| {
            let offset = |rng: &mut Rng| rng.below(2 * radius + 1) as i32 - radius as i32;
            Hex::new(offset(rng), offset(rng))
        };
        let spot = std::iter::repeat_with(|| near(&mut rng, 5))
            .find(|h| g.map.is_passable(*h) && g.unit_at(*h).is_none())
            .unwrap();
        g.test_place(4, spot);
        g.test_wake(4);
        for _ in 0..3 {
            let at = near(&mut rng, 4);
            if g.map.is_passable(at) && g.trap_at(at).is_none() {
                add_trap(&mut g, at, 2);
            }
        }
        let plan = ai::trap_stop(&g, g.test_entity(4));
        let texts = run_turn_of(&mut g, 4);
        let snap = texts.iter().position(|t| t.contains(" snaps: Blightling a [4] "));
        let attack = texts.iter().position(|t| t.starts_with("Blightling a attacks "));
        match plan {
            Some((stop, trap)) => {
                stopped += 1;
                assert!(texts[snap.expect("a snap")].starts_with(&format!("The trap at {trap} snaps: ")), "seed {seed}");
                assert_eq!((attack, g.pos(g.test_entity(4))), (None, stop), "seed {seed}");
            }
            None => {
                free += 1;
                assert!(snap.is_none() || attack.is_some_and(|a| Some(a) < snap), "seed {seed}: {texts:?}");
            }
        }
    }
    assert!(stopped > 20 && free > 20, "{stopped} {free}");
}

#[test]
fn the_note_with_1_ap_names_the_trap() {
    let mut g = blightling_game(Hex::new(-3, 0));
    g.test_set_ap(1, 1);
    let notes = g.action_notes().join("\n");
    assert!(notes.contains(" The one-use item trap costs 1 AP."), "{notes}");
}

// ----- Random games -----

/// Random games with many traps: the same seed and the same actions give the same result, and the turn order
/// stays correct when an enemy dies in its own turn.
#[test]
fn the_same_seed_and_actions_give_the_same_result_with_traps() {
    let play = |seed: u64| {
        let mut g = Game::new(seed);
        for id in 1..=3 {
            g.test_set_items(id, &[Card::Trap; 30]);
        }
        for id in 4..=APEX_ID {
            // One trap kills half of the enemies; the others need a second hit.
            g.test_set_hp(id, if id % 2 == 0 { TRAP_DAMAGE } else { TRAP_DAMAGE + 2 });
            g.test_wake(id);
        }
        let mut rng = Rng::new(seed);
        for _ in 0..250 {
            let legal = g.legal_actions_raw();
            if legal.is_empty() {
                break;
            }
            // A trap in half of the choices.
            let traps: Vec<&Action> = legal.iter().filter(|a| matches!(a, Action::PlaceTrap { .. })).collect();
            let action = if !traps.is_empty() && rng.below(2) == 0 {
                traps[rng.below(traps.len() as u32) as usize].clone()
            } else {
                legal[rng.below(legal.len() as u32) as usize].clone()
            };
            g.act(&action).unwrap();
            if g.outcome().is_none() {
                assert_eq!(g.order.len(), g.units.len());
                assert_eq!(g.unit(g.active_unit()).faction, Faction::Squad);
            }
        }
        let events: Vec<String> = g.events().iter().map(|e| e.text.clone()).collect();
        (g.snapshot(), g.render_text(), events)
    };
    let mut kills = 0;
    for seed in 1..=20 {
        let (a, b) = (play(seed), play(seed));
        assert!(a == b, "seed {seed}");
        kills += a.2.windows(2).filter(|w| w[0].contains(" snaps: ") && w[1].contains("is destroyed.")).count();
    }
    assert!(kills > 10, "{kills}");
}

// ----- The carapace in the level event -----

#[test]
fn the_level_event_names_the_carapace_points() {
    let one = " (each mutation level, with any bonus: its hits now ignore 1 carapace point of the apex)";
    let two = " (each mutation level, with any bonus: its hits now ignore 2 carapace points of the apex)";
    for (planet, blight, notes) in [
        (Planet::Rustmoor, 6, [one, ""]),
        (Planet::Ironreach, 6, [one, two]),
        (Planet::Fumefen, 6, ["", ""]),
    ] {
        let mut g = trap_game(planet, Hex::new(-12, 12));
        g.test_set_blight(blight);
        let cog = g.test_entity(3);
        g.update_mutation_level(cog);
        for (level, note) in (1..).zip(notes) {
            let sources = "(mutation 6 = blight 6 + 0 from kills + 0 from pods)";
            let start = format!("Cog reaches mutation level {level} {sources}{note}. Choose");
            assert!(g.test_event_texts().iter().any(|t| t.starts_with(&start)), "{start}: {:?}", g.test_event_texts());
        }
    }
}
