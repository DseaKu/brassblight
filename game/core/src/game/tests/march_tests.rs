//! Tests of slices 26 and 27: `march`, the travel order for the whole squad through quiet ground.

use super::*;

/// `open_game` (plain map, no enemy near, no apex, Ada active) without the old trail: no track stops a march.
fn quiet_game() -> Game {
    let mut g = super::open_game();
    g.tracks =Tracks::default();
    g
}

/// The hexes of Ada, Brask and Cog.
fn places(g: &Game) -> [Hex; 3] {
    [1, 2, 3].map(|id| g.pos(g.test_entity(id)))
}

/// The part of a summary between `stopped: ` and the number of rounds.
fn stops(msg: &str) -> &str {
    let rest = msg.split_once(" stopped: ").unwrap_or_else(|| panic!("no stop reason: {msg}")).1;
    // The age of a track has the word "round", too.
    let rest = rest.split(" Newest track: ").next().unwrap();
    rest.rsplit_once(" round").unwrap().0.rsplit_once(". ").unwrap().0
}

/// `Game::new(1)` on a plain map with the enemies far in the east and the roaming apex at (-12, 12).
fn with_apex() -> Game {
    let mut g = Game::test_without_spitters(1);
    g.tracks = Tracks::default();
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    g
}

/// Opens an offer of level 1 for squad unit `id`.
fn open_offer(g: &mut Game, id: u32) {
    let e = g.test_entity(id);
    let mut m = g.world.get_mut::<Mutation>(e).unwrap();
    (m.level, m.offer) = (1, vec![Bonus::Claw]);
}

#[test]
fn parse_march() {
    let march = Action::March { to: Hex::new(3, -2) };
    for text in ["march 3 -2", "march (3, -2)"] {
        assert_eq!(Action::parse(text).unwrap(), march);
    }
    assert_eq!(march.to_string(), "march 3 -2");
    assert_eq!(serde_json::to_value(&march).unwrap(), serde_json::json!({ "kind": "march", "to": { "q": 3, "r": -2 } }));
    for text in ["march", "march 1", "march 1 2 3", "march x 1"] {
        assert!(Action::parse(text).unwrap_err().contains("Use 'march <q> <r>'"), "{text}");
    }
}

#[test]
fn march_moves_the_whole_squad_and_gathers_it() {
    let mut g = quiet_game();
    let to = Hex::new(-7, 0);
    let first = g.events().len();
    let msg = g.test_act("march -7 0");
    assert_eq!(stops(&msg), "the squad has arrived", "{msg}");
    let at = places(&g);
    assert!(at.contains(&to) && at.iter().all(|h| h.distance(to) <= 1), "{at:?}");
    assert!(g.round() > 1 && msg.contains(&format!(" {} rounds passed", g.round() - 1)), "{msg}");
    // For each unit its hex and its distance, and the unit that is active now with its AP. No blight yet.
    for (name, h) in ["Ada", "Brask", "Cog"].iter().zip(at) {
        assert!(msg.contains(&format!("{name} {h} distance {}", h.distance(to))), "{msg}");
    }
    let (ap, max_ap) = g.active_ap().unwrap();
    assert!(msg.ends_with(&format!(" Now: {}, AP {ap}/{max_ap}.", active_name(&g))) && !msg.contains("BLIGHT"), "{msg}");
    // The steps are normal events, and the summary is the last one.
    let texts = &g.test_event_texts()[first..];
    for name in ["Ada", "Brask", "Cog"] {
        assert!(texts.iter().any(|t| t.starts_with(&format!("{name} moves to "))), "{texts:?}");
    }
    assert_eq!(*texts.last().unwrap(), msg);
    // It is in the rules, and never in the list.
    assert!(!action_texts(&g).iter().any(|a| a.starts_with("march")));
    assert!(g.render_text().contains("march q r = go for the whole squad, turn after turn, for up to 3 rounds"));
}

