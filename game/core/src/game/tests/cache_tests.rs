//! Tests of slice 18: the supply caches (placement, text, JSON, map), `go` to a cache, `search`, the cards
//! surge and bore, the perks boiler and barrel, and `ActionInfo::warning`. The numbers of the script `loot`
//! are in `apex_tests`.

use super::*;
use crate::cache::{BOILER_SPEED, CACHE_COUNT, CACHE_SPACING};

const HERE: Hex = Hex::new(0, 0);
const WEST: Hex = Hex::new(-6, 0);

fn cache(pos: Hex, content: CacheContent) -> Cache {
    Cache { pos, content, searched: false }
}

/// `open_game` (plain map, no enemy near, Ada active on (0, 0)) with one cache at `at` and no wrecks.
fn cache_game(at: Hex, content: CacheContent) -> Game {
    let mut g = open_game();
    g.wrecks.clear();
    g.caches = vec![cache(at, content)];
    g
}

/// A plain map on `planet` with the apex next to Ada, who is active and has these cards in hand.
fn bore_game(planet: Planet, hand: &[Card]) -> Game {
    let mut g = Game::on_planet(1, planet, &Game::basic_squad());
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    g.test_place(APEX_ID, Hex::new(-1, 0));
    g.test_set_hand(1, hand);
    g
}

fn unit_json(g: &Game, id: u32) -> serde_json::Value {
    g.snapshot()["units"].as_array().unwrap().iter().find(|u| u["id"] == id).expect("a unit in sight").clone()
}

fn hp(g: &Game, id: u32) -> u32 {
    g.vitals(g.test_entity(id)).hp
}

/// Ends turns until unit `id` is active again (also when it is active now).
fn next_turn_of(g: &mut Game, id: u32) {
    let name = g.unit(g.test_entity(id)).name.clone();
    for _ in 0..20 {
        g.test_act("end_turn");
        if active_name(g) == name {
            return;
        }
    }
    panic!("{name} gets no turn");
}

// ----- Placement -----

#[test]
fn caches_obey_the_placement_rules() {
    let mut different = BTreeSet::new();
    for seed in 1..=200 {
        let g = Game::new(seed);
        let caches = g.caches();
        assert_eq!(caches.len(), CACHE_COUNT, "seed {seed}");
        assert_eq!(caches, Game::new(seed).caches(), "seed {seed}: the same seed gives the same caches");
        let flat = g.map.bfs(ORIGIN, |h| g.map.is_passable(h) && !g.map.is_high(h));
        for (i, c) in caches.iter().enumerate() {
            assert!((4..=8).contains(&c.pos.distance(ORIGIN)), "seed {seed}: {c:?}");
            assert!(g.map.is_passable(c.pos) && !g.map.is_high(c.pos), "seed {seed}: {c:?}");
            assert!(flat.contains_key(&c.pos), "seed {seed}: no path without climbs to {c:?}");
            assert_eq!(g.unit_at(c.pos), None, "seed {seed}: {c:?}");
            assert_eq!(g.wreck_at(c.pos), None, "seed {seed}: {c:?}");
            assert!(caches[..i].iter().all(|x| x.pos.distance(c.pos) >= CACHE_SPACING), "seed {seed}: {caches:?}");
            assert!(!c.searched);
        }
        different.insert(format!("{caches:?}"));
    }
    assert!(different.len() > 190, "{}", different.len());
}

#[test]
fn the_contents_depend_only_on_the_carapace_of_the_apex() {
    let keys = |planet: Planet, seed: u64| {
        let g = Game::on_planet(seed, planet, &Game::basic_squad());
        let mut keys: Vec<&str> = g.caches().iter().map(|c| c.content.key()).collect();
        keys.sort_unstable();
        keys
    };
    for seed in 1..=20 {
        assert_eq!(keys(Planet::Rustmoor, seed), ["barrel", "boiler", "bore", "surge"], "seed {seed}");
        assert_eq!(keys(Planet::Ironreach, seed), ["barrel", "boiler", "bore", "surge"], "seed {seed}");
        assert_eq!(keys(Planet::Fumefen, seed), ["barrel", "boiler", "surge", "surge"], "seed {seed}");
    }
}

