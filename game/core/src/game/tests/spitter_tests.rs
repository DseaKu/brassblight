//! Tests of slice 30: the Spitters (placement, fog, threats, wake rules, kill, trap), and `play aim` only with a
//! target now.

use super::*;
use crate::spitter::{SPITTER_MAX_DISTANCE, SPITTER_MIN_SQUAD_DISTANCE};

const S: u32 = 11;
const T: u32 = 12;

/// A plain map with Ada (active) at (0, 0), Spitter s at `at`, Brask and Cog 4 hexes to the east, and the Blightlings
/// far in the east. No apex and no Spitter t.
fn spitter_game(at: Hex) -> Game {
    let mut g = Game::new(1);
    g.test_remove(APEX_ID);
    g.test_remove(T);
    g.tracks = Tracks::default();
    g.test_clear_map();
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    g.test_place(2, Hex::new(4, 0));
    g.test_place(3, Hex::new(4, 1));
    g.test_place(S, at);
    assert_eq!(active_name(&g), "Ada");
    g
}

/// `spitter_game` with an awake Spitter s on (-3, 0). Blightling a stands on (-2, 0) and has acted already, so the
/// Spitter cannot step nearer to Ada: it attacks from 3 hexes away.
fn spitter_at_3() -> Game {
    let mut g = spitter_game(Hex::new(-3, 0));
    g.test_place(4, Hex::new(-2, 0));
    assert!(!g.is_dormant(g.test_entity(S)));
    g
}

/// Ends the turns of Ada and Cog, so that Spitter s acts. Returns the new event texts.
fn spitter_turn(g: &mut Game) -> Vec<String> {
    let first = g.events().len();
    g.test_act("end_turn");
    g.test_act("end_turn");
    assert_eq!(active_name(g), "Brask");
    g.events()[first..].iter().map(|e| e.text.clone()).collect()
}

fn spitter_line(g: &Game) -> String {
    let text = g.render_text();
    text.lines().find(|l| l.starts_with("  Spitter s [11] at ")).expect("a THREATS line").to_string()
}

// ----- Placement and values -----

#[test]
fn spitters_have_the_values_of_the_table() {
    let g = Game::new(1);
    let values = |id: u32| {
        let e = g.test_entity(id);
        let s = g.stats(e);
        (g.unit(e).name.as_str(), g.glyph(e), s.max_hp, s.damage, s.range, s.speed, s.max_ap)
    };
    assert_eq!(values(S), ("Spitter s", 's', 8, 3, 3, 4, 3));
    assert_eq!(values(T), ("Spitter t", 't', 8, 3, 3, 3, 3));
    // The other glyphs stay.
    let glyphs: String = (4..=APEX_ID).map(|id| g.glyph(g.test_entity(id))).collect();
    assert_eq!(glyphs, "abcdefA");
    let mut g = Game::new(1);
    g.turn_pilot(g.test_entity(1));
    assert_eq!((g.glyph(g.test_entity(1)), g.test_name(g.test_entity(1))), ('X', "Turned Ada"));
}

#[test]
fn spitters_spawn_by_the_distance_rules_and_move_nothing_else() {
    let squad = Game::basic_squad();
    for planet in Planet::ALL {
        let mut spots = BTreeSet::new();
        for seed in 1..=200 {
            let case = format!("{planet}, seed {seed}");
            let g = Game::on_planet(seed, planet, &squad);
            let old = Game::build(seed, planet, &squad, false);
            let at = |g: &Game, id: u32| g.pos(g.test_entity(id));
            for id in 1..=APEX_ID {
                assert_eq!(at(&g, id), at(&old, id), "{case}: unit {id}");
            }
            assert!(g.map.iter().eq(old.map.iter()), "{case}");
            assert_eq!((g.wrecks(), g.caches(), g.pods()), (old.wrecks(), old.caches(), old.pods()), "{case}");
            assert!((1..=3).all(|id| g.test_deck(id) == old.test_deck(id)), "{case}");
            assert_eq!(g.rng.clone().next_u64(), old.rng.clone().next_u64(), "{case}");
            assert!(old.entity_by_id(S).is_none() && old.entity_by_id(T).is_none());

            let reachable = g.map.bfs(ORIGIN, |h| g.map.is_passable(h));
            for id in [S, T] {
                let h = at(&g, id);
                assert!(g.map.is_passable(h) && reachable.contains_key(&h), "{case}: {h}");
                assert!(h.distance(ORIGIN) <= SPITTER_MAX_DISTANCE, "{case}: {h}");
                assert!(Game::SQUAD_START.iter().all(|s| s.distance(h) >= SPITTER_MIN_SQUAD_DISTANCE), "{case}: {h}");
                assert!(g.units.iter().filter(|e| g.pos(**e) == h).count() == 1, "{case}: {h}");
                assert!(!g.is_open_wreck(h) && !g.is_open_cache(h) && !g.is_full_pod(h), "{case}: {h}");
                assert!(g.is_dormant(g.test_entity(id)) && !g.in_sight(g.test_entity(id)), "{case}: {h}");
                spots.insert(h);
            }
            assert!(!g.enemy_in_sight(), "{case}");
        }
        assert!(spots.len() > 20, "{planet}: {spots:?}");
    }
    assert_eq!((SPITTER_MAX_DISTANCE, SPITTER_MIN_SQUAD_DISTANCE), (7, 6));
}

