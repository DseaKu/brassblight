//! Tests of slice 24: the old trail, the new tracks of the apex, and what the squad knows about them.

use super::*;
use crate::apex::{SPAWN_MAX_DISTANCE, SPAWN_MIN_DISTANCE};
use crate::track::{TRAIL_MAX_DISTANCE, TRAIL_MIN_DISTANCE};

const FINDS: &str = "The squad finds tracks of the ";

/// A plain map without tracks and without objects. The Blightlings are far away in the east, and the apex stands on
/// `at`.
fn plain_game(at: Hex) -> Game {
    let mut g = Game::test_without_spitters(1);
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    (g.wrecks, g.caches, g.pods) = (Vec::new(), Vec::new(), Vec::new());
    g.test_place(APEX_ID, at);
    (g.tracks, g.apex_seen_round) = (Tracks::default(), None);
    g.events.clear();
    g
}

fn apex_pos(g: &Game) -> Hex {
    g.pos(g.test_entity(APEX_ID))
}

fn found(g: &Game) -> Vec<&str> {
    g.test_event_texts().into_iter().filter(|t| t.starts_with(FINDS)).collect()
}

fn tracks_line(g: &Game) -> Option<String> {
    let text = g.render_text_compact();
    text.lines().find(|l| l.starts_with("TRACKS: ")).map(str::to_string)
}

/// The values of a track that the squad can know.
fn data(t: &Track) -> (Hex, &'static str, u32) {
    (t.pos, t.direction, t.round)
}

#[test]
fn the_old_trail_leads_from_the_landing_zone_to_the_spawn_of_the_apex() {
    for planet in Planet::ALL {
        for seed in 1..=20 {
            let g = Game::on_planet(seed, planet, &Game::basic_squad());
            let all = g.tracks.test_all();
            let old: Vec<Track> = all.iter().copied().filter(|t| t.round == 0).collect();
            // The first step of the apex in round 1 left a track on the spawn hex, or the apex still stands there.
            let spawn = all.iter().find(|t| t.round == 1).map_or(apex_pos(&g), |t| t.pos);
            assert!((SPAWN_MIN_DISTANCE..=SPAWN_MAX_DISTANCE).contains(&spawn.distance(ORIGIN)), "{planet} {seed}");
            let start = old.first().unwrap_or_else(|| panic!("{planet} {seed}: no trail")).pos;
            assert!((TRAIL_MIN_DISTANCE..=TRAIL_MAX_DISTANCE).contains(&start.distance(ORIGIN)), "{planet} {seed}: {start}");
            let ring = |h: &Hex| (TRAIL_MIN_DISTANCE..=TRAIL_MAX_DISTANCE).contains(&h.distance(ORIGIN));
            let seen = |h: &Hex| Game::SQUAD_START.iter().any(|from| vision::line_of_sight(&g.map, *from, *h));
            if g.map.iter().any(|(h, t)| t.passable() && ring(&h) && seen(&h)) {
                assert!(seen(&start), "{planet} {seed}: {start}");
            }
            let mut path: Vec<Hex> = old.iter().map(|t| t.pos).collect();
            assert!(!path.contains(&spawn));
            path.push(spawn);
            for (track, step) in old.iter().zip(path.windows(2)) {
                assert!(g.map.is_passable(step[0]) && step[0].distance(step[1]) == 1, "{planet} {seed}: {path:?}");
                assert_eq!(Some(track.direction), vision::direction(step[0], step[1]));
            }
            // It is a shortest path.
            let reached = g.map.bfs(start, |h| g.map.is_passable(h));
            assert_eq!(reached[&spawn].0 as usize, old.len(), "{planet} {seed}");
        }
    }
}

