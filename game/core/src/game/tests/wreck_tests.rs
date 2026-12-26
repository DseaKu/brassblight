//! Tests of slice 9: the wrecks (placement, text, JSON, map), `go` to a wreck, `salvage`, the cards
//! harpoon and patch, and the limits of aim. The balance numbers are in `apex_tests`.

use super::*;
use crate::wreck::{WRECK_MAX_DISTANCE, WRECK_MIN_DISTANCE, WRECK_SPACING};

const WEST: Hex = Hex::new(-6, 0);

/// `open_game` (plain map, no enemy near, Ada active) with one harpoon wreck at `at` and no supply caches.
fn wreck_game(at: Hex) -> Game {
    let mut g = open_game();
    g.caches.clear();
    g.wrecks = vec![Wreck { pos: at, content: Card::Harpoon, salvaged: false }];
    g
}

/// `open_game` with the apex, asleep, at `at`.
fn apex_game(at: Hex) -> Game {
    let mut g = Game::test_without_spitters(1);
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    g.test_place(APEX_ID, at);
    g
}

fn hp(g: &Game, id: u32) -> u32 {
    g.vitals(g.test_entity(id)).hp
}

// ----- Placement -----

#[test]
fn wrecks_obey_the_placement_rules() {
    let mut different = BTreeSet::new();
    for seed in 1..=20 {
        let g = Game::new(seed);
        let wrecks = g.wrecks();
        assert_eq!(wrecks.len(), 3, "seed {seed}");
        assert_eq!(wrecks, Game::new(seed).wrecks(), "seed {seed}: the same seed gives the same wrecks");
        let flat = g.map.bfs(ORIGIN, |h| g.map.is_passable(h) && !g.map.is_high(h));
        for (i, w) in wrecks.iter().enumerate() {
            let d = w.pos.distance(ORIGIN);
            assert!((WRECK_MIN_DISTANCE..=WRECK_MAX_DISTANCE).contains(&d) && (5..=8).contains(&d), "seed {seed}: {w:?}");
            assert!(g.map.is_passable(w.pos) && !g.map.is_high(w.pos), "seed {seed}: {w:?}");
            assert!(flat.contains_key(&w.pos), "seed {seed}: no path without climbs to {w:?}");
            assert_eq!(g.unit_at(w.pos), None, "seed {seed}: {w:?}");
            assert!(wrecks[..i].iter().all(|x| x.pos.distance(w.pos) >= WRECK_SPACING), "seed {seed}: {wrecks:?}");
            assert!(!w.salvaged);
        }
        let count = |c: Card| wrecks.iter().filter(|w| w.content == c).count();
        assert_eq!((count(Card::Harpoon), count(Card::Patch)), (2, 1), "seed {seed}");
        different.insert(format!("{wrecks:?}"));
    }
    assert_eq!(different.len(), 20);
}

/// `mutation_tests::setup_of_seeds_1_to_5_is_unchanged` has the values of the map, the Blightlings,
/// the hands and the next value of the rng from before slice 7. Here: the apex, whose rng is separate.
#[test]
fn wrecks_do_not_change_the_apex() {
    for seed in 1..=5 {
        let g = Game::new(seed);
        let mut rng = apex::apex_rng(seed);
        let taken: BTreeSet<Hex> = (1..=9).map(|id| g.pos(g.test_entity(id))).collect();
        assert_eq!(g.pos(g.test_entity(APEX_ID)), apex::spawn_hex(&g.map, &taken, &mut rng), "seed {seed}");
        assert_eq!(g.apex_rng.clone().next_u64(), rng.next_u64(), "seed {seed}");
        assert_eq!(g.offer_rng.clone().next_u64(), Rng::new(seed ^ Game::OFFER_SEED).next_u64(), "seed {seed}");
    }
}

// ----- Text, JSON and map -----