/// `mutation_tests::setup_of_seeds_1_to_5_is_unchanged` has the old values of the map, the Blightlings, the
/// hands and the main rng. Here: the other generators and the wrecks.
#[test]
fn caches_do_not_change_the_other_random_things() {
    for seed in 1..=20 {
        let g = Game::new(seed);
        let mut taken: BTreeSet<Hex> = (1..=9).map(|id| g.pos(g.test_entity(id))).collect();
        let mut apex_rng = apex::apex_rng(seed);
        assert_eq!(g.pos(g.test_entity(APEX_ID)), apex::spawn_hex(&g.map, &taken, &mut apex_rng), "seed {seed}");
        assert_eq!(g.apex_rng.clone().next_u64(), apex_rng.next_u64(), "seed {seed}");
        assert_eq!(g.offer_rng.clone().next_u64(), Rng::new(seed ^ Game::OFFER_SEED).next_u64(), "seed {seed}");
        taken.insert(g.pos(g.test_entity(APEX_ID)));
        assert_eq!(g.wrecks(), wreck::place(&g.map, &taken, &mut wreck::wreck_rng(seed)), "seed {seed}");
    }
}

// ----- Text, JSON and map -----

#[test]
fn the_state_shows_the_caches_from_the_start() {
    let mut g = open_game();
    g.wrecks.clear();
    g.caches = vec![
        cache(WEST, CacheContent::Cards(Card::Surge)),
        cache(Hex::new(0, 8), CacheContent::Perk(Perk::Barrel)),
        Cache { searched: true, ..cache(Hex::new(5, -2), CacheContent::Cards(Card::Bore)) },
    ];
    let line = "CACHES: (-6, 0) 2 surge cards, 6 hexes W of Ada [1]; (0, 8) perk barrel, 7 hexes SE of Cog [3]; \
                (5, -2) searched";
    assert_eq!(lines_with(&g, "CACHES: "), [line]);
    assert!(g.render_text_compact().lines().any(|l| l == line));
    assert_eq!(
        g.snapshot()["caches"],
        serde_json::json!([
            { "pos": { "q": -6, "r": 0 }, "content": "surge", "searched": false },
            { "pos": { "q": 0, "r": 8 }, "content": "barrel", "searched": false },
            { "pos": { "q": 5, "r": -2 }, "content": "bore", "searched": true },
        ])
    );
    // The map: C also on an unseen hex, not on a searched cache; a unit in sight hides it.
    assert_eq!(g.sight(WEST), Sight::Unseen);
    assert_eq!([WEST, Hex::new(0, 8), Hex::new(5, -2)].map(|h| g.map_glyph(h)), ['C', 'C', '.']);
    g.test_place(1, WEST);
    assert_eq!(g.map_glyph(WEST), '1');
    assert!(lines_with(&g, "CACHES: ")[0].starts_with("CACHES: (-6, 0) 2 surge cards, Ada [1] stands on it; "));
    // The legend and the rules.
    let text = g.render_text();
    for part in [
        "   C supply cache, not searched",
        "\nSUPPLY CACHES: 4 supply caches lie 4 to 8 hexes from (0, 0)",
        "search = 1 AP, squad only",
        "surge (1 AP): this unit gets 2 AP in this turn",
        "bore (1 AP): the next attack or jab",
        "boiler = +1 max AP and -2 speed",
        "barrel = +1 attack range",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn go_walks_to_an_unseen_cache_until_it_is_searched() {
    let mut g = cache_game(WEST, CacheContent::Cards(Card::Surge));
    assert_eq!(g.sight(WEST), Sight::Unseen);
    let msg = g.test_act("go -6 0");
    assert!(msg.starts_with("Ada goes toward (-6, 0): 3 steps, now at (-3, 0), AP left: 0."), "{msg}");
    let mut g = cache_game(WEST, CacheContent::Cards(Card::Surge));
    g.caches[0].searched = true;
    assert!(g.test_rejection("go -6 0").contains("(-6, 0) has not been seen yet"));
}

// ----- search -----

#[test]
fn search_gives_two_cards_one_time_and_keeps_the_hand() {
    let mut g = cache_game(HERE, CacheContent::Cards(Card::Surge));
    g.test_set_hand(1, &[Card::Aim, Card::Jab]);
    let info = info_for(&g, "search");
    assert_eq!((info.ap_cost, info.hit_chance, info.warning), (1, None, None));
    assert!(info.description.contains("take surge, surge into the hand; the old hand stays"), "{}", info.description);
    let msg = g.test_act("search");
    assert_eq!(
        msg,
        "Ada searches the supply cache at (0, 0): new cards in hand: surge, surge. Hand: surge, surge, aim, jab. AP left: 2."
    );
    assert!(g.test_event_texts().contains(&msg.as_str()));
    assert_eq!(g.test_deck(1).hand, [Card::Surge, Card::Surge, Card::Aim, Card::Jab]);
    // One time only.
    assert!(!action_texts(&g).contains(&"search".to_string()));
    let err = g.test_rejection("search");
    assert!(err.contains("the supply cache at (0, 0) is already searched"), "{err}");
    // The hand limit of the next turn keeps the new cards.
    let limit = HAND_SIZE;
    next_turn_of(&mut g, 1);
    let hand = &g.test_deck(1).hand;
    assert_eq!(hand.len(), limit);
    assert_eq!(hand[..2], [Card::Surge, Card::Surge]);
}

#[test]
fn search_is_illegal_away_from_a_cache_and_without_ap() {
    let mut g = cache_game(Hex::new(-1, 0), CacheContent::Cards(Card::Surge));
    assert!(!action_texts(&g).contains(&"search".to_string()));
    let err = g.test_rejection("search");
    assert!(err.contains("Ada at (0, 0) is not on a supply cache (see the CACHES line)"), "{err}");
    assert!(!g.caches()[0].searched);
    // A wreck is not a cache.
    g.wrecks = vec![Wreck { pos: HERE, content: Card::Patch, salvaged: false }];
    g.test_rejection("search");
    let mut g = cache_game(HERE, CacheContent::Cards(Card::Surge));
    g.test_set_ap(1, 0);
    assert!(g.test_rejection("search").contains("Ada has 0 AP, a search needs 1"));
    assert_eq!(Action::parse("search"), Ok(Action::Search));
    assert!(Action::parse("search 1 0").unwrap_err().contains("search takes no arguments"));
}

// ----- surge -----

#[test]
fn surge_gives_2_ap_that_do_not_stay() {
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Surge]);
    let msg = g.test_act("play surge");
    assert_eq!(msg, "Ada plays Surge: +2 AP in this turn. AP left: 4.");
    assert_eq!(g.active_ap(), Some((4, 3)));
    // It works with the last AP, and the turn goes on.
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Surge]);
    g.test_set_ap(1, 1);
    g.test_act("play surge");
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((2, 3))));
    // The next turn has the normal AP.
    next_turn_of(&mut g, 1);
    assert_eq!(g.active_ap(), Some((3, 3)));
    g.test_set_hand(1, &[Card::Surge]);
    g.test_set_ap(1, 0);
    assert!(g.test_rejection("play surge").contains("0 AP"));
}

