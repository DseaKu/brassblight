//! Tests of slice 22: the card leap of the mech upgrade springs, the seismograph in an expedition, and the
//! texts of the blight, the carapace, the apex hunt, Steam Heart and the search at full HP.

use super::*;

const HERE: Hex = Hex::new(0, 0);
/// The target of most leaps: 2 hexes west of Ada on (0, 0), with only (-1, 0) between them.
const WEST: Hex = Hex::new(-2, 0);

/// A plain map with Ada active on (0, 0) and one leap and one jab in her hand. All enemies are far away.
fn leap_game() -> Game {
    let mut squad = Game::basic_squad();
    squad[0].upgrades = vec![Upgrade::Springs];
    let mut g = Game::build(1, Planet::Rustmoor, &squad, false);
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    (g.wrecks, g.caches) = (Vec::new(), Vec::new());
    g.test_set_piles(1, &[Card::Aim], &[Card::Leap, Card::Jab], &[]);
    assert_eq!((active_name(&g), g.active_ap(), g.pos(g.test_entity(1))), ("Ada", Some((3, 3)), HERE));
    g
}

fn leaps(g: &Game) -> Vec<String> {
    action_texts(g).into_iter().filter(|a| a.starts_with("play leap")).collect()
}

// ----- The card -----

#[test]
fn only_springs_adds_2_leaps_to_the_deck() {
    let count = |g: &Game, id: u32| g.test_deck(id).all_cards().iter().filter(|c| **c == Card::Leap).count();
    for upgrade in Upgrade::ALL {
        let mut squad = Game::basic_squad();
        squad[1].upgrades = vec![upgrade];
        let g = Game::with_squad(1, &squad);
        let expected = if upgrade == Upgrade::Springs { 2 } else { 0 };
        assert_eq!([1, 2, 3].map(|id| count(&g, id)), [0, expected, 0], "{upgrade}");
        assert_eq!(g.test_deck(2).all_cards().len(), 6 + expected);
    }
    let g = Game::new(1);
    assert_eq!([1, 2, 3].map(|id| count(&g, id)), [0; 3]);
}

#[test]
fn a_leap_moves_2_hexes_costs_1_ap_and_goes_to_the_discard_pile() {
    let mut g = leap_game();
    let info = info_for(&g, "play leap -2 0");
    assert_eq!((info.ap_cost, info.hit_chance, info.warning), (1, None, None));
    assert_eq!(g.test_act("play leap -2 0"), "Ada leaps to (-2, 0). AP left: 2.");
    assert_eq!((g.pos(g.test_entity(1)), g.active_ap()), (WEST, Some((2, 3))));
    let d = g.test_deck(1);
    assert_eq!((d.hand.as_slice(), d.discard.as_slice()), (&[Card::Jab][..], &[Card::Leap][..]));
    // The fog is new: (-7, 0) is 5 hexes from the new hex.
    assert!(g.fog.is_visible(Hex::new(-7, 0)));
    assert!(g.test_rejection("play leap 0 0").contains("Ada has no 'leap' card in hand (hand: jab)"));
    // At 0 AP the turn ends by itself.
    let mut g = leap_game();
    g.test_set_ap(1, 1);
    g.test_act("play leap -2 0");
    assert_ne!(active_name(&g), "Ada");
}

#[test]
fn a_leap_passes_over_a_rock_a_ridge_and_a_unit() {
    let between = Hex::new(-1, 0);
    for terrain in [Terrain::Rock, Terrain::Ridge] {
        // The squad sees the target before the block is there: then the target is only remembered.
        let mut g = leap_game();
        g.test_set_terrain(between, terrain);
        g.refresh();
        assert_eq!(leaps(&g).contains(&"play leap -2 0".to_string()), g.sight(WEST) != Sight::Unseen);
        assert_ne!(g.sight(WEST), Sight::Unseen);
        g.test_act("play leap -2 0");
        assert_eq!(g.pos(g.test_entity(1)), WEST, "{terrain:?}");
    }
    let mut g = leap_game();
    g.test_place(2, between);
    g.test_act("play leap -2 0");
    assert_eq!(g.pos(g.test_entity(1)), WEST);
}

