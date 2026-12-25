//! Tests of slice 23: the blight pods (placement, text, JSON, map), `go` to a pod, `absorb` with its warning, and
//! the sources of the mutation in the event of a new level.

use super::*;
use crate::pod::{POD_BIO, POD_COUNT, POD_MAX_DISTANCE, POD_MIN_DISTANCE, POD_MUTATION, POD_SPACING};

const HERE: Hex = Hex::new(0, 0);
const WEST: Hex = Hex::new(-6, 0);

/// `open_game` (plain map, no enemy near, Ada active on (0, 0)) with one full pod at `at`, no wrecks and no caches.
fn pod_game(at: Hex) -> Game {
    let mut g = open_game();
    g.wrecks.clear();
    g.caches.clear();
    g.pods = vec![Pod { pos: at, absorbed: false }];
    g
}

fn unit_json(g: &Game, id: u32) -> serde_json::Value {
    g.snapshot()["units"].as_array().unwrap().iter().find(|u| u["id"] == id).expect("a unit in sight").clone()
}

#[test]
fn pods_obey_the_placement_rules() {
    let mut different = BTreeSet::new();
    for planet in Planet::ALL {
        for seed in 1..=20 {
            let g = Game::on_planet(seed, planet, &Game::basic_squad());
            let pods = g.pods();
            assert_eq!(pods.len(), POD_COUNT, "{planet} {seed}");
            for (i, p) in pods.iter().enumerate() {
                let at = format!("{planet} {seed}: {p:?}");
                assert!((POD_MIN_DISTANCE..=POD_MAX_DISTANCE).contains(&p.pos.distance(HERE)), "{at}");
                assert!(g.map.is_passable(p.pos) && !p.absorbed, "{at}");
                assert!(g.unit_at(p.pos).is_none() && g.wreck_at(p.pos).is_none(), "{at}");
                assert!(g.caches().iter().all(|c| c.pos != p.pos), "{at}");
                assert!(pods[..i].iter().all(|x| x.pos.distance(p.pos) >= POD_SPACING), "{at}: {pods:?}");
            }
            different.insert(pods.iter().map(|p| p.pos).collect::<Vec<_>>());
        }
    }
    assert!(different.len() > 15, "{}", different.len());
}

#[test]
fn absorb_gives_mutation_and_bio_and_empties_the_pod() {
    let mut g = pod_game(HERE);
    assert_eq!((g.vitals(g.test_entity(1)).ap, unit_json(&g, 1)["mutation"].clone()), (3, serde_json::json!(0)));
    let info = info_for(&g, "absorb");
    assert_eq!((info.ap_cost, info.warning), (1, None));
    let bio = g.materials().bio;
    let text = g.test_act("absorb");
    assert!(text.contains("Ada absorbs the blight pod at (0, 0): +3 mutation, mutation 3/15; +1 bio material."), "{text}");
    assert_eq!(g.vitals(g.test_entity(1)).ap, 2);
    assert_eq!(g.materials().bio, bio + POD_BIO);
    assert!(g.pods()[0].absorbed);
    let ada = unit_json(&g, 1);
    assert_eq!((ada["mutation"].as_u64(), ada["mutation_level"].as_u64()), (Some(u64::from(POD_MUTATION)), Some(1)));
    // Only this unit gets the mutation.
    assert_eq!(unit_json(&g, 2)["mutation"], 0);
    // The offer of level 1 is there at once.
    assert_eq!(ada["mutation_offer"].as_array().unwrap().len(), 3);
    assert_eq!(action_texts(&g).iter().filter(|a| a.starts_with("mutate ")).count(), 3);
    // The estimate is shorter: the blight needs to reach 12 and not 15.
    assert_eq!((ada["turns_in"].as_u64(), unit_json(&g, 2)["turns_in"].as_u64()), (Some(16), Some(19)));
    // The report of each unit has its own pods.
    while g.outcome().is_none() {
        g.test_act("extract");
    }
    assert_eq!(g.unit_reports().iter().map(|r| r.pods).collect::<Vec<_>>(), [1, 0, 0]);
}

#[test]
fn absorb_is_illegal_without_a_full_pod_or_ap() {
    // Not on a pod.
    let mut g = pod_game(WEST);
    assert!(!action_texts(&g).contains(&"absorb".to_string()));
    let why = g.test_rejection("absorb");
    assert!(why.contains("Ada at (0, 0) is not on a blight pod (see the PODS line)"), "{why}");
    // An empty pod.
    let mut g = pod_game(HERE);
    g.test_act("absorb");
    assert!(!action_texts(&g).contains(&"absorb".to_string()));
    let why = g.test_rejection("absorb");
    assert!(why.contains("the blight pod at (0, 0) is already empty"), "{why}");
    // No AP.
    let mut g = pod_game(HERE);
    g.test_set_ap(1, 0);
    assert!(!action_texts(&g).contains(&"absorb".to_string()));
    let why = g.test_rejection("absorb");
    assert!(why.contains("Ada has 0 AP, an absorb needs 1"), "{why}");
    assert!(!g.pods()[0].absorbed);
}