/// `cargo test -p brassblight-core starts_with_a_track -- --nocapture` prints the numbers.
#[test]
fn starts_with_a_track_in_round_1() {
    for planet in Planet::ALL {
        let games: Vec<Game> = (1..=20).map(|seed| Game::on_planet(seed, planet, &Game::basic_squad())).collect();
        let with = games.iter().filter(|g| !g.tracks().is_empty()).count();
        println!("{planet}: {with} of 20 starts show a track in round 1");
        assert!(games.iter().all(|g| g.round() == 1));
        assert!(with >= 15, "{planet}: {with}");
        for g in games.iter().filter(|g| !g.tracks().is_empty()) {
            // After the event of the landing, one event with the newest track.
            assert_eq!(found(g).len(), 1);
            assert!(g.events()[1].text.starts_with(FINDS) && g.events()[1].text.ends_with(", before the landing."));
        }
    }
}

#[test]
fn a_roaming_step_and_a_hunting_step_leave_a_track_of_this_round() {
    let mut g = plain_game(Hex::new(-9, 0));
    g.round = 3;
    g.test_make_active(APEX_ID);
    let from = apex_pos(&g);
    assert!(g.roam());
    let to = apex_pos(&g);
    assert_eq!(from.distance(to), 1);
    let all = g.tracks.test_all();
    assert_eq!(all.iter().map(data).collect::<Vec<_>>(), [(from, vision::direction(from, to).unwrap(), 3)]);

    // A move and a climb of the hunt.
    let (a, b, ridge) = (Hex::new(-9, 0), Hex::new(-8, 0), Hex::new(-7, -1));
    let mut g = plain_game(a);
    g.test_set_terrain(ridge, Terrain::Ridge);
    g.test_wake(APEX_ID);
    g.round = 4;
    g.test_make_active(APEX_ID);
    g.apply(&Action::Move { to: b });
    g.apply(&Action::Climb { to: ridge });
    assert_eq!(g.tracks.test_all().iter().map(data).collect::<Vec<_>>(), [(a, "E", 4), (b, "NE", 4)]);
    // A new track replaces the old one on the same hex. Other units leave no track.
    g.round = 5;
    g.test_make_active(APEX_ID);
    g.apply(&Action::Move { to: b });
    g.apply(&Action::Move { to: a });
    assert_eq!(g.tracks.test_all().iter().map(data).collect::<Vec<_>>(), [(a, "E", 4), (ridge, "SW", 5), (b, "W", 5)]);
    g.test_make_active(1);
    g.apply(&Action::Move { to: Hex::new(-1, 0) });
    assert_eq!(g.tracks.test_all().len(), 3);
}

/// All steps of the apex in whole games: each new track has the hex, the direction and the round of the step.
#[test]
fn each_step_of_the_apex_agrees_with_its_track() {
    for seed in 1..=5 {
        let mut g = Game::new(seed);
        for _ in 0..30 {
            if g.outcome().is_some() {
                break;
            }
            g.test_act("end_turn");
            let mut hexes: Vec<Track> = g.tracks.test_all();
            let Some(last) = hexes.pop() else { panic!("no track") };
            let step = crate::hex::DIRECTIONS[vision::DIRECTION_NAMES.iter().position(|d| *d == last.direction).unwrap()];
            assert_eq!(last.pos.add(step), apex_pos(&g), "seed {seed}");
        }
    }
}

#[test]
fn an_unknown_track_is_in_no_output() {
    let mut g = plain_game(Hex::new(-9, 0));
    let before = (g.render_text(), g.snapshot(), g.events().len());
    g.tracks.lay(Hex::new(-7, 0), Hex::new(-8, 0), 1);
    g.learn_tracks();
    assert_eq!((g.render_text(), g.snapshot(), g.events().len()), before);
    assert_eq!((g.tracks(), g.tracks_found(), g.snapshot()["tracks"].clone()), (Vec::new(), 0, serde_json::json!([])));
    assert_eq!(tracks_line(&g), None);
    // Whole games: all outputs have only hexes that the squad saw, with data that it can know.
    for seed in 1..=10 {
        let mut g = Game::new(seed);
        while g.round() < 8 && g.outcome().is_none() {
            let real = g.tracks.test_all();
            for t in g.tracks() {
                assert_ne!(g.sight(t.pos), Sight::Unseen, "seed {seed}");
                if g.sight(t.pos) == Sight::Visible {
                    assert!(real.contains(&t), "seed {seed}: {t:?}");
                }
            }
            g.test_act("end_turn");
        }
    }
}