/// The target can be the hex of a squad unit: a split squad gathers there, and the unit on it stays.
#[test]
fn march_gathers_a_split_squad_at_a_unit() {
    let mut g = quiet_game();
    let to = Hex::new(-5, 0);
    g.test_place(2, to);
    let msg = g.test_act("march -5 0");
    assert_eq!(stops(&msg), "the squad has arrived", "{msg}");
    assert_eq!(places(&g)[1], to);
}

/// The same game with normal `move` and `end_turn` actions, read from the events of the march.
#[test]
fn march_is_the_same_as_single_moves_and_turn_ends() {
    let mut marches = 0;
    for planet in Planet::ALL {
        for seed in 1..=12 {
            let mut g = Game::on_planet(seed, planet, &Game::basic_squad());
            for to in [Hex::new(-8, 4), Hex::new(4, -8), Hex::new(8, 0), Hex::new(0, 0)] {
                let mut single = g.test_clone();
                let first = g.events().len();
                let Ok(msg) = g.act(&Action::March { to }) else { continue };
                marches += 1;
                let new = g.events()[first..].to_vec();
                for text in new.iter().map(|e| e.text.as_str()) {
                    let name = active_name(&single).to_string();
                    let Some(rest) = text.strip_prefix(&format!("{name} ")) else { continue };
                    if let Some(hex) = rest.strip_prefix("moves to (") {
                        let (q, r) = hex.split_once(')').unwrap().0.split_once(", ").unwrap();
                        single.test_act(&format!("move {q} {r}"));
                    } else if rest.starts_with("ends the turn") {
                        // After an automatic end the next unit is active already.
                        single.test_act("end_turn");
                    }
                }
                assert_eq!(new.last().unwrap().text, msg);
                assert_eq!(single.events(), &g.events()[..g.events().len() - 1], "{planet} {seed} {to}");
                single.events = g.events.clone();
                assert_eq!(single.snapshot(), g.snapshot(), "{planet} {seed} {to}");
                assert_eq!(single.render_text(), g.render_text());
                let next = |g: &Game| [&g.rng, &g.offer_rng, &g.apex_rng].map(|rng| rng.clone().next_u64());
                assert_eq!(next(&single), next(&g));
            }
        }
    }
    assert!(marches > 40, "{marches}");
}

#[test]
fn march_stops_when_an_enemy_comes_into_sight() {
    let mut g = quiet_game();
    // In sight of Ada after 1 step.
    g.test_place(4, Hex::new(-6, 0));
    let msg = g.test_act("march -10 0");
    assert_eq!(
        msg,
        "March toward (-10, 0) stopped: dormant enemy came into sight: Blightling a [4]. 0 rounds passed. Ada (-1, 0) \
         distance 9, Brask (1, 0) distance 11, Cog (0, 1) distance 11. Now: Ada, AP 2/3."
    );
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((2, 3))));

    // The roaming apex, too.
    let mut g = with_apex();
    g.test_place(APEX_ID, Hex::new(-6, 0));
    let msg = g.test_act("march -10 0");
    assert!(stops(&msg).starts_with("the Brassback came into sight"), "{msg}");
    assert_eq!(g.active_ap(), Some((2, 3)));
}

#[test]
fn march_stops_when_the_apex_starts_to_hunt() {
    // The apex is behind a wall, out of sight. The second step of Ada is 4 hexes from it.
    let mut g = with_apex();
    for r in -8..=12 {
        g.test_set_terrain(Hex::new(-4, r), Terrain::Rock);
    }
    g.test_place(APEX_ID, Hex::new(-6, 0));
    let msg = g.test_act("march -3 0");
    assert_eq!(stops(&msg), "the Brassback starts hunting", "{msg}");
    assert_eq!((places(&g)[0], active_name(&g), g.active_ap()), (Hex::new(-2, 0), "Ada", Some((1, 3))));
}