#[test]
fn the_legal_targets_are_the_free_hexes_at_distance_2() {
    let mut g = leap_game();
    let ring: BTreeSet<String> = g
        .map
        .iter()
        .map(|(h, _)| h)
        .filter(|h| h.distance(HERE) == 2)
        .map(|h| format!("play leap {} {}", h.q, h.r))
        .collect();
    assert_eq!(ring.len(), 12);
    assert_eq!(leaps(&g).into_iter().collect::<BTreeSet<_>>(), ring);
    for action in leaps(&g) {
        assert!(g.test_clone().test_act(&action).starts_with("Ada leaps to "));
    }
    // No action without AP or without the card. `go` never plays the card.
    g.test_act("go -2 0");
    assert_eq!(g.test_deck(1).hand, [Card::Leap, Card::Jab]);
    g.test_set_hand(1, &[Card::Jab]);
    assert!(leaps(&g).is_empty());
}

#[test]
fn a_leap_is_illegal_on_these_hexes() {
    let mut g = leap_game();
    g.test_set_terrain(Hex::new(0, -2), Terrain::Rock);
    g.test_set_terrain(Hex::new(2, -2), Terrain::Ridge);
    g.test_place(2, Hex::new(2, 0));
    g.fog = Fog::default();
    g.refresh();
    let before = (g.snapshot(), g.events().len());
    for (action, reason) in [
        ("play leap -1 0", "(-1, 0) is not exactly 2 hexes from Ada at (0, 0) (distance 1)"),
        ("play leap -3 0", "(-3, 0) is not exactly 2 hexes from Ada at (0, 0) (distance 3)"),
        ("play leap 0 0", "(0, 0) is not exactly 2 hexes from Ada at (0, 0) (distance 0)"),
        ("play leap 0 -2", "(0, -2) is rock"),
        ("play leap 2 -2", "(2, -2) is a ridge: a leap cannot end on a ridge"),
        ("play leap 2 0", "(2, 0) is occupied by Brask"),
        ("play leap 40 0", "(40, 0) is off the map"),
    ] {
        assert!(!action_texts(&g).contains(&action.to_string()));
        assert!(g.test_rejection(action).contains(reason), "{action}: {}", g.test_rejection(action));
    }
    assert_eq!((g.snapshot(), g.events().len()), before);
    g.test_set_ap(1, 0);
    assert!(g.test_rejection("play leap -2 0").contains("Ada has 0 AP, a card needs 1"));
}

#[test]
fn a_leap_needs_a_hex_that_the_squad_has_seen() {
    // Rock on three sides of the target, so no squad unit sees it.
    let mut g = leap_game();
    g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
    g.test_set_terrain(Hex::new(-1, 1), Terrain::Rock);
    g.test_set_terrain(Hex::new(-2, 1), Terrain::Rock);
    // The terrain of the unseen hex is not in the text.
    g.test_set_terrain(WEST, Terrain::Ridge);
    g.fog = Fog::default();
    g.refresh();
    assert_eq!(g.sight(WEST), Sight::Unseen);
    let err = g.test_rejection("play leap -2 0");
    assert!(err.contains("(-2, 0) has not been seen yet"), "{err}");
    assert_no_terrain_words(&err);
}

#[test]
fn a_rejected_leap_does_not_name_a_unit_out_of_sight() {
    // The squad remembers the target; then an enemy stands on it out of sight.
    let mut g = leap_game();
    for h in [(-1, 0), (-1, 1), (-2, 1)] {
        g.test_set_terrain(Hex::new(h.0, h.1), Terrain::Rock);
    }
    g.refresh();
    assert_eq!(g.sight(WEST), Sight::Remembered);
    g.test_place(4, WEST);
    assert!(!g.in_sight(g.test_entity(4)));
    let err = g.test_rejection("play leap -2 0");
    assert!(err.contains("(-2, 0) is not in sight now, and it is not free") && !err.contains("Blightling"), "{err}");
}

#[test]
fn play_leap_parses_with_two_coordinates_only() {
    let action = Action::Leap { to: Hex::new(2, -1) };
    assert_eq!((action.to_string().as_str(), action.ap_cost()), ("play leap 2 -1", 1));
    for text in ["play leap 2 -1", "play leap (2, -1)"] {
        assert_eq!(Action::parse(text).unwrap(), action);
    }
    for text in ["play leap", "play leap 2", "play leap 2 -1 4", "play leap a b"] {
        assert!(Action::parse(text).unwrap_err().contains("Use 'play leap <q> <r>'"), "{text}");
    }
}

