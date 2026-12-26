//! Tests of slice 25: `go` into unseen ground with a new path on the way, the warnings of aim and salvage, and the
//! FAR SIGN line that does not look like an apex sign.

use super::*;

const CHANGED: &str = " The route changed: new ground came into sight.";

/// `open_game` (plain map, no enemy near, Ada active at (0, 0)) in which Ada has `ap` AP.
fn walk_game(ap: u32) -> Game {
    let mut g = open_game();
    g.test_set_ap(1, ap);
    g
}

/// Sets the terrain of these hexes, which the squad has not seen.
fn hide(g: &mut Game, terrain: Terrain, hexes: &[(i32, i32)]) {
    for (q, r) in hexes {
        let h = Hex::new(*q, *r);
        assert_eq!(g.sight(h), Sight::Unseen, "{h}");
        g.test_set_terrain(h, terrain);
    }
}

fn ada(g: &Game) -> Hex {
    g.pos(g.test_entity(1))
}

/// The hexes that Ada entered with `move` in the events from `first` on.
fn steps_of_ada(g: &Game, first: usize) -> Vec<Hex> {
    let hex = |text: &&str| {
        let (q, r) = text.strip_prefix("Ada moves to (")?.split_once(')')?.0.split_once(", ")?;
        Some(Hex::new(q.parse().unwrap(), r.parse().unwrap()))
    };
    g.test_event_texts()[first..].iter().filter_map(hex).collect()
}

// ----- go -----

#[test]
fn go_walks_toward_an_unseen_hex_and_reveals_ground() {
    let mut g = open_game();
    let (to, new) = (Hex::new(-9, 0), Hex::new(-7, 0));
    assert_eq!((g.sight(to), g.sight(new)), (Sight::Unseen, Sight::Unseen));
    let preview = g.go_preview(to).unwrap();
    assert_eq!((preview.steps, preview.ap_cost, preview.through_unseen), (9, 3, true));
    assert!(!g.go_preview(Hex::new(-4, 0)).unwrap().through_unseen, "a way over seen hexes only");
    let msg = g.test_act("go -9 0");
    assert_eq!(msg, "Ada goes toward (-9, 0): 3 steps, now at (-3, 0), AP left: 0. Stopped: out of AP.");
    assert_eq!((g.sight(new), g.sight(to)), (Sight::Visible, Sight::Unseen));
}

#[test]
fn go_takes_a_new_path_around_hidden_ground_in_the_same_action() {
    // The only shortest way to (-9, 0) is the straight line, and (-7, 0) on it is blocked.
    for terrain in [Terrain::Rock, Terrain::Ridge] {
        let mut g = walk_game(12);
        hide(&mut g, terrain, &[(-7, 0)]);
        assert!(g.go_path(Hex::new(-9, 0)).unwrap().contains(&Hex::new(-7, 0)));
        let first = g.events().len();
        let msg = g.test_act("go -9 0");
        assert_eq!(
            msg,
            format!(
                "Ada goes toward (-9, 0): 10 steps, now at (-9, 0), AP left: 2.{CHANGED} Whole route: 10 steps, 10 done \
                 (straight distance 9). Stopped: reached (-9, 0)."
            )
        );
        let steps = steps_of_ada(&g, first);
        assert!(steps.len() == 10 && steps.iter().all(|h| g.map.is_passable(*h) && !g.map.is_high(*h)), "{steps:?}");
    }
    // Out of AP on the way: the whole route is the steps done and the steps of the newest path.
    let mut g = walk_game(3);
    hide(&mut g, Terrain::Rock, &[(-7, 0)]);
    let msg = g.test_act("go -9 0");
    assert!(msg.ends_with(&format!("{CHANGED} Whole route: 10 steps, 3 done (straight distance 9). Stopped: out of AP.")), "{msg}");
    assert_eq!(g.sight(Hex::new(-7, 0)), Sight::Visible);
}