/// Blightling a hunts behind the rock next to Brask, out of sight. In its turn it steps out and hits.
#[test]
fn march_stops_when_a_unit_loses_hp() {
    let mut g = quiet_game();
    g.test_place(1, Hex::new(-5, 0));
    g.test_make_active(1);
    g.test_set_terrain(Hex::new(2, 0), Terrain::Rock);
    g.test_place(4, Hex::new(3, 0));
    let blightling = g.test_entity(4);
    assert!(!g.enemy_in_sight() && !g.is_dormant(blightling));
    // Two steps around the rock and an attack.
    g.world.get_mut::<Stats>(blightling).unwrap().max_ap = 4;
    g.test_force_rolls(&[0]);
    let msg = g.test_act("march 1 0");
    assert!(stops(&msg).contains("awake enemy came into sight: Blightling a [4]") && msg.contains(" lost HP ("), "{msg}");
    // The hit was in the first enemy turn after the start, and the march did nothing after it.
    assert_eq!((g.round(), g.active_ap()), (2, Some((3, 3))));

    // A loss of HP that a healing hides, and one without it.
    for healed in [false, true] {
        let mut g = quiet_game();
        let watch = g.march_watch();
        g.damage(g.test_entity(2), 2);
        if healed {
            let max = g.stats(g.test_entity(2)).max_hp;
            g.test_set_hp(2, max);
        }
        let why = g.march_stops(Hex::new(-9, 0), &watch);
        assert!(why.len() == 1 && why[0].starts_with("Brask lost "), "{why:?}");
    }
}

#[test]
fn march_stops_at_a_new_mutation_level_and_at_an_unstable_unit() {
    // The blight rises to 3 at the start of the next round.
    let mut g = quiet_game();
    (g.round, g.blight) = (7, 2);
    let msg = g.test_act("march -12 0");
    assert!(stops(&msg).starts_with("Ada [1] reached mutation level 1; Brask [2] reached mutation level 1"), "{msg}");
    assert!(stops(&msg).contains(" has an open mutation offer") && msg.contains(". 1 round passed, BLIGHT 2 -> 3. "), "{msg}");
    assert_eq!((g.round(), g.active_ap()), (8, Some((3, 3))));

    // Mutation 12: no new level, but the units are unstable.
    let mut g = quiet_game();
    (g.round, g.blight) = (16, 11);
    for id in 1..=3 {
        let e = g.test_entity(id);
        let mut m = g.world.get_mut::<Mutation>(e).unwrap();
        (m.level, m.bonuses) = (3, vec![Bonus::Claw, Bonus::Eye, Bonus::Plates]);
    }
    let msg = g.test_act("march -12 0");
    assert_eq!(stops(&msg), "Ada is unstable now; Brask is unstable now; Cog is unstable now", "{msg}");
}

#[test]
fn march_stops_before_the_turn_of_a_unit_with_an_open_offer() {
    let mut g = quiet_game();
    open_offer(&mut g, 3);
    // Cog acts after Ada.
    let msg = g.test_act("march -9 0");
    assert_eq!(stops(&msg), "Cog has an open mutation offer", "{msg}");
    assert_eq!((active_name(&g), g.active_ap()), ("Cog", Some((3, 3))));
    assert_eq!(places(&g), [Hex::new(-3, 0), Hex::new(1, 0), Hex::new(0, 1)]);
}

#[test]
fn march_stops_after_its_rounds() {
    let mut g = quiet_game();
    let msg = g.test_act("march -12 0");
    assert_eq!(stops(&msg), "the 3 rounds of the order are over", "{msg}");
    assert!(msg.contains(&format!(". {MARCH_ROUNDS} rounds passed")), "{msg}");
    // The first squad turn of round 4: each unit walked 3 times.
    assert_eq!((g.round(), active_name(&g), g.active_ap()), (4, "Ada", Some((3, 3))));
    assert_eq!(places(&g)[0], Hex::new(-9, 0));
}