#[test]
fn a_leap_into_the_alert_range_wakes_a_dormant_enemy_and_stops_a_batch() {
    let mut g = leap_game();
    g.test_place(4, Hex::new(-5, 0));
    g.refresh();
    assert!(g.in_sight(g.test_entity(4)) && g.is_dormant(g.test_entity(4)));
    // Only the leaps to a hex within 4 hexes of the enemy have the mark.
    for info in g.legal_actions().into_iter().filter(|i| i.action.starts_with("play leap")) {
        let Ok(Action::Leap { to }) = Action::parse(&info.action) else { panic!("{}", info.action) };
        let wakes = to.distance(Hex::new(-5, 0)) <= Game::ALERT_RANGE;
        assert_eq!(info.warning.as_deref(), wakes.then_some("[wakes Blightling a]"), "{}", info.action);
        assert_eq!(info.description.ends_with(" [wakes Blightling a]"), wakes);
    }
    let watch = g.batch_watch();
    g.test_act("play leap -2 0");
    assert!(!g.is_dormant(g.test_entity(4)));
    assert!(g.test_event_texts().contains(&"Blightling a [4] at (-5, 0) notices the squad and starts hunting."));
    assert_eq!(g.batch_stop_reason(&watch).unwrap(), "enemy woke: Blightling a [4]");
}

#[test]
fn the_hand_rules_count_a_leap() {
    // An awake enemy near: the HAND NOTE has the leap, and the end of the turn discards it.
    let mut g = leap_game();
    g.test_place(4, Hex::new(-4, 0));
    g.test_wake(4);
    g.refresh();
    g.test_set_awake_enemy_at_turn_start(true);
    let note = &g.action_notes()[0];
    let start = "HAND NOTE: at end of turn these cards would be discarded (Blightling a [4] is awake, 4 hexes away): leap, jab";
    assert!(note.starts_with(start), "{note}");
    assert!(!note.contains("leap needs"), "{note}");
    // Next to Ada, so that the rocks do not hide the enemy.
    g.test_place(4, Hex::new(-1, 0));
    for h in g.leap_hexes(g.test_entity(1)) {
        g.test_set_terrain(h, Terrain::Rock);
    }
    g.refresh();
    let note = &g.action_notes()[0];
    assert!(note.contains("leap needs a free seen hex exactly 2 hexes away"), "{note}");
    g.test_act("end_turn");
    assert_eq!(g.test_deck(1).discard, [Card::Leap, Card::Jab]);
}

#[test]
fn games_with_leaps_are_deterministic() {
    let run = |seed: u64| {
        let mut squad = Game::basic_squad();
        for member in &mut squad {
            member.upgrades = vec![Upgrade::Springs];
        }
        let mut g = Game::with_squad(seed, &squad).with_ship_upgrades(&ShipUpgrade::ALL);
        let mut pick = Rng::new(seed + 7);
        let mut done = Vec::new();
        for _ in 0..150 {
            if g.outcome().is_some() {
                break;
            }
            let legal: Vec<Action> = g.legal_actions_raw().into_iter().filter(|a| *a != Action::Extract).collect();
            let leap = legal.iter().filter(|a| matches!(a, Action::Leap { .. })).count();
            let wanted: Vec<Action> = if leap > 0 && pick.below(2) == 0 {
                legal.into_iter().filter(|a| matches!(a, Action::Leap { .. })).collect()
            } else {
                legal
            };
            let action = wanted[(pick.next_u64() % wanted.len() as u64) as usize].clone();
            g.act(&action).unwrap();
            done.push(action);
        }
        (g.snapshot(), g.events().to_vec(), done)
    };
    for seed in 1..=4 {
        let (a, b) = (run(seed), run(seed));
        assert_eq!((&a.0, &a.1), (&b.0, &b.1));
        assert!(a.2.iter().any(|x| matches!(x, Action::Leap { .. })), "seed {seed}");
    }
}

// ----- The seismograph -----