#[test]
fn a_remembered_track_keeps_its_data_until_the_hex_is_visible_again() {
    let at = Hex::new(-4, 0);
    let mut g = plain_game(Hex::new(12, -12).add(Hex::new(-1, 1)));
    g.tracks.lay(at, Hex::new(-5, 0), 0);
    g.refresh();
    let old = serde_json::json!([{ "pos": at, "direction": "W", "round": 0 }]);
    assert_eq!(g.snapshot()["tracks"], old);
    // The squad goes away, and the apex leaves a new track on the hex.
    for (id, r) in [(1, -4), (2, -5), (3, -6)] {
        g.test_place(id, Hex::new(5, r));
    }
    assert_eq!(g.sight(at), Sight::Remembered);
    g.round = 6;
    g.tracks.lay(at, Hex::new(-4, -1), 6);
    g.refresh();
    assert_eq!((g.snapshot()["tracks"].clone(), found(&g).len()), (old, 1));
    assert_eq!(tracks_line(&g).unwrap(), "TRACKS: the Brassback went W at (-4, 0), before the landing");
    g.test_place(1, ORIGIN);
    assert_eq!(g.snapshot()["tracks"], serde_json::json!([{ "pos": at, "direction": "NW", "round": 6 }]));
    assert_eq!(found(&g)[1], "The squad finds tracks of the Brassback at (-4, 0): it went NW, this round.");
    assert_eq!(g.tracks_found(), 1);
}

#[test]
fn the_event_shows_the_first_track_and_newer_tracks_only() {
    let mut g = plain_game(Hex::new(-12, 0));
    g.round = 5;
    let hex = |q: i32| Hex::new(q, 0);
    // Older than the others, out of sight at first.
    g.tracks.lay(hex(-7), hex(-6), 1);
    g.tracks.lay(hex(-3), hex(-4), 2);
    g.tracks.lay(hex(-4), hex(-5), 4);
    g.refresh();
    // Two tracks at the same time: only the newest.
    assert_eq!(found(&g), ["The squad finds tracks of the Brassback at (-4, 0): it went W, 1 round ago."]);
    g.test_place(1, hex(-2));
    assert_eq!((g.tracks_found(), found(&g).len()), (3, 1), "an older track has no event");
    g.tracks.lay(hex(-5), hex(-6), 5);
    g.refresh();
    assert_eq!(found(&g)[1..], ["The squad finds tracks of the Brassback at (-5, 0): it went W, this round."]);
    // Not while the apex is in sight, and also not later for the same track.
    g.test_place(APEX_ID, hex(-7));
    g.tracks.lay(hex(-6), hex(-7), 5);
    g.refresh();
    assert_eq!((g.tracks()[0].pos, found(&g).len()), (hex(-6), 2));
    g.test_place(APEX_ID, hex(-12));
    assert_eq!(found(&g).len(), 2);
}