#[test]
fn go_stops_when_the_unseen_target_is_blocked() {
    let to = Hex::new(-9, 0);
    for (terrain, why) in [
        (Terrain::Rock, "(-9, 0) is rock"),
        (Terrain::Ridge, "(-9, 0) is a ridge: go does not climb; walk next to it, then 'climb -9 0'"),
    ] {
        let mut g = walk_game(12);
        hide(&mut g, terrain, &[(-9, 0)]);
        // The preview does not tell it.
        assert_eq!(g.go_preview(to), open_game().go_preview(to).map(|p| GoPreview { ap_cost: 9, ..p }));
        let msg = g.test_act("go -9 0");
        assert_eq!(msg, format!("Ada goes toward (-9, 0): 4 steps, now at (-4, 0), AP left: 8. Stopped: {why}."));
        assert_eq!((ada(&g), active_name(&g)), (Hex::new(-4, 0), "Ada"));
        // Now the squad knows it: a rejection with the same reason.
        assert!(g.test_rejection("go -9 0").contains(why));
    }
}

#[test]
fn go_stops_when_new_ground_leaves_no_path() {
    for (terrain, why) in [
        (Terrain::Rock, "rock blocks every known route to (-9, 0); mine a rock or pick another hex"),
        (Terrain::Ridge, "ridges block every known route to (-9, 0); go does not climb"),
    ] {
        let mut g = walk_game(30);
        let ring: Vec<(i32, i32)> = Hex::new(-9, 0).neighbors().iter().map(|h| (h.q, h.r)).collect();
        hide(&mut g, terrain, &ring);
        let msg = g.test_act("go -9 0");
        assert!(msg.ends_with(&format!(" Stopped: {why}.")) && !msg.contains("Whole route"), "{msg}");
        assert_ne!(ada(&g), Hex::new(-9, 0));
    }
}

/// Fog safety: other terrain under the fog changes no preview and no reason, for each hex of the map.
#[test]
fn go_never_tells_about_unseen_terrain() {
    for seed in 1..=3 {
        let g = Game::new(seed);
        let hexes: Vec<Hex> = g.map.iter().map(|(h, _)| h).collect();
        let answers = |g: &Game| -> Vec<_> {
            hexes.iter().map(|h| (g.go_preview(*h), g.why_not(&Action::Go { to: *h }))).collect()
        };
        let before = answers(&g);
        let accepted = |h: &Hex| before[hexes.iter().position(|x| x == h).unwrap()].1.is_none();
        for terrain in [Terrain::Plain, Terrain::Scrub, Terrain::Rock, Terrain::Ridge] {
            let mut other = Game::new(seed);
            for h in hexes.iter().filter(|h| g.sight(**h) == Sight::Unseen) {
                other.map.set(*h, terrain);
            }
            assert_eq!(answers(&other), before, "seed {seed}: {terrain:?}");
            for h in hexes.iter().filter(|h| h.distance(ORIGIN) == 12 && h.q % 3 == 0) {
                assert_eq!(other.test_clone().act(&Action::Go { to: *h }).is_ok(), accepted(h), "seed {seed}: {h}");
            }
        }
    }
    // A hidden enemy on the target changes nothing too.
    let to = Hex::new(-9, 0);
    let mut g = open_game();
    g.test_place(4, to);
    assert_eq!(g.go_preview(to), open_game().go_preview(to));
}

#[test]
fn go_into_unseen_ground_stops_for_an_enemy_and_for_the_hunt() {
    // Blightling a on the target comes into sight at distance 5. The enemy is the only reason.
    let mut g = walk_game(12);
    g.test_place(4, Hex::new(-9, 0));
    let msg = g.test_act("go -9 0");
    assert_eq!(
        msg,
        "Ada goes toward (-9, 0): 4 steps, now at (-4, 0), AP left: 8. Stopped: enemy now in sight: Blightling a [4]."
    );
    assert!(g.is_dormant(g.test_entity(4)));

    // The apex behind a wall starts to hunt, out of sight.
    let mut g = Game::new(1);
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    for r in -8..=12 {
        g.test_set_terrain(Hex::new(-4, r), Terrain::Rock);
    }
    g.test_place(APEX_ID, Hex::new(-6, 0));
    g.test_set_ap(1, 12);
    // An unseen hex in front of the wall. The second step is 4 hexes from the apex.
    let to = Hex::new(-3, 0);
    g.fog.test_forget(to);
    assert!(g.is_roaming(g.test_entity(APEX_ID)) && g.go_preview(to).unwrap().through_unseen);
    let msg = g.test_act("go -3 0");
    assert_eq!(msg, "Ada goes toward (-3, 0): 2 steps, now at (-2, 0), AP left: 10. Stopped: the Brassback starts hunting.");
}