// ----- bore -----

#[test]
fn bore_ignores_carapace_3_one_time() {
    let full = Game::SQUAD_DAMAGE;
    let mut g = bore_game(Planet::Ironreach, &[Card::Bore, Card::Jab]);
    g.test_set_ap(1, 5);
    let max = hp(&g, APEX_ID);
    assert!(info_for(&g, "attack 10").description.contains("1 damage (carapace 3: damage -2, minimum 1 damage)"));
    g.test_act("play bore");
    assert_eq!(unit_json(&g, 1)["statuses"], serde_json::json!(["bore ready"]));
    assert!(g.test_rejection("play bore").contains("play bore"));
    let note = format!("{full} damage (bore ignores the carapace)");
    assert_eq!(info_for(&g, "attack 10").damage.as_deref(), Some(note.as_str()));
    g.test_force_rolls(&[0, 0]);
    let msg = g.test_act("attack 10");
    assert!(msg.contains(&format!("HIT for {note}.")), "{msg}");
    assert_eq!(hp(&g, APEX_ID), max - full);
    // Only one time.
    assert!(g.test_deck(1).statuses().is_empty());
    g.test_act("attack 10");
    assert_eq!(hp(&g, APEX_ID), max - full - 1);
}

#[test]
fn a_miss_uses_bore_a_harpoon_does_not_and_the_end_of_the_turn_does() {
    let mut g = bore_game(Planet::Ironreach, &[Card::Bore, Card::Harpoon, Card::Jab]);
    g.test_set_ap(1, 5);
    g.test_act("play bore");
    g.test_force_rolls(&[0, 99]);
    assert!(g.test_act("play harpoon 10").contains("(ignores the carapace)"));
    assert!(g.test_deck(1).bore);
    assert!(g.test_act("play jab 10").contains("MISS"));
    assert!(!g.test_deck(1).bore);

    let mut g = bore_game(Planet::Ironreach, &[Card::Bore]);
    g.test_act("play bore");
    g.test_act("end_turn");
    assert!(!g.test_deck(1).bore);
}