#[test]
fn the_state_shows_the_wrecks_from_the_start() {
    let mut g = open_game();
    g.wrecks = vec![
        Wreck { pos: WEST, content: Card::Harpoon, salvaged: false },
        Wreck { pos: Hex::new(0, 8), content: Card::Patch, salvaged: false },
        Wreck { pos: Hex::new(5, -2), content: Card::Harpoon, salvaged: true },
    ];
    let line = "WRECKS: (-6, 0) harpoon, 6 hexes W of Ada [1]; (0, 8) patch, 7 hexes SE of Cog [3]; (5, -2) salvaged";
    assert_eq!(lines_with(&g, "WRECKS: "), [line]);
    assert!(g.render_text_compact().lines().any(|l| l == line));
    assert_eq!(
        g.snapshot()["wrecks"],
        serde_json::json!([
            { "pos": { "q": -6, "r": 0 }, "content": "harpoon", "salvaged": false },
            { "pos": { "q": 0, "r": 8 }, "content": "patch", "salvaged": false },
            { "pos": { "q": 5, "r": -2 }, "content": "harpoon", "salvaged": true },
        ])
    );
    // The map: W also on an unseen hex, not on a salvaged wreck; a unit in sight hides it.
    assert_eq!(g.sight(WEST), Sight::Unseen);
    assert_eq!([WEST, Hex::new(0, 8), Hex::new(5, -2)].map(|h| g.map_glyph(h)), ['W', 'W', '.']);
    // An enemy out of sight on the wreck does not hide the W.
    g.test_place(4, WEST);
    assert_eq!(g.map_glyph(WEST), 'W');
    g.test_place(4, Hex::new(12, -12));
    g.test_place(1, WEST);
    assert_eq!(g.map_glyph(WEST), '1');
    assert!(lines_with(&g, "WRECKS: ")[0].starts_with("WRECKS: (-6, 0) harpoon, Ada [1] stands on it; "));
    // The legend and the rules.
    let text = g.render_text();
    assert!(text.contains("   W wreck, not salvaged"), "{text}");
    assert!(text.contains("\nWRECK SALVAGE: 3 crashed mechs") && text.contains("salvage = 1 AP, squad only"), "{text}");
}

// ----- go -----

#[test]
fn go_walks_to_an_unseen_wreck() {
    let mut g = wreck_game(WEST);
    assert_eq!(g.sight(WEST), Sight::Unseen);
    let msg = g.test_act("go -6 0");
    assert!(msg.starts_with("Ada goes toward (-6, 0): 3 steps, now at (-3, 0), AP left: 0."), "{msg}");
    // The blight warnings still use only known hexes.
    let g = wreck_game(WEST);
    assert!(!g.go_reachable().contains_key(&WEST));

    // A salvaged wreck is a normal unseen hex: the same walk.
    let mut g = wreck_game(WEST);
    g.wrecks[0].salvaged = true;
    assert_eq!(g.test_act("go -6 0"), msg);
}

#[test]
fn hidden_terrain_does_not_change_the_way_to_a_wreck() {
    let at = Hex::new(-8, 0);
    let plan = |g: &Game| g.go_path(at).expect("a path");
    let g = wreck_game(at);
    let before = plan(&g);
    assert_eq!((before.len(), before.last()), (8, Some(&at)));
    let unseen: Vec<Hex> = before.iter().copied().filter(|h| g.sight(*h) == Sight::Unseen).collect();
    assert!(unseen.len() >= 2, "{unseen:?}");
    for terrain in [Terrain::Rock, Terrain::Ridge, Terrain::Scrub] {
        for h in &unseen {
            let mut g = wreck_game(at);
            g.test_set_terrain(*h, terrain);
            assert_eq!(g.sight(*h), Sight::Unseen);
            assert_eq!(plan(&g), before, "{terrain:?} on {h}");
        }
    }
    // Known terrain counts: the path goes around a rock in sight.
    let mut g = wreck_game(at);
    g.test_set_terrain(before[1], Terrain::Rock);
    assert!(!plan(&g).contains(&before[1]));
}

#[test]
fn a_walk_to_a_wreck_does_not_enter_a_rock_that_comes_into_sight() {
    // A wall of rock on q = -6 between Ada at (-4, 0) and the wreck. The squad has not seen it yet.
    let at = Hex::new(-8, 0);
    let mut g = wreck_game(at);
    g.test_place(1, Hex::new(-4, 0));
    let wall: Vec<Hex> = g.map.iter().map(|(h, _)| h).filter(|h| h.q == -6).collect();
    for h in wall {
        g.map.set(h, Terrain::Rock);
    }
    g.fog = Fog::default();
    let path = g.go_path(at).expect("a path through the unseen wall");
    assert!(path.iter().any(|h| h.q == -6), "{path:?}");
    // The first step shows the wall: the walk goes on along it, and the unit does not enter the rock.
    let msg = g.test_act("go -8 0");
    assert!(msg.contains("3 steps, ") && msg.contains(" The route changed: new ground came into sight. Whole route: "), "{msg}");
    assert!(msg.ends_with(" Stopped: out of AP."), "{msg}");
    assert!(g.pos(g.test_entity(1)).q > -6);
}

// ----- salvage -----