#[test]
fn the_texts_describe_the_spitters_but_not_a_hidden_one() {
    for seed in 1..=20 {
        let g = Game::new(seed);
        let text = g.render_text();
        assert!(
            text.contains(
                "\nSPITTER: 2 of the enemies are Spitters (map 's' and 't'): each has 8 HP and attacks a squad unit up to 3 hexes \
                 away for 3 damage. Cover (-25) and distance (-10 per hex beyond the first) lower its hit chance.\n"
            ),
            "{text}"
        );
        assert!(text.contains("\nENEMIES: 9 remain (goal: "), "{text}");
        assert!(g.test_event_texts()[0].contains("6 Blightlings and 2 Spitters lurk"), "{:?}", g.test_event_texts());
        for text in [&text, &g.render_text_compact(), &g.test_event_texts().join("\n"), &g.snapshot().to_string()] {
            assert!(!text.contains("Spitter s") && !text.contains("Spitter t"), "seed {seed}: {text}");
        }
    }
    // Hidden, 6 hexes from Ada: a sign with the direction and the band, as for a Blightling.
    let g = spitter_game(Hex::new(-6, 0));
    assert_eq!(lines_with(&g, "SIGNS: "), ["SIGNS: Ada [1] senses movement to the W, 4-6 hexes away"]);
    // In sight: the map, UNITS and the legend.
    let g = spitter_game(Hex::new(-5, 0));
    assert_eq!(g.map_glyph(Hex::new(-5, 0)), 's');
    let text = g.render_text();
    assert!(text.contains("  [11] Spitter s    Enemy map 's' at (-5, 0)"), "{text}");
    assert!(text.contains("s t Spitters in sight (id 11, 12)") && g.render_text_compact().contains("   s t Spitters   "));
}

// ----- The attack -----

#[test]
fn an_awake_spitter_attacks_from_3_hexes_and_threats_says_so() {
    let mut g = spitter_at_3();
    let hit = "55% to hit (base 75, distance -20)";
    let line = spitter_line(&g);
    assert_eq!(line, format!("  Spitter s [11] at (-3, 0): will attack Ada [1]: {hit}, 3 damage."));
    g.test_force_rolls(&[0]);
    let texts = spitter_turn(&mut g);
    let expected = format!("Spitter s attacks Ada [1]: {hit}, roll 0, HIT for 3 damage. Ada HP 7/10. AP left: 1.");
    assert!(texts.contains(&expected), "{texts:?}");

    // With a free way it first steps nearer, and THREATS names the step.
    let mut g = spitter_game(Hex::new(-3, 0));
    let line = spitter_line(&g);
    assert!(line.contains(": will move to (-2, 0), then attack Ada [1]: 65% to hit (base 75, distance -10), 3 damage"), "{line}");
    g.test_force_rolls(&[99]);
    let texts = spitter_turn(&mut g);
    assert!(texts.iter().any(|t| t.starts_with("Spitter s attacks Ada [1]: 65% to hit")), "{texts:?}");
}

#[test]
fn a_spitter_does_not_attack_from_4_hexes() {
    // It has 2 AP left, so it cannot step and attack: it walks.
    let mut g = spitter_game(Hex::new(-4, 0));
    g.test_make_active(S);
    g.test_set_ap(S, 2);
    assert!(!g.legal_actions_raw().iter().any(|a| matches!(a, Action::Attack { .. })), "{:?}", g.legal_actions_raw());
    assert!(matches!(ai::choose_action(&g), Action::Move { .. }));
    // One step nearer it attacks.
    g.test_place(S, Hex::new(-3, 0));
    assert_eq!(ai::choose_action(&g), Action::Attack { target: 1 });

    // Its way is closed: no attack in the whole turn, and THREATS says it.
    let mut g = spitter_game(Hex::new(-4, 0));
    g.test_place(4, Hex::new(-3, 0));
    let line = spitter_line(&g);
    assert_eq!(line, "  Spitter s [11] at (-4, 0): no squad unit in range 3; it walks toward the nearest squad unit.");
}