#[test]
fn bore_needs_2_ap_and_an_apex_with_a_carapace_in_sight() {
    let bore = "play bore".to_string();
    let mut g = bore_game(Planet::Ironreach, &[Card::Bore]);
    assert!(action_texts(&g).contains(&bore));
    g.test_set_ap(1, 1);
    assert!(!action_texts(&g).contains(&bore));
    let err = g.test_rejection(&bore);
    assert!(err.contains("Ada has 1 AP, bore needs 2 or more"), "{err}");
    // No carapace.
    let mut g = bore_game(Planet::Fumefen, &[Card::Bore]);
    assert!(!action_texts(&g).contains(&bore));
    assert!(g.test_rejection(&bore).contains("bore needs an apex with a carapace in sight"));
    // Out of sight: the same reason, so it tells nothing about the position.
    let mut g = bore_game(Planet::Ironreach, &[Card::Bore]);
    g.test_place(APEX_ID, Hex::new(-12, 0));
    assert!(!action_texts(&g).contains(&bore));
    assert!(g.test_rejection(&bore).contains("bore needs an apex with a carapace in sight"));
}

// ----- Perks -----

#[test]
fn boiler_gives_1_ap_and_takes_speed_from_the_next_turn_on() {
    let mut g = cache_game(HERE, CacheContent::Perk(Perk::Boiler));
    let ada = g.test_entity(1);
    let speed = g.stats(ada).speed;
    let msg = g.test_act("search");
    assert!(msg.contains("Ada gets the perk boiler (+1 max AP and -2 speed"), "{msg}");
    assert_eq!((g.stats(ada).max_ap, g.stats(ada).speed), (4, speed - BOILER_SPEED));
    // The AP of this turn stay.
    assert_eq!(g.active_ap(), Some((2, 4)));
    next_turn_of(&mut g, 1);
    assert_eq!(g.active_ap(), Some((4, 4)));
    assert!(g.render_text().contains("\n      perks: boiler\n"));
    assert_eq!(unit_json(&g, 1)["perks"], serde_json::json!(["boiler"]));
    assert_eq!(unit_json(&g, 2)["perks"], serde_json::json!([]));
    // With Steam Heart: 5 AP.
    let mut m = g.world.get_mut::<Mutation>(ada).unwrap();
    (m.level, m.offer) = (1, vec![Bonus::Heart]);
    g.test_act("mutate heart");
    assert_eq!(g.stats(ada).max_ap, 5);
}

#[test]
fn barrel_gives_1_range_at_once() {
    let mut g = cache_game(HERE, CacheContent::Perk(Perk::Barrel));
    let range = g.stats(g.test_entity(1)).range;
    g.test_place(4, Hex::new(-(range as i32) - 1, 0));
    let attack = "attack 4".to_string();
    assert!(!action_texts(&g).contains(&attack));
    g.test_act("search");
    assert_eq!(g.stats(g.test_entity(1)).range, range + 1);
    assert!(action_texts(&g).contains(&attack));
}

#[test]
fn a_turned_pilot_keeps_the_perks() {
    let mut g = cache_game(HERE, CacheContent::Perk(Perk::Boiler));
    g.test_act("search");
    let ada = g.test_entity(1);
    let before = g.stats(ada);
    g.turn_pilot(ada);
    let after = g.stats(ada);
    assert_eq!((after.max_ap, after.speed, after.range), (4, before.speed, before.range));
    assert_eq!(unit_json(&g, 1)["perks"], serde_json::json!(["boiler"]));
    assert!(g.render_text().contains("\n      perks: boiler\n"));
}