#[test]
fn the_tracks_line_has_the_newest_three() {
    let mut g = plain_game(Hex::new(-12, 0));
    let hex = |q: i32| Hex::new(q, 0);
    g.round = 6;
    g.tracks.lay(hex(-2), hex(-3), 0);
    g.refresh();
    assert_eq!(tracks_line(&g).unwrap(), "TRACKS: the Brassback went W at (-2, 0), before the landing");
    g.tracks.lay(hex(-3), hex(-4), 3);
    g.tracks.lay(hex(-4), hex(-5), 5);
    g.refresh();
    let line = "TRACKS: the Brassback went W at (-4, 0), 1 round ago; W at (-3, 0), 3 rounds ago; W at (-2, 0), before the landing";
    assert_eq!(tracks_line(&g).unwrap(), line);
    g.tracks.lay(hex(-5), Hex::new(-5, 1), 6);
    g.tracks.lay(hex(-1), hex(-2), 6);
    g.refresh();
    let line = "TRACKS: the Brassback went W at (-1, 0), this round; SE at (-5, 0), this round; W at (-4, 0), 1 round ago (+2 more known)";
    assert_eq!(tracks_line(&g).unwrap(), line);
    // The JSON has all of them. The line comes directly after the sign.
    let rounds: Vec<u64> = g.snapshot()["tracks"].as_array().unwrap().iter().map(|t| t["round"].as_u64().unwrap()).collect();
    assert_eq!(rounds, [6, 6, 5, 3, 0]);
    let text = g.render_text();
    let sign = text.lines().position(|l| l.starts_with("APEX SIGN: ")).unwrap();
    assert!(text.lines().nth(sign + 1).unwrap().starts_with("TRACKS: "), "{text}");
    // The rules explain them.
    assert!(text.contains("newer tracks are nearer to it") && text.contains(": known track of the Brassback on plain terrain"));
}

#[test]
fn the_glyph_is_only_on_plain_terrain_without_another_glyph() {
    let mut g = plain_game(Hex::new(-12, 0));
    let hexes = [(-3, 0), (-3, 1), (-3, 2), (-3, 3), (-4, 1), (-4, 2), (-4, 3), (-5, 2)].map(|(q, r)| Hex::new(q, r));
    for h in hexes {
        assert_eq!(g.map_glyph(h), '.');
        g.tracks.lay(h, h.add(Hex::new(-1, 0)), 1);
    }
    let landing = Hex::new(-1, 0);
    g.tracks.lay(landing, Hex::new(-2, 0), 1);
    g.refresh();
    let [plain, scrub, ridge, trap, wreck, cache, pod, unit] = hexes;
    g.test_set_terrain(scrub, Terrain::Scrub);
    g.test_set_terrain(ridge, Terrain::Ridge);
    g.traps.push(Trap { pos: trap, owner: 1, owner_name: "Ada".to_string() });
    g.wrecks.push(Wreck { pos: wreck, content: Card::Patch, salvaged: false });
    g.caches.push(Cache { pos: cache, content: CacheContent::Item(Card::Surge), searched: false });
    g.pods.push(Pod { pos: pod, absorbed: false });
    g.test_place(3, unit);
    assert_eq!(hexes.map(|h| g.map_glyph(h)), [':', '"', '^', 'T', 'W', 'C', '*', '3']);
    assert_eq!(g.map_glyph(landing), 'L');
    // Also on a remembered plain hex. The scrub shows its remembered glyph.
    for (id, r) in [(1, -4), (2, -5), (3, -6)] {
        g.test_place(id, Hex::new(6, r));
    }
    assert_eq!(g.sight(plain), Sight::Remembered);
    assert_eq!([plain, scrub, unit].map(|h| g.map_glyph(h)), [':', 's', ':']);
}

#[test]
fn no_track_data_after_the_death_of_the_apex() {
    let mut g = plain_game(Hex::new(-12, 0));
    let at = Hex::new(-3, 0);
    g.tracks.lay(at, Hex::new(-4, 0), 1);
    g.refresh();
    assert!(tracks_line(&g).is_some() && g.map_glyph(at) == ':');
    let events = found(&g).len();
    g.test_damage(APEX_ID, 1000);
    assert!(g.apex_destroyed());
    // Also no new track.
    g.tracks.lay(Hex::new(-2, 0), Hex::new(-3, 0), 1);
    g.refresh();
    assert_eq!((tracks_line(&g), g.map_glyph(at), found(&g).len()), (None, '.', events));
    assert_eq!((g.tracks(), g.snapshot()["tracks"].clone()), (Vec::new(), serde_json::json!([])));
    // The result keeps the number.
    assert_eq!(g.tracks_found(), 1);
}