#[test]
fn cover_lowers_the_hit_chance_of_a_spitter() {
    let mut g = spitter_at_3();
    let open = g.hit_chance(g.test_entity(S), g.test_entity(1));
    g.test_set_terrain(ORIGIN, Terrain::Scrub);
    let cover = g.hit_chance(g.test_entity(S), g.test_entity(1));
    assert_eq!((open.chance, cover.chance, cover.cover), (55, 30, COVER_SCRUB));
    let line = spitter_line(&g);
    assert!(line.contains("will attack Ada [1]: 30% to hit (base 75, cover -25, distance -20)"), "{line}");
    // A roll between the two chances: a miss in cover.
    g.test_force_rolls(&[40]);
    let texts = spitter_turn(&mut g);
    assert!(texts.iter().any(|t| t.starts_with("Spitter s attacks Ada [1]: ") && t.contains("roll 40, MISS")), "{texts:?}");
}

// ----- The rules of common enemies -----

#[test]
fn a_dormant_spitter_wakes_like_a_blightling() {
    let mut g = spitter_game(Hex::new(-5, 0));
    assert!(g.is_dormant(g.test_entity(S)));
    let line = spitter_line(&g);
    assert!(line.contains(": dormant, does nothing on its turn; it wakes when a squad unit comes within 4 hexes"), "{line}");
    // It does nothing on its turn.
    assert!(!spitter_turn(&mut g.test_clone()).iter().any(|t| t.contains("Spitter")));
    assert_eq!(info_for(&g, "move -1 0").warning.as_deref(), Some("[wakes Spitter s]"));
    g.test_act("move -1 0");
    let text = "Spitter s [11] at (-5, 0) notices the squad and starts hunting.";
    assert!(g.test_event_texts().contains(&text), "{:?}", g.test_event_texts());
    assert!(!g.is_dormant(g.test_entity(S)));

    // Damage wakes it too.
    let mut g = spitter_game(Hex::new(-4, 0));
    g.test_set_dormant(S);
    g.test_force_rolls(&[0]);
    g.test_act("attack 11");
    assert!(g.test_event_texts().contains(&"Spitter s [11] at (-4, 0) is hit and starts hunting."));
}

#[test]
fn a_kill_of_a_spitter_gives_bio_and_mutation() {
    let mut g = spitter_game(Hex::new(-4, 0));
    g.test_set_hp(S, 3);
    assert_eq!((g.materials().bio, g.kills(), g.mutation(g.test_entity(1))), (0, 0, Some(0)));
    g.test_force_rolls(&[0]);
    let msg = g.test_act("attack 11");
    assert!(msg.ends_with("HIT for 3 damage. Spitter s HP 0/8. AP left: 1."), "{msg}");
    assert!(g.test_event_texts().contains(&"Spitter s is destroyed."));
    assert_eq!((g.materials().bio, g.kills()), (1, 1));
    assert_eq!(g.mutation(g.test_entity(1)), Some(KILL_MUTATION));
    assert!(g.entity_by_id(S).is_none());
}

#[test]
fn an_awake_spitter_stops_march_and_repair_and_takes_the_hand() {
    let mut g = spitter_game(Hex::new(-5, 0));
    g.test_set_hp(1, 5);
    g.test_set_hand(1, &[Card::Brace]);
    // Dormant: only the march stops.
    assert!(g.test_rejection("march 0 5").contains("Spitter s [11]"));
    assert!(action_texts(&g).contains(&"repair".to_string()));
    g.test_wake(S);
    g.test_set_awake_enemy_at_turn_start(true);
    let err = g.test_rejection("repair");
    assert!(err.contains("Spitter s [11]"), "{err}");
    g.test_act("end_turn");
    let text = "Ada discards the unplayed hand (Spitter s [11] is awake, 5 hexes away): brace.";
    assert!(g.test_event_texts().contains(&text), "{:?}", g.test_event_texts());
}

#[test]
fn a_trap_stops_a_spitter() {
    let mut g = spitter_game(Hex::new(-5, 0));
    g.test_wake(S);
    g.test_set_items(1, &[Card::Trap]);
    g.test_act("play trap -1 0");
    let line = spitter_line(&g);
    assert!(line.ends_with("moves toward the squad up to (-2, 0), no attack [trap at (-1, 0) stops it]."), "{line}");
    let texts = spitter_turn(&mut g);
    assert!(texts.iter().any(|t| t.contains(" snaps: Spitter s [11] takes 6 damage. HP 2/8.")), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains("attacks")), "{texts:?}");
}