#[test]
fn march_stops_when_the_target_is_blocked_or_no_unit_gets_closer() {
    for (terrain, why) in [(Terrain::Rock, "(-9, 0) is rock"), (Terrain::Ridge, "(-9, 0) is a ridge: march does not climb")] {
        let mut g = quiet_game();
        g.test_set_terrain(Hex::new(-9, 0), terrain);
        assert_eq!(g.sight(Hex::new(-9, 0)), Sight::Unseen);
        let msg = g.test_act("march -9 0");
        assert_eq!(stops(&msg), why, "{msg}");
    }
    // Cog stands on the target inside a wall that the squad knows, so a unit is there: one round without a step.
    let mut g = quiet_game();
    g.test_place(3, Hex::new(-4, 0));
    wall(&mut g, Hex::new(-4, 0), Terrain::Rock);
    let before = places(&g);
    let msg = g.test_act("march -4 0");
    assert_eq!((stops(&msg), places(&g), g.round()), ("no unit can get closer", before, 2), "{msg}");
}

/// Puts `terrain` on all 6 hexes next to `h`.
fn wall(g: &mut Game, h: Hex, terrain: Terrain) {
    for n in h.neighbors() {
        g.test_set_terrain(n, terrain);
    }
}

#[test]
fn march_needs_a_way_that_is_not_known_to_be_closed() {
    let to = Hex::new(-4, 0);
    let march = Action::March { to };
    // Rock and ridges close the way, also with a mix of both.
    for terrain in [Terrain::Rock, Terrain::Ridge] {
        let mut g = quiet_game();
        wall(&mut g, to, Terrain::Rock);
        g.test_set_terrain(Hex::new(-3, 0), terrain);
        assert!(to.neighbors().iter().all(|h| g.sight(*h) != Sight::Unseen));
        let before = (g.snapshot(), g.events().len());
        assert!(g.test_rejection("march -4 0").contains("no known way leads to (-4, 0)"));
        assert_eq!((g.snapshot(), g.events().len()), before, "the order costs nothing");
        // One hex of the ring is unseen: the squad does not know that it is rock.
        let gap = Hex::new(-5, 0);
        g.fog.test_forget(gap);
        assert_eq!(g.sight(gap), Sight::Unseen);
        assert_eq!(g.why_not(&march), None);
    }
    // One open hex in the ring is enough. A squad unit in the gap does not close it.
    let mut g = quiet_game();
    wall(&mut g, to, Terrain::Rock);
    g.test_set_terrain(Hex::new(-3, 0), Terrain::Plain);
    assert_eq!(g.why_not(&march), None);
    g.test_place(2, Hex::new(-3, 0));
    assert_eq!(g.why_not(&march), None);
    // The reason of a blocked target stays alone.
    let mut g = quiet_game();
    wall(&mut g, to, Terrain::Rock);
    g.test_set_terrain(to, Terrain::Rock);
    let why = g.why_not(&march).unwrap();
    assert!(why.contains("(-4, 0) is rock") && !why.contains("no known way"), "{why}");
}

const TRACK_STOP: &str = "the squad found newer tracks of the Brassback";

/// `quiet_game` in round `round`. The squad knows a track of the round `known` on (0, 2).
fn game_with_track(round: u32, known: u32) -> Game {
    let mut g = quiet_game();
    g.round = round;
    g.tracks.lay(Hex::new(0, 2), Hex::new(-1, 2), known);
    g.learn_tracks();
    assert_eq!(g.tracks.newest_known().map(|t| t.round), Some(known));
    g
}

/// Tracks of the round `round` toward the west on (-7, 0) to (-10, 0). Ada sees the first one after 2 steps.
fn lay_trail(g: &mut Game, round: u32) {
    // The apex walked to the west, so the hex in the far west has the newest track.
    for q in 7..=10 {
        g.tracks.lay(Hex::new(-q, 0), Hex::new(-q - 1, 0), round);
    }
}