#[test]
fn salvage_gives_two_cards_and_discards_the_hand() {
    let mut g = wreck_game(WEST);
    g.test_place(1, WEST);
    g.test_set_piles(1, &[Card::Brace], &[Card::Aim, Card::Jab], &[]);
    let info = info_for(&g, "salvage");
    assert_eq!((info.ap_cost, info.hit_chance), (1, None));
    assert!(info.description.contains("discard the hand (aim, jab), then take harpoon, harpoon"), "{}", info.description);
    let rng = g.rng.clone().next_u64();
    let msg = g.test_act("salvage");
    assert_eq!(
        msg,
        "Ada salvages the wreck at (-6, 0): new cards in hand: harpoon, harpoon; discarded: aim, jab; +2 minerals. \
         Squad minerals: 2. AP left: 2."
    );
    assert_eq!(g.test_event_texts().last(), Some(&msg.as_str()));
    let deck = g.test_deck(1);
    assert_eq!((deck.hand.as_slice(), deck.discard.as_slice()), (&[Card::Harpoon; 2][..], &[Card::Aim, Card::Jab][..]));
    assert_eq!(deck.all_cards(), [Card::Aim, Card::Brace, Card::Jab, Card::Harpoon, Card::Harpoon]);
    assert!(g.wrecks()[0].salvaged);
    assert_eq!(g.rng.clone().next_u64(), rng, "no random value");
    // The second time on the same hex, also for another unit.
    assert!(!action_texts(&g).contains(&"salvage".to_string()));
    assert!(g.test_rejection("salvage").contains("the wreck at (-6, 0) is already salvaged"));
    // The normal hand rules: with no awake enemy in sight the unit keeps the new cards.
    g.test_act("end_turn");
    assert_eq!(g.test_deck(1).hand, [Card::Harpoon; 2]);
}

#[test]
fn salvage_needs_a_wreck_and_ap() {
    let mut g = wreck_game(WEST);
    assert!(g.test_rejection("salvage").contains("Ada at (0, 0) is not on a wreck"));
    g.test_place(1, WEST);
    g.test_set_ap(1, 0);
    let err = g.test_rejection("salvage");
    assert!(err.contains("Ada has 0 AP, a salvage needs 1") && !err.contains("not on a wreck"), "{err}");
    assert!(!g.wrecks()[0].salvaged);
    // An enemy on a wreck cannot salvage it.
    g.test_place(1, ORIGIN);
    g.test_place(4, WEST);
    g.test_make_active(4);
    assert!(!g.legal_actions_raw().contains(&Action::Salvage));
    assert!(Action::parse("salvage 1 2").unwrap_err().contains("salvage takes no arguments"));
}

// ----- harpoon -----

#[test]
fn harpoon_ignores_the_carapace_within_3_hexes() {
    let mut g = apex_game(Hex::new(-3, 0));
    assert_eq!(g.mutation(g.test_entity(1)), Some(0));
    g.test_set_hand(1, &[Card::Harpoon, Card::Harpoon]);
    let info = info_for(&g, "play harpoon 10");
    assert!(info.description.contains("4 damage (ignores the carapace), 55% to hit (base 75, distance -20)"), "{}", info.description);
    assert_eq!((info.ap_cost, info.hit_chance), (1, Some(55)));
    g.test_force_rolls(&[0]);
    let msg = g.test_act("play harpoon 10");
    assert!(msg.starts_with("Ada harpoons Brassback [10]: 55% to hit"), "{msg}");
    assert!(msg.contains(&format!("HIT for 4 damage (ignores the carapace). Brassback HP {}/{APEX_HP}.", APEX_HP - 4)), "{msg}");
    assert_eq!((hp(&g, APEX_ID), g.test_deck(1).discard.last()), (APEX_HP - 4, Some(&Card::Harpoon)));
    // A miss does nothing.
    g.test_force_rolls(&[99]);
    assert!(g.test_act("play harpoon 10").contains("MISS"));
    assert_eq!(hp(&g, APEX_ID), APEX_HP - 4);

    // Distance 4: too far, also for Ada with range 4. The card stays in the hand.
    let mut g = apex_game(Hex::new(-4, 0));
    g.test_set_hand(1, &[Card::Harpoon]);
    let err = g.test_rejection("play harpoon 10");
    assert!(err.contains("Brassback [10] is out of range of the harpoon (distance 4, harpoon range 3)"), "{err}");
    assert_eq!(g.test_deck(1).hand, [Card::Harpoon]);
    assert!(g.test_rejection("play harpoon").contains("harpoon needs a target: 'play harpoon <unit id>'"));
    assert!(g.test_rejection("play harpoon 2").contains("Brask [2] is on your side"));
    assert!(g.test_rejection("play harpoon 4").contains("no living unit in sight has id 4"));
    // On a Blightling: 4 damage, no note, and aim counts.
    let mut g = open_game();
    g.test_place(4, Hex::new(-2, 0));
    g.test_set_hand(1, &[Card::Aim, Card::Harpoon]);
    g.test_act("play aim");
    g.test_force_rolls(&[0]);
    let msg = g.test_act("play harpoon 4");
    assert!(msg.contains("aim +20") && msg.contains("HIT for 4 damage. Blightling a HP 8/12."), "{msg}");
    assert!(!g.test_deck(1).aimed);
}

// ----- patch -----