/// The case of player 1 in cycle 44: on this seed `go 0 -5` stopped after 2 of 6 steps at the ridge (1, -3).
#[test]
fn go_does_not_stop_at_the_hidden_ridge_of_player_1() {
    let mut g = Game::new(400264506);
    assert_eq!(g.map.get(Hex::new(1, -3)), Some(Terrain::Ridge));
    let msg = g.test_act("go 0 -5");
    assert!(msg.starts_with("Ada goes toward (0, -5): 3 steps, ") && msg.ends_with(" Stopped: out of AP."), "{msg}");
}

#[test]
fn walks_into_the_fog_are_deterministic() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        let mut texts = Vec::new();
        for i in 0..40 {
            if g.outcome().is_some() {
                break;
            }
            let to = [Hex::new(-12, 4), Hex::new(4, -12), Hex::new(8, 4)][i % 3];
            texts.push(g.act(&Action::Go { to }).or_else(|_| g.act(&Action::EndTurn)));
        }
        (texts, g.snapshot(), g.events().to_vec(), g.rng.clone().next_u64())
    };
    let mut changed = 0;
    for seed in 1..=5 {
        let (a, b) = (run(seed), run(seed));
        assert_eq!(a, b, "seed {seed}");
        changed += a.0.iter().flatten().filter(|text| text.contains(CHANGED)).count();
    }
    assert!(changed > 0, "no walk with a new path");
}

/// The step counts and the stop reasons of real maps: no `go` enters blocked ground or ends without a reason.
#[test]
fn go_never_needs_a_step_that_is_not_possible() {
    for seed in 1..=20 {
        let mut g = Game::new(seed);
        for to in [Hex::new(-12, 4), Hex::new(4, -12), Hex::new(12, -4), Hex::new(-4, 12)] {
            g.test_make_active(1);
            g.test_set_ap(1, 9);
            if let Ok(msg) = g.act(&Action::Go { to }) {
                assert!(!msg.contains("is not possible") && !msg.contains("Stopped: ."), "seed {seed}: {msg}");
            }
            if g.outcome().is_some() || g.entity_by_id(1).is_none() {
                break;
            }
        }
    }
}

// ----- The warnings -----

#[test]
fn salvage_warns_only_without_ap_and_with_a_discard() {
    // Ada stands on a wreck with Patch outside the landing zone, and Blightling a is 5 hexes away.
    let salvage = |ap: u32, awake: bool, at_start: bool| {
        let mut g = open_game();
        let at = Hex::new(-4, 0);
        g.wrecks = vec![Wreck { pos: at, content: Card::Patch, salvaged: false }];
        g.test_place(1, at);
        g.test_place(4, Hex::new(-9, 0));
        if awake {
            g.test_wake(4);
        }
        g.test_set_hand(1, &[]);
        g.test_set_ap(1, ap);
        g.test_set_awake_enemy_at_turn_start(at_start);
        g
    };
    let warning = "[AP after the salvage: 0; the end of this turn discards the new cards: patch, patch]";
    for (ap, awake, at_start, warns) in [
        (1, true, true, true),
        // One AP is left for a card.
        (2, true, true, false),
        // The unit keeps the hand: no awake enemy, or the enemy only woke during this turn.
        (1, false, false, false),
        (1, true, false, false),
    ] {
        let mut g = salvage(ap, awake, at_start);
        let info = info_for(&g, "salvage");
        let case = format!("{ap} {awake} {at_start}: {info:?}");
        assert_eq!(info.warning.as_deref(), warns.then_some(warning), "{case}");
        assert_eq!(info.description.ends_with(warning), warns, "{case}");
        // The end of the turn does what the warning says.
        g.test_act("salvage");
        if ap == 1 {
            let text = "Ada discards the unplayed hand (Blightling a [4] is awake, 5 hexes away): patch, patch.";
            let lost = g.test_event_texts().contains(&text);
            assert_eq!(lost, warns, "{case}");
        }
    }
}