#[test]
fn march_stops_at_the_first_track() {
    for round in [0, 1] {
        let mut g = quiet_game();
        lay_trail(&mut g, round);
        let msg = g.test_act("march -11 0");
        assert_eq!(stops(&msg), TRACK_STOP, "{msg}");
        assert_eq!((places(&g)[0], g.active_ap()), (Hex::new(-2, 0), Some((1, 3))));
        assert!(!msg.contains("Newest track"), "{msg}");
    }
}

#[test]
fn march_passes_the_old_trail_and_names_the_newest_track() {
    let mut g = game_with_track(1, 0);
    lay_trail(&mut g, 0);
    let first = g.events().len();
    let msg = g.test_act("march -12 0");
    assert_eq!(stops(&msg), "the 3 rounds of the order are over", "{msg}");
    assert!(msg.ends_with("AP 3/3. Newest track: (-10, 0) going W, before the landing."), "{msg}");
    // The events of the tracks are as before: one for each newer track.
    let found = |t: &&&str| t.starts_with("The squad finds tracks of the Brassback at ");
    assert_eq!(g.test_event_texts()[first..].iter().filter(found).count(), 4);
    // The next march sees no newer track.
    let msg = g.test_act("march -12 0");
    assert!(!msg.contains("Newest track") && !msg.contains(TRACK_STOP), "{msg}");
}

#[test]
fn march_stops_at_the_first_track_from_after_the_landing() {
    let mut g = game_with_track(1, 0);
    lay_trail(&mut g, 1);
    let msg = g.test_act("march -11 0");
    assert_eq!((stops(&msg), places(&g)[0]), (TRACK_STOP, Hex::new(-2, 0)), "{msg}");
    // The rest of this trail does not stop the next march.
    let msg = g.test_act("march -11 0");
    assert!(!msg.contains(TRACK_STOP) && msg.contains(" Newest track: (-10, 0) going W, "), "{msg}");
}

/// Ada learns a track of round 6 in round 6. The known one is 2 or 3 rounds old.
#[test]
fn march_stops_at_a_fresh_track_only_after_a_cold_one() {
    let march = |known: u32| {
        let mut g = game_with_track(6, known);
        g.tracks.lay(Hex::new(-7, 0), Hex::new(-8, 0), 6);
        g.test_act("march -2 0")
    };
    let warm = march(4);
    assert!(!warm.contains(TRACK_STOP) && warm.contains(" Newest track: (-7, 0) going W, "), "{warm}");
    let cold = march(3);
    assert!(stops(&cold) == TRACK_STOP && !cold.contains("Newest track"), "{cold}");
}
#[test]
fn march_rejections() {
    let reject = |g: &mut Game, action: &str, why: &str| {
        let before = (g.snapshot(), g.events().len());
        let text = g.test_rejection(action);
        assert!(text.contains(why), "{text}");
        assert_eq!(g.why_not(&Action::parse(action).unwrap()).map(|w| text.contains(&w)), Some(true));
        assert_eq!((g.snapshot(), g.events().len()), before, "a rejection changes nothing");
    };
    let mut g = quiet_game();
    reject(&mut g, "march 13 0", "(13, 0) is off the map");
    // The squad starts at (0, 0), (1, 0) and (0, 1).
    reject(&mut g, "march 0 0", "the squad has already arrived at (0, 0)");
    g.test_set_terrain(Hex::new(-3, 0), Terrain::Rock);
    reject(&mut g, "march -3 0", "(-3, 0) is rock");
    g.test_set_terrain(Hex::new(-3, 0), Terrain::Ridge);
    reject(&mut g, "march -3 0", "(-3, 0) is a ridge");

    let mut g = quiet_game();
    wall(&mut g, Hex::new(-4, 0), Terrain::Rock);
    reject(&mut g, "march -4 0", "no known way leads to (-4, 0)");

    let mut g = quiet_game();
    g.test_place(4, Hex::new(-5, 0));
    reject(&mut g, "march -9 0", "an enemy is in sight (a dormant one also counts): Blightling a [4]");
    assert!(g.is_dormant(g.test_entity(4)));
    let mut g = with_apex();
    g.test_place(APEX_ID, Hex::new(-5, 0));
    reject(&mut g, "march -9 0", "an enemy is in sight (a dormant one also counts): Brassback [10]");

    // Another unit than the active one is unstable: 6 kills are mutation 12.
    let mut g = quiet_game();
    g.test_set_kills(2, 5);
    assert_eq!(g.why_not(&Action::March { to: Hex::new(-9, 0) }), None);
    g.test_set_kills(2, 6);
    reject(&mut g, "march -9 0", "Brask [2] is unstable (mutation 12)");

    // Only the offer of the active unit counts.
    let mut g = quiet_game();
    open_offer(&mut g, 2);
    assert_eq!(g.why_not(&Action::March { to: Hex::new(-9, 0) }), None);
    open_offer(&mut g, 1);
    reject(&mut g, "march -9 0", "Ada has an open mutation offer");
}