#[test]
fn a_new_expedition_has_no_perks_and_no_cache_cards() {
    for planet in [Planet::Rustmoor, Planet::Fumefen, Planet::Ironreach] {
        let g = Game::on_planet(7, planet, &Game::basic_squad());
        for id in 1..=3 {
            assert_eq!(unit_json(&g, id)["perks"], serde_json::json!([]));
            let cards = g.test_deck(id).all_cards();
            assert!(!cards.iter().any(|c| matches!(c, Card::Surge | Card::Bore)), "{cards:?}");
        }
        assert!(!g.render_text().contains("      perks: "));
    }
}

// ----- Warnings -----

#[test]
fn each_warning_is_a_part_of_the_description() {
    // Random games: the text mode and the window mode have the same words.
    let mut found = BTreeSet::new();
    for seed in 1..=30 {
        let mut g = Game::new(seed);
        let mut rng = Rng::new(seed);
        for _ in 0..150 {
            let legal = g.legal_actions();
            for info in &legal {
                let tag = info.description.ends_with(']');
                assert!(!tag || info.warning.is_some(), "seed {seed}: {info:?}");
                if let Some(warning) = &info.warning {
                    assert!(info.description.contains(warning.as_str()), "seed {seed}: {info:?}");
                    found.insert(info.action.split(' ').next().unwrap().to_string());
                }
            }
            if legal.is_empty() {
                break;
            }
            let i = (rng.next_u64() % legal.len() as u64) as usize;
            g.test_act(&legal[i].action);
        }
    }
    for verb in ["move", "play", "end_turn"] {
        assert!(found.contains(verb), "{verb}: {found:?}");
    }
}

#[test]
fn the_warnings_name_the_loss() {
    let warning = |g: &Game, action: &str| info_for(g, action).warning;
    // The end of the turn: unused AP, and the hand only when the unit discards it.
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Brace, Card::Jab]);
    assert_eq!(warning(&g, "end_turn").as_deref(), Some("3 AP unused, lost"));
    g.test_place(4, Hex::new(-3, 0));
    g.test_wake(4);
    g.test_set_awake_enemy_at_turn_start(true);
    let text = "3 AP unused, lost; unplayed cards discarded: brace, jab";
    assert_eq!(warning(&g, "end_turn").as_deref(), Some(text));
    assert_eq!(warning(&g, "play brace"), None);
    // Aim with a target in range has no warning; with 2 AP it has one.
    g.test_set_hand(1, &[Card::Aim]);
    assert_eq!(warning(&g, "play aim"), None);
    g.test_set_ap(1, 2);
    assert_eq!(warning(&g, "play aim").as_deref(), Some("[AP after this card: 1; attack costs 2]"));
    // Salvage discards the hand.
    g.wrecks = vec![Wreck { pos: HERE, content: Card::Harpoon, salvaged: false }];
    assert_eq!(warning(&g, "salvage").as_deref(), Some("discard the hand (aim)"));
    g.test_set_hand(1, &[]);
    assert_eq!(warning(&g, "salvage"), None);
    // A kill that makes the unit unstable, and a move that wakes an enemy.
    g.test_set_hp(4, 1);
    g.test_set_blight(MUTATION_LIMIT - KILL_MUTATION);
    let kill = warning(&g, "attack 4").expect("a kill warning");
    assert!(kill.starts_with("[a kill gives Ada mutation 12: "), "{kill}");
    let mut g = open_game();
    g.test_place(4, Hex::new(-5, 0));
    assert_eq!(warning(&g, "move -1 0").as_deref(), Some("[wakes Blightling a]"));
    // The warning is not in the JSON, because the description has it.
    assert!(serde_json::to_value(info_for(&g, "move -1 0")).unwrap().get("warning").is_none());
}

#[test]
fn a_unit_that_is_not_active_shows_no_ap_number() {
    let g = Game::new(1);
    let text = g.render_text();
    let unit = |id: u32| text.lines().find(|l| l.starts_with(&format!("  [{id}] "))).expect("a unit line").to_string();
    let active = g.unit(g.active_unit()).id;
    for id in 1..=3 {
        let part = if id == active { "  AP 3/3  " } else { "  AP -/3  " };
        assert!(unit(id).contains(part), "{}", unit(id));
    }
    // The JSON has numbers for all units.
    assert!((1..=3).all(|id| unit_json(&g, id)["ap"].is_u64()));
}