/// `p2` in cycle 44: Ada (range 4) plays Aim, and the only enemy is 5 hexes away.
#[test]
fn aim_warns_without_an_enemy_in_range_and_stays_legal() {
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Aim]);
    g.test_place(4, Hex::new(-5, 0));
    let warning = info_for(&g, "play aim").warning.expect("a warning");
    // Aim, a step and an attack cost 4 AP: the text does not name the move.
    assert!(warning.contains("aim ends with this turn") && !warning.contains("first"), "{warning}");
    g.test_act("play aim");
    let mut g = open_game();
    g.test_set_hand(1, &[Card::Aim]);
    g.test_place(4, Hex::new(-4, 0));
    assert_eq!(info_for(&g, "play aim").warning, None);
}

#[test]
fn the_far_sign_names_the_apex_that_it_is_not_while_it_lives() {
    for planet in Planet::ALL {
        let mut g = Game::on_planet(1, planet, &Game::basic_squad());
        for id in 5..=9 {
            g.test_remove(id);
        }
        g.test_place(4, Hex::new(-9, 0));
        let not = format!(" (not the {})", planet.apex().name);
        let line = g.far_sign_line().expect("a far sign");
        assert!(line.starts_with("FAR SIGN: ") && line.ends_with(&not), "{line}");
        assert!(g.render_text_compact().contains(&format!("\n{line}\n")));
        g.test_damage(APEX_ID, 99);
        assert_eq!(g.far_sign_line().as_deref(), line.strip_suffix(&not));
    }
}

// ----- Measurements -----

/// From the start the first unit repeats `go` toward the spawn hex of the apex, and the other units end their turns.
/// `cargo test -p brassblight-core slice25_measurements -- --ignored --nocapture` prints the numbers.
#[test]
#[ignore = "numbers for the report, no check"]
fn slice25_measurements() {
    for planet in Planet::ALL {
        let (mut in_sight, mut goes, mut no_path, mut changed, mut blocked_target) = (Vec::new(), 0, 0, 0, 0);
        for seed in 1..=20 {
            let mut g = Game::on_planet(seed, planet, &Game::basic_squad());
            // The first step of the apex in round 1 left a track on the spawn hex, or the apex still stands there.
            let here = g.pos(g.test_entity(APEX_ID));
            let to = g.tracks.test_all().iter().find(|t| t.round == 1).map_or(here, |t| t.pos);
            let walker = g.unit(g.active_unit()).id;
            while g.outcome().is_none() && g.round() <= 8 && g.entity_by_id(walker).is_some() {
                if g.entity_by_id(APEX_ID).is_some_and(|e| g.in_sight(e)) {
                    in_sight.push(g.round());
                    break;
                }
                if g.unit(g.active_unit()).id != walker {
                    g.act(&Action::EndTurn).unwrap();
                    continue;
                }
                let done = g.act(&Action::Go { to });
                goes += 1;
                let text = done.clone().unwrap_or_else(|why| why);
                changed += usize::from(text.contains(CHANGED));
                no_path += usize::from(text.contains(" every known route ") || text.contains("no free path"));
                blocked_target += usize::from(text.contains(&format!("{to} is ")));
                if done.is_err() {
                    g.act(&Action::EndTurn).unwrap();
                }
            }
        }
        println!(
            "{planet}: apex in sight by round 8 in {} of 20 runs (rounds {in_sight:?}); {goes} go actions, {no_path} with no \
             path, {blocked_target} with a blocked target, {changed} with a new route",
            in_sight.len()
        );
    }
}