#[test]
fn march_to_the_landing_zone_leaves_the_turn_open_for_extract() {
    let mut g = quiet_game();
    for (id, q) in [(1, -4), (2, -6), (3, -8)] {
        g.test_place(id, Hex::new(q, 0));
    }
    g.test_make_active(1);
    assert!(g.is_landing(Hex::new(-1, 0)) && !g.is_landing(Hex::new(-2, 0)));
    let msg = g.test_act("march -1 0");
    assert_eq!(stops(&msg), "Ada has 0 AP on the landing zone and can extract", "{msg}");
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((0, 3))));
    // A second march does not stand still: it ends this turn, and the others walk on.
    let mut other = g.test_clone();
    let msg = other.test_act("march -1 0");
    assert!(places(&other)[1] != places(&g)[1] && !msg.contains("Ada has 0 AP"), "{msg}");
    g.test_act("extract");
    assert_eq!(g.extracted(), ["Ada"]);

    // A target outside of the landing zone: the march ends an open turn on the landing zone itself.
    let mut g = quiet_game();
    g.test_place(1, Hex::new(4, 0));
    g.test_make_active(1);
    let msg = g.test_act("march -9 0");
    assert!(!msg.contains("can extract") && g.events().iter().any(|e| e.text == "Ada ends the turn (all AP used)."), "{msg}");
}

/// Two games that differ only in unseen terrain or in a hidden enemy: the same acceptance and the same first step.
#[test]
fn march_never_tells_about_unseen_terrain() {
    for seed in 1..=3 {
        let g = Game::new(seed);
        let hexes: Vec<Hex> = g.map.iter().map(|(h, _)| h).collect();
        let answers = |g: &Game| -> Vec<_> { hexes.iter().map(|h| (g.why_not(&Action::March { to: *h }), g.march_step(*h))).collect() };
        let before = answers(&g);
        assert!(before.iter().any(|(why, _)| why.is_some()) && before.iter().any(|(why, step)| why.is_none() && step.is_some()));
        for terrain in [Terrain::Plain, Terrain::Scrub, Terrain::Rock, Terrain::Ridge] {
            let mut other = g.test_clone();
            for h in hexes.iter().filter(|h| g.sight(**h) == Sight::Unseen) {
                other.map.set(*h, terrain);
            }
            assert_eq!(answers(&other), before, "seed {seed}: {terrain:?}");
        }
    }
    let mut g = quiet_game();
    let to = Hex::new(-9, 0);
    let before = (g.why_not(&Action::March { to }), g.march_step(to));
    g.test_place(4, to);
    assert_eq!((g.why_not(&Action::March { to }), g.march_step(to)), before);
}