#[test]
fn games_with_spitters_are_deterministic() {
    let mut attacks = 0;
    for seed in 1..=6 {
        let run = || {
            let mut g = Game::new(seed);
            let mut pick = Rng::new(seed + 30);
            for _ in 0..200 {
                let legal: Vec<Action> =
                    g.legal_actions_raw().into_iter().filter(|a| !matches!(a, Action::Extract | Action::Escape)).collect();
                if legal.is_empty() {
                    break;
                }
                g.act(&legal[pick.below(legal.len() as u32) as usize]).unwrap();
            }
            (g.snapshot(), g.events().to_vec(), g.rng.clone().next_u64())
        };
        let (a, b) = (run(), run());
        assert_eq!(a, b, "seed {seed}");
        attacks += a.1.iter().filter(|e| e.text.starts_with("Spitter ") && e.text.contains(" attacks ")).count();
    }
    assert!(attacks > 0, "no Spitter attacked");
}

// ----- aim -----

/// `p3` in cycle 49: Ada with 2 AP and range 5 holds a jab, and the only enemy in sight is 6 hexes away.
#[test]
fn aim_is_not_legal_without_a_target_now() {
    let mut g = open_game();
    let ada = g.test_entity(1);
    g.world.get_mut::<Stats>(ada).unwrap().range = 5;
    g.test_place(4, Hex::new(-6, 0));
    // Brask sees the enemy.
    g.test_place(2, Hex::new(-1, 0));
    g.test_set_ap(1, 2);
    g.test_set_hand(1, &[Card::Aim, Card::Jab]);
    assert!(g.enemy_in_sight());
    assert!(!action_texts(&g).contains(&"play aim".to_string()));
    let before = g.snapshot();
    assert_eq!(
        g.test_rejection("play aim"),
        "'play aim' is not a legal action now: aim needs a target now: move into range first, then play aim (it costs the same \
         AP). Call the actions tool for the list."
    );
    assert_eq!(g.snapshot(), before);
    assert_eq!((g.test_deck(1).hand.as_slice(), g.active_ap()), (&[Card::Aim, Card::Jab][..], Some((2, 3))));

    // The enemy is in attack range, but only the jab fits in the AP.
    g.test_place(4, Hex::new(-5, 0));
    let err = g.test_rejection("play aim");
    assert!(err.contains("Ada has 2 AP: aim and an attack need 3, and no enemy is in range of the jab or harpoon"), "{err}");
}

#[test]
fn aim_is_legal_for_each_hit_with_a_target() {
    let aim = "play aim".to_string();
    // (hand, AP, the distance to the enemy that is the farthest one for this hit, the hit)
    for (hand, ap, reach, hit) in [
        (&[Card::Aim][..], 3, 4, "attack 4"),
        (&[Card::Aim, Card::Jab], 2, 1, "play jab 4"),
        (&[Card::Aim, Card::Harpoon], 2, 3, "play harpoon 4"),
        // Both cards: the harpoon has the longer range.
        (&[Card::Aim, Card::Jab, Card::Harpoon], 2, 3, "play harpoon 4"),
    ] {
        for distance in 1..=5 {
            let mut g = open_game();
            g.test_place(4, Hex::new(-distance, 0));
            g.test_set_hand(1, hand);
            g.test_set_ap(1, ap);
            let case = format!("{hand:?}, {ap} AP, distance {distance}");
            assert_eq!(action_texts(&g).contains(&aim), distance <= reach, "{case}");
            if distance > reach {
                g.test_rejection(&aim);
                continue;
            }
            assert_eq!(info_for(&g, &aim).warning, None, "{case}");
            assert_eq!(info_for(&g, &aim).description, Card::Aim.rules_text());
            g.test_act(&aim);
            assert!(g.test_act(hit).contains("aim +20"), "{case}");
        }
        // One AP less is too few.
        let mut g = open_game();
        g.test_place(4, Hex::new(-1, 0));
        g.test_set_hand(1, hand);
        g.test_set_ap(1, ap - 1);
        assert!(!action_texts(&g).contains(&aim), "{hand:?}");
    }
}

#[test]
fn aim_becomes_legal_after_a_move_into_range() {
    let aim = "play aim".to_string();
    // Brask (range 1) with a jab, 2 hexes from the enemy: a move, aim and the jab cost 3 AP.
    let mut g = open_game();
    g.test_act("end_turn");
    g.test_act("end_turn");
    assert_eq!(active_name(&g), "Brask");
    g.test_place(4, Hex::new(3, 0));
    g.test_set_hand(2, &[Card::Aim, Card::Jab]);
    assert!(!action_texts(&g).contains(&aim));
    assert!(g.test_rejection(&aim).contains("move into range first, then play aim"));
    g.test_act("move 2 0");
    assert!(action_texts(&g).contains(&aim));
    g.test_act(&aim);
    assert!(g.test_act("play jab 4").contains("aim +20"));
}