#[test]
fn patch_heals_this_unit_or_an_adjacent_one() {
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Patch, Card::Patch]);
    g.test_set_hp(1, 3);
    g.test_set_hp(2, 8);
    let plays: Vec<String> = action_texts(&g).into_iter().filter(|a| a.starts_with("play")).collect();
    assert_eq!(plays, ["play patch 1", "play patch 2"], "Cog has full HP");
    assert_eq!(info_for(&g, "play patch 2").description, "Patch Brask [2]: +2 HP (HP 8/10 now).");
    assert_eq!(g.test_act("play patch 1"), "Ada plays Patch on Ada [1]: +4 HP. Ada HP 7/10. AP left: 2.");
    // The limit is the max HP.
    assert_eq!(g.test_act("play patch 2"), "Ada plays Patch on Brask [2]: +2 HP. Brask HP 10/10. AP left: 1.");
    assert_eq!((hp(&g, 1), hp(&g, 2)), (7, 10));
    assert_eq!(g.test_deck(1).discard[..], [Card::Patch; 2]);
}

#[test]
fn patch_rejections() {
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Patch]);
    assert!(g.test_rejection("play patch 2").contains("Brask [2] has full HP (10/10)"));
    assert!(g.test_rejection("play patch").contains("patch needs a target: 'play patch <unit id>'"));
    // An enemy, hurt and adjacent.
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hp(4, 5);
    assert!(g.test_rejection("play patch 4").contains("Blightling a [4] is an enemy: patch works only on squad units"));
    // An enemy out of sight is like an unknown id.
    assert!(g.test_rejection("play patch 5").contains("no living unit in sight has id 5"));
    // Distance 2.
    g.test_place(2, Hex::new(2, 0));
    g.test_set_hp(2, 5);
    let err = g.test_rejection("play patch 2");
    assert!(err.contains("Brask [2] is not adjacent (distance 2)") && !err.contains("full HP"), "{err}");
    assert_eq!((g.test_deck(1).hand.as_slice(), hp(&g, 2), hp(&g, 4)), (&[Card::Patch][..], 5, 5));
}

// ----- aim -----

#[test]
fn aim_needs_an_enemy_in_sight_and_ap_for_a_hit_after_it() {
    use Card::{Aim, Brace, Harpoon, Jab, Patch};
    let mut g = open_game();
    g.test_set_hand(1, &[Aim]);
    let err = g.test_rejection("play aim");
    assert!(err.contains("aim needs an enemy in sight") && !err.contains(" AP: "), "{err}");
    // Blightling a is in attack range, but not in range of a jab or harpoon.
    g.test_place(4, Hex::new(-4, 0));
    let no_card = |ap: u32| Some(format!("Ada has {ap} AP: aim and an attack need 3, and Ada holds no jab or harpoon"));
    let too_far = |ap: u32| {
        Some(format!("Ada has {ap} AP: aim and an attack need 3, and no enemy is in range of the jab or harpoon in the hand"))
    };
    for (hand, ap, why) in [
        (&[Aim][..], 3, None),
        (&[Aim, Brace], 3, None),
        (&[Aim], 2, no_card(2)),
        (&[Aim, Brace], 2, no_card(2)),
        (&[Aim, Aim], 2, no_card(2)),
        (&[Aim, Patch], 2, no_card(2)),
        (&[Aim], 1, no_card(1)),
        (&[Aim, Jab], 3, None),
        (&[Aim, Harpoon], 3, None),
        (&[Aim, Jab], 2, too_far(2)),
        (&[Aim, Harpoon], 2, too_far(2)),
        (&[Aim, Jab], 1, too_far(1)),
        (&[Aim], 0, Some("Ada has 0 AP, a card needs 1".to_string())),
    ] {
        let mut g = g.test_clone();
        g.test_set_hand(1, hand);
        g.test_set_ap(1, ap);
        let case = format!("{hand:?} {ap}");
        assert_eq!(action_texts(&g).contains(&"play aim".to_string()), why.is_none(), "{case}");
        let Some(why) = why else {
            g.test_act("play aim");
            assert!(g.test_deck(1).aimed && g.active_ap() == Some((ap - 1, 3)), "{case}");
            continue;
        };
        let err = g.test_rejection("play aim");
        assert!(err.contains(&why) && !err.contains("in sight"), "{case}: {err}");
        assert_eq!((g.test_deck(1).hand.as_slice(), g.active_ap()), (hand, Some((ap, 3))), "{case}");
        assert!(!g.test_deck(1).aimed);
    }
    let text = Card::Aim.rules_text();
    let rule = "only with a target now, from this hex: an enemy in attack range and 3 AP or more, or an enemy in range of a \
                jab or harpoon in the hand and 2 AP or more. To move first, move and then play aim: the AP cost is the same.";
    assert!(text.ends_with(rule), "{text}");
}