#[test]
fn the_first_round_with_the_apex_in_sight() {
    let mut g = Game::new(1);
    for _ in 0..3 {
        g.test_act("extract");
    }
    assert!(g.outcome().is_some());
    assert_eq!(g.apex_seen_round(), None);

    let mut g = plain_game(Hex::new(-9, 0));
    g.round = 3;
    g.refresh();
    assert_eq!(g.apex_seen_round(), None);
    g.test_place(1, Hex::new(-4, 0));
    assert_eq!(g.apex_seen_round(), Some(3));
    // Only the first round counts.
    g.test_place(1, ORIGIN);
    g.round = 5;
    g.test_place(1, Hex::new(-4, 0));
    assert_eq!(g.apex_seen_round(), Some(3));

    // A trap kills the apex on its first hex in sight.
    let mut g = plain_game(Hex::new(-6, 0));
    g.traps.push(Trap { pos: Hex::new(-5, 0), owner: 1, owner_name: "Ada".to_string() });
    g.test_set_hp(APEX_ID, 1);
    g.test_wake(APEX_ID);
    (g.round, g.apex_seen_round) = (4, None);
    g.test_make_active(APEX_ID);
    g.apply(&Action::Move { to: Hex::new(-5, 0) });
    assert_eq!((g.apex_destroyed(), g.apex_seen_round()), (true, Some(4)));
}

#[test]
fn the_same_seed_and_actions_give_the_same_tracks() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        let mut out = Vec::new();
        for i in 0..40 {
            if g.outcome().is_some() {
                break;
            }
            let moves: Vec<String> =
                g.legal_actions().into_iter().map(|a| a.action).filter(|a| a.starts_with("move ")).collect();
            let action = moves.get(i % 3).cloned().unwrap_or("end_turn".to_string());
            g.test_act(&action);
            out.push((g.render_text_compact(), g.snapshot(), g.tracks.test_all()));
        }
        (out, g.events().iter().map(|e| e.text.clone()).collect::<Vec<_>>(), g.tracks_found(), g.apex_seen_round())
    };
    for seed in 1..=4 {
        assert_eq!(run(seed), run(seed), "seed {seed}");
    }
}

/// The trail uses only its own random values: the other generators are where they were without a trail.
#[test]
fn the_trail_changes_no_other_random_value() {
    for seed in 1..=20 {
        let g = Game::new(seed);
        let mut rng = Rng::new(seed);
        let map = Game::generate_map(Planet::Rustmoor, &mut rng);
        assert!(map.iter().eq(g.map.iter()));
        let spots = pick_enemy_hexes(&map, &Game::SQUAD_START, Game::ENEMIES.len(), &mut rng);
        for (id, at) in (4..=9).zip(&spots) {
            assert_eq!(g.pos(g.test_entity(id)), *at);
        }
        for member in Game::basic_squad() {
            rng.shuffle(&mut Game::squad_deck(&member));
        }
        assert_eq!(g.rng.clone().next_u64(), rng.next_u64(), "seed {seed}");
        let mut apex_rng = apex::apex_rng(seed);
        let taken: BTreeSet<Hex> = Game::SQUAD_START.into_iter().chain(spots).collect();
        let spawn = apex::spawn_hex(&map, &taken, &mut apex_rng);
        // The first roaming step selects a waypoint.
        if apex_pos(&g) != spawn {
            let (_, to) = apex::roam_step(&map, spawn, &taken, None, &mut apex_rng).unwrap();
            assert_eq!(apex_pos(&g), to, "seed {seed}");
        }
        assert_eq!(g.apex_rng.clone().next_u64(), apex_rng.next_u64(), "seed {seed}");
    }
}