#[test]
fn absorb_warns_from_a_new_mutation_of_12_on() {
    let warning = |blight: u32| {
        let mut g = pod_game(HERE);
        g.test_set_blight(blight);
        let info = info_for(&g, "absorb");
        if let Some(warning) = &info.warning {
            assert!(info.description.contains(warning), "{info:?}");
        }
        info.warning
    };
    assert_eq!(warning(8), None, "new mutation 11");
    let text = warning(9).expect("new mutation 12");
    assert!(text.starts_with("[this pod gives Ada mutation 12: unstable"), "{text}");
    let text = warning(12).expect("new mutation 15");
    assert_eq!(text, "[this pod gives Ada mutation 15: Ada turns at the start of its next turn, before it can act]");
}

#[test]
fn a_unit_with_mutation_15_from_a_pod_turns_at_the_start_of_its_next_turn() {
    let mut g = pod_game(HERE);
    g.test_set_blight(12);
    g.test_act("absorb");
    // Not at once: Ada still has her turn.
    assert_eq!((active_name(&g), unit_json(&g, 1)["mutation"].as_u64()), ("Ada", Some(15)));
    let turned = |g: &Game| g.test_event_texts().iter().any(|t| t.starts_with("Ada mutates completely at "));
    assert!(!turned(&g) && g.unit_reports().is_empty());
    let round = g.round();
    // The other two units end their turns.
    for _ in 0..3 {
        if !turned(&g) {
            g.test_act("end_turn");
        }
    }
    assert!(turned(&g), "{:?}", g.test_event_texts());
    let ada = &g.unit_reports()[0];
    assert_eq!((ada.fate, ada.round, ada.pods), (Fate::Turned, round + 1, 1));
}

#[test]
fn the_event_of_a_new_level_shows_the_sources() {
    let mut g = pod_game(HERE);
    g.test_set_blight(1);
    g.test_set_kills(1, 1);
    g.test_act("absorb");
    let expected = "Ada reaches mutation level 2 (mutation 6 = blight 1 + 2 from kills + 3 from pods)";
    assert!(g.test_event_texts().iter().any(|t| t.starts_with(expected)), "{:?}", g.test_event_texts());
}

#[test]
fn the_text_the_map_and_the_json_show_the_pods() {
    let mut g = pod_game(HERE);
    g.pods.push(Pod { pos: WEST, absorbed: false });
    assert_eq!(lines_with(&g, "PODS: ").len(), 1);
    let line = |g: &Game| lines_with(g, "PODS: ")[0].clone();
    assert!(line(&g).contains("(0, 0) full") && line(&g).contains("(-6, 0) full, 6 hexes W of "), "{}", line(&g));
    // The full pod is on the map, also far away; an empty pod is not.
    assert_eq!(g.map_glyph(WEST), '*');
    g.test_act("absorb");
    assert!(line(&g).contains("(0, 0) empty"), "{}", line(&g));
    let json = g.snapshot()["pods"].clone();
    assert_eq!(json.as_array().unwrap().iter().map(|p| p["absorbed"] == true).collect::<Vec<_>>(), [true, false]);
    assert_eq!(json[1]["pos"], serde_json::to_value(WEST).unwrap());
}

#[test]
fn go_to_an_unseen_full_pod_is_legal() {
    // A real map: the hex of the pod is not seen yet.
    let unseen = |g: &Game| {
        let tiles = g.snapshot()["tiles"].clone();
        g.pods().iter().map(|p| p.pos).find(|h| {
            tiles.as_array().unwrap().iter().any(|t| t["q"] == h.q && t["r"] == h.r && t["visibility"] == "unseen")
        })
    };
    let (mut g, at) = (1..=20)
        .map(Game::new)
        .find_map(|g| unseen(&g).map(|at| (g, at)))
        .expect("a pod on an unseen hex");
    // The same hex without a full pod is not a target.
    let mut empty = Game::new(g.seed());
    empty.pods.clear();
    let why = empty.test_rejection(&format!("go {} {}", at.q, at.r));
    assert!(why.contains("has not been seen yet"), "{why}");
    let text = g.test_act(&format!("go {} {}", at.q, at.r));
    assert!(text.contains(&format!("goes toward {at}")), "{text}");
}

#[test]
fn a_pod_does_not_block_movement() {
    let mut g = pod_game(Hex::new(-1, 0));
    g.test_act("move -1 0");
    assert!(action_texts(&g).contains(&"absorb".to_string()));
    assert!(!g.pods()[0].absorbed, "a move does not absorb");
}

/// The same seed and the same actions give the same game, also with pods.
#[test]
fn a_run_with_pods_is_deterministic() {
    let run = |seed: u64| {
        let mut g = Game::new(seed);
        let mut absorbed = 0;
        for _ in 0..120 {
            if g.outcome().is_some() {
                break;
            }
            let texts = action_texts(&g);
            if texts.iter().any(|a| a == "absorb") {
                g.test_act("absorb");
                absorbed += 1;
                continue;
            }
            let full = g.pods().iter().find(|p| !p.absorbed).map(|p| Action::Go { to: p.pos });
            if full.is_none_or(|go| g.act(&go).is_err()) {
                g.test_act("end_turn");
            }
        }
        (g.snapshot(), g.render_text(), absorbed)
    };
    let mut total = 0;
    for seed in 1..=3 {
        let (a, b) = (run(seed), run(seed));
        assert_eq!(a, b, "seed {seed}");
        total += a.2;
    }
    assert!(total > 0, "the squad absorbs a pod");
}