#[test]
fn the_seismograph_adds_only_the_hex_of_the_apex() {
    for seed in 1..=5 {
        let plain = Game::new(seed);
        let g = Game::new(seed).with_ship_upgrades(&[ShipUpgrade::Seismograph]);
        let at = g.pos(g.test_entity(APEX_ID));
        let (without, with) = (plain.snapshot(), g.snapshot());
        assert!(without["apex"]["sign"].get("pos").is_none(), "{}", without["apex"]);
        assert_eq!(with["apex"]["sign"]["pos"], serde_json::json!({ "q": at.q, "r": at.r }));
        // The rest is the same: the tiles with their fog, the units, the signs and the number of hidden enemies.
        let mut rest = with.clone();
        rest["apex"]["sign"].as_object_mut().unwrap().remove("pos");
        assert_eq!(rest, without);
        let line = |g: &Game| lines_with(g, "APEX SIGN: ").remove(0);
        assert_eq!(line(&g), format!("{}; seismograph: at {at}", line(&plain)));
    }
    // No sign, and no hex, for an apex in sight and after its death.
    let mut g = leap_game().with_ship_upgrades(&[ShipUpgrade::Seismograph]);
    g.test_place(APEX_ID, Hex::new(-5, 0));
    g.refresh();
    assert!(g.apex_sign().is_none() && !g.render_text_compact().contains("seismograph"));
    g.test_damage(APEX_ID, 99);
    assert!(g.apex_sign().is_none() && !g.render_text_compact().contains("seismograph"));
}

#[test]
fn go_accepts_the_seismograph_hex() {
    for seed in 1..=10 {
        let mut g = Game::new(seed).with_ship_upgrades(&[ShipUpgrade::Seismograph]);
        let at = g.apex_sign().unwrap().pos.unwrap();
        assert_eq!(g.sight(at), Sight::Unseen);
        let go = format!("go {} {}", at.q, at.r);
        let start = g.pos(g.test_entity(1));
        let msg = g.test_act(&go);
        // Without the upgrade, the hex is a normal unseen hex: the same walk, so `go` does not tell where the apex is.
        assert_eq!(Game::new(seed).test_act(&go), msg);
        assert!(msg.starts_with(&format!("Ada goes toward {at}: ")), "{msg}");
        assert_ne!(g.pos(g.test_entity(1)), start);
    }
}

// ----- Texts -----

#[test]
fn the_blight_line_names_the_first_round_of_the_rise() {
    let mut g = leap_game();
    let rest = "mutation of a squad unit = blight + 2 per own kill + 3 per absorbed pod; a unit turns into an enemy at mutation 15)";
    while g.round() <= 6 {
        let start = if g.round() < 6 {
            "BLIGHT 0/15 (starts to rise in round 6, then rises each round; "
        } else {
            "BLIGHT 1/15 (rises each round; "
        };
        let text = g.render_text();
        let first = text.lines().next().unwrap();
        assert!(first.ends_with(&format!("{start}{rest}")), "round {}: {first}", g.round());
        g.test_act("end_turn");
    }
}

#[test]
fn a_level_above_the_carapace_has_no_carapace_note() {
    for (carapace, notes) in [(0, [false; 3]), (1, [true, false, false]), (3, [true; 3])] {
        for (level, note) in (1..).zip(notes) {
            assert_eq!(!Game::carapace_level_note(level, carapace).is_empty(), note, "{level} {carapace}");
        }
    }
    let mut g = leap_game();
    g.test_set_blight(6);
    g.update_mutation_level(g.test_entity(1));
    let texts = g.test_event_texts();
    let event = |start: &str| *texts.iter().find(|t| t.starts_with(start)).unwrap_or_else(|| panic!("{texts:?}"));
    let note = "(level effect, not the bonus: its hits now ignore 1 carapace point of the apex)";
    assert!(event("Ada reaches mutation level 1").contains(note));
    assert!(!event("Ada reaches mutation level 2").contains("carapace"));
}

#[test]
fn the_hunt_of_an_apex_out_of_sight_has_the_reason_and_no_position() {
    let mut g = leap_game();
    let e = g.test_entity(APEX_ID);
    assert!(!g.in_sight(e));
    g.wake(e, "is hit");
    assert_eq!(g.test_event_texts().last(), Some(&"The Brassback is hit and starts hunting (out of sight)."));
    // A squad unit comes near behind a wall.
    let mut g = leap_game();
    for r in -9..=12 {
        g.test_set_terrain(Hex::new(-4, r), Terrain::Rock);
    }
    g.test_place(APEX_ID, Hex::new(-6, 0));
    g.test_act("play leap -2 0");
    let texts = g.test_event_texts();
    let event = texts.iter().find(|t| t.contains("starts hunting")).unwrap();
    assert_eq!(*event, "The Brassback notices the squad and starts hunting (out of sight).");
}

#[test]
fn steam_heart_says_when_its_two_effects_start() {
    assert_eq!(
        Bonus::Heart.effect(),
        "+1 max AP (UNITS shows it at once; the unit gets the extra AP from its next turn); -2 speed at once (speed \
         sets only the turn order, which changes from the next round)"
    );
}