#[test]
fn marches_are_deterministic() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        let mut texts = Vec::new();
        for i in 0..30 {
            if g.outcome().is_some() {
                break;
            }
            let to = [Hex::new(-10, 4), Hex::new(4, -10), Hex::new(8, 2)][i % 3];
            texts.push(g.act(&Action::March { to }).or_else(|_| g.act(&Action::EndTurn)));
        }
        (texts, g.snapshot(), g.events().to_vec(), g.rng.clone().next_u64())
    };
    for seed in 1..=5 {
        assert_eq!(run(seed), run(seed), "seed {seed}");
    }
}

// ----- Measurements -----

/// The kind of a stop reason: its text without names and numbers.
fn kind(reason: &str) -> &'static str {
    [
        ("came into sight", "enemy or apex in sight"),
        ("starts hunting", "apex starts hunting"),
        ("lost ", "HP lost"),
        ("died", "unit died"),
        ("reached mutation level", "new mutation level"),
        ("open mutation offer", "open offer"),
        ("unstable", "unstable"),
        ("newer tracks", "newer tracks"),
        ("arrived", "arrived"),
        ("is rock", "target blocked"),
        ("is a ridge", "target blocked"),
        ("rounds of the order", "round limit"),
        ("closer", "no unit closer"),
    ]
    .into_iter()
    .find(|(part, _)| reason.contains(part))
    .map_or("other", |(_, kind)| kind)
}

/// Repeats `march` toward the spawn hex of the apex until the apex comes into sight. The unit with an open offer takes
/// its first bonus. A run ends early at another enemy or at a rejection.
/// `cargo test -p brassblight-core slice26_measurements -- --ignored --nocapture` prints the numbers.
#[test]
#[ignore = "numbers for the report, no check"]
fn slice26_measurements() {
    for planet in Planet::ALL {
        let (mut marches, mut rounds, mut hp_lost) = (Vec::new(), Vec::new(), 0);
        let mut reasons = std::collections::BTreeMap::<&str, u32>::new();
        let mut ends = std::collections::BTreeMap::<String, u32>::new();
        for seed in 1..=20 {
            let mut g = Game::on_planet(seed, planet, &Game::basic_squad());
            // The first step of the apex in round 1 left a track on the spawn hex, or the apex still stands there.
            let here = g.pos(g.test_entity(APEX_ID));
            let to = g.tracks.test_all().iter().find(|t| t.round == 1).map_or(here, |t| t.pos);
            let mut count = 0;
            let end = loop {
                if g.outcome().is_some() {
                    break "expedition over".to_string();
                }
                if g.apex_in_sight() {
                    break "apex in sight".to_string();
                }
                if g.enemy_in_sight() {
                    break "another enemy in sight".to_string();
                }
                if let Some(bonus) = g.offer(g.active_unit()).first().copied() {
                    g.act(&Action::Mutate { bonus, target: None }).unwrap();
                    continue;
                }
                let damage = g.damage_taken;
                match g.act(&Action::March { to }) {
                    Ok(msg) => {
                        count += 1;
                        let kinds: BTreeSet<&str> = stops(&msg).split("; ").map(kind).collect();
                        for k in &kinds {
                            *reasons.entry(k).or_default() += 1;
                        }
                        hp_lost += usize::from(g.damage_taken != damage);
                        if msg.contains("for a moment") {
                            break "an enemy in sight for a moment".to_string();
                        }
                    }
                    Err(why) => break format!("rejected: {}", kind(&why)),
                }
            };
            marches.push(count);
            rounds.push(g.round());
            *ends.entry(end).or_default() += 1;
        }
        let total: u32 = marches.iter().sum();
        println!(
            "{planet}: {total} marches {marches:?}\n  last round {rounds:?}\n  ends {ends:?}\n  stop reasons {reasons:?}\n  \
             marches with lost HP: {hp_lost}"
        );
    }
}
