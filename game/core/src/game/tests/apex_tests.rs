//! Tests of slice 8: the apex monster (spawn, roaming, hunting, carapace, sign), the new goal, the
//! extraction with 0 AP, and the `rush` and `grow` measurement.

use super::*;
use crate::apex::{
    APEX_DAMAGE, APEX_HP, ROAM_MIN_DISTANCE, SPAWN_MAX_DISTANCE, SPAWN_MIN_DISTANCE, WAYPOINT_MAX_DISTANCE,
};

/// `open_game` with the roaming apex on `at`.
fn open_game_with_apex(at: Hex) -> Game {
    let mut g = Game::new(1);
    g.test_clear_map();
    let east = [(11, 0), (11, -3), (11, -6), (11, -9), (8, 3), (5, 6)];
    // The apex moves out of the way first.
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip(east) {
        g.test_place(id, Hex::new(q, r));
    }
    g.test_place(APEX_ID, at);
    g
}

fn apex_pos(g: &Game) -> Hex {
    g.pos(g.test_entity(APEX_ID))
}

fn apex_hp(g: &Game) -> u32 {
    g.vitals(g.test_entity(APEX_ID)).hp
}

// ----- Spawn, roaming, hunting -----

#[test]
fn the_apex_spawns_far_away_and_roams() {
    for seed in 1..=50 {
        let g = Game::new(seed);
        let e = g.test_entity(APEX_ID);
        let (u, s) = (g.unit(e), g.stats(e));
        assert_eq!((u.name.as_str(), u.faction, g.glyph(e)), ("Brassback", Faction::Enemy, 'A'));
        assert_eq!((s.max_hp, s.damage, s.speed, s.max_ap, s.range), (APEX_HP, APEX_DAMAGE, 4, 3, 1));
        let at = apex_pos(&g);
        assert!((SPAWN_MIN_DISTANCE..=SPAWN_MAX_DISTANCE).contains(&at.distance(ORIGIN)), "seed {seed}: {at}");
        assert!(g.map.is_passable(at));
        assert!(g.map.bfs(ORIGIN, |h| g.map.is_passable(h)).contains_key(&at), "seed {seed}: {at}");
        assert_eq!(g.units.iter().filter(|x| g.pos(**x) == at).count(), 1);
        assert_eq!(g.apex_state(), ApexState::Roaming);
    }
}

#[test]
fn same_seed_and_actions_give_the_same_apex_path() {
    let path = |seed: u64| {
        let mut g = Game::new(seed);
        let mut path = vec![apex_pos(&g)];
        while g.round() < 14 && g.outcome().is_none() {
            g.test_act("end_turn");
            path.push(apex_pos(&g));
        }
        path
    };
    let mut different = BTreeSet::new();
    for seed in 1..=5 {
        let p = path(seed);
        assert_eq!(p, path(seed), "seed {seed}");
        assert!(p.windows(2).all(|w| w[0].distance(w[1]) <= 1), "1 hex on each turn: {p:?}");
        assert!(p.iter().collect::<BTreeSet<_>>().len() > 5, "it moves: {p:?}");
        different.insert(format!("{p:?}"));
    }
    assert_eq!(different.len(), 5);
}

#[test]
fn a_roaming_apex_stays_away_from_the_landing_zone_for_40_turns() {
    for seed in 1..=20 {
        let mut g = Game::new(seed);
        let mut moved = 0;
        for turn in 1..=40 {
            let before = apex_pos(&g);
            g.test_make_active(APEX_ID);
            g.roam();
            let at = apex_pos(&g);
            assert!(at.distance(ORIGIN) >= ROAM_MIN_DISTANCE, "seed {seed}, turn {turn}: {at}");
            assert!(g.map.is_passable(at));
            let e = g.test_entity(APEX_ID);
            let waypoint = g.world.get::<Apex>(e).unwrap().waypoint.expect("a waypoint");
            assert!((ROAM_MIN_DISTANCE..=WAYPOINT_MAX_DISTANCE).contains(&waypoint.distance(ORIGIN)));
            assert!(g.is_roaming(e), "seed {seed}: the squad on the landing zone does not wake it");
            moved += before.distance(at);
        }
        assert_eq!(moved, 40, "seed {seed}: 1 hex on each turn");
    }
}

#[test]
fn the_apex_starts_to_hunt_at_distance_4() {
    let mut g = open_game_with_apex(Hex::new(-6, 0));
    // Ada at distance 5: it still roams, and it does not count for the card discard.
    g.test_place(1, Hex::new(-1, 0));
    let e = g.test_entity(APEX_ID);
    assert!(g.in_sight(e) && g.is_roaming(e) && !g.is_dormant(e));
    assert!(!g.awake_enemy_in_sight());
    assert_eq!((g.apex_state(), g.snapshot()["apex"]["state"].clone()), (ApexState::Roaming, "roaming".into()));
    let text = g.render_text();
    assert!(text.contains("| APEX roaming |"), "{text}");
    let threat = threat_line(&text, "Brassback [10]");
    assert!(threat.contains("roaming, does not attack") && threat.contains("within 4 hexes"), "{threat}");
    assert_eq!(threat_json(&g, APEX_ID)["roaming"], true);
    assert_eq!(threat_json(&g, APEX_ID)["dormant"], false);
    // The move to distance 4 has the wake tag, and wakes it.
    assert!(info_for(&g, "move -2 0").description.ends_with(" [wakes Brassback]"));
    g.test_act("move -2 0");
    assert!(!g.is_roaming(e) && g.awake_enemy_in_sight());
    assert!(g.test_event_texts().contains(&"Brassback [10] at (-6, 0) notices the squad and starts hunting."));
    assert_eq!((g.apex_state(), g.snapshot()["apex"]["state"].clone()), (ApexState::Hunting, "hunting".into()));
    // It hunts for the rest of the game, also when the squad is far away.
    g.test_place(1, Hex::new(0, -1));
    assert_eq!(g.apex_state(), ApexState::Hunting);
    // It uses the normal enemy AI: it walks to the squad and attacks.
    let first = g.events().len();
    while g.round() < 4 {
        g.test_act("end_turn");
    }
    assert!(g.test_event_texts()[first..].iter().any(|t| t.starts_with("Brassback attacks ")), "{:?}", g.test_event_texts());
}

#[test]
fn the_apex_starts_to_hunt_after_damage() {
    let mut g = open_game_with_apex(Hex::new(-12, 0));
    let e = g.test_entity(APEX_ID);
    assert!(g.is_roaming(e));
    // Without a wake by distance: Ada (range 4) attacks an apex that is made to roam again.
    g.test_place(1, Hex::new(-8, 0));
    g.test_set_dormant(APEX_ID);
    assert!(g.is_roaming(e));
    g.test_force_rolls(&[0]);
    g.test_act("attack 10");
    assert!(!g.is_roaming(e));
    assert_eq!(g.apex_state(), ApexState::Hunting);
}

// ----- Carapace -----

#[test]
fn the_carapace_takes_damage_off_and_mutation_ignores_it() {
    // (mutation level, claw, damage of the attack)
    for (level, claw, damage) in [(0, false, 1), (1, false, 2), (2, false, 3), (0, true, 2)] {
        let mut g = open_game_with_apex(Hex::new(-1, 0));
        g.test_set_hand(1, &[Card::Jab]);
        // The level comes from the mutation value: 3 for each level.
        g.test_set_blight(3 * level);
        if claw {
            let e = g.test_entity(1);
            let mut m = g.world.get_mut::<Mutation>(e).unwrap();
            (m.level, m.offer) = (1, vec![Bonus::Claw]);
            g.test_act("mutate claw");
        }
        let note = match Game::SQUAD_DAMAGE + u32::from(claw) - damage {
            0 => String::new(),
            n => format!(" (carapace -{n})"),
        };
        let info = info_for(&g, "attack 10");
        assert!(info.description.contains(&format!(", {damage} damage{note}, ")), "{}", info.description);
        // A jab always does at least 1 damage, and the carapace never raises it.
        let info = info_for(&g, "play jab 10");
        assert!(info.description.contains(", 1 damage, "), "{}", info.description);
        g.test_force_rolls(&[0, 0]);
        let msg = g.test_act("attack 10");
        let hp = APEX_HP - damage;
        assert!(msg.contains(&format!("HIT for {damage} damage{note}. Brassback HP {hp}/{APEX_HP}.")), "{msg}");
        assert_eq!(apex_hp(&g), hp);
        let msg = g.test_act("play jab 10");
        assert!(msg.contains(&format!("HIT for 1 damage. Brassback HP {}/{APEX_HP}.", hp - 1)), "{msg}");
    }
}

// ----- The goal -----

#[test]
fn the_goal_is_the_apex() {
    // Three Blightling kills alone: a retreat.
    let mut g = open_game();
    three_kills(&mut g);
    for _ in 0..3 {
        g.test_act("extract");
    }
    assert_eq!(g.outcome(), Some(Outcome::Retreat));
    // The apex kill with a real attack, no other kill, one unit extracts: a victory.
    let mut g = open_game_with_apex(Hex::new(-1, 0));
    g.test_set_hp(APEX_ID, 1);
    g.test_force_rolls(&[0]);
    g.test_act("attack 10");
    assert!(g.test_event_texts().contains(&"The Brassback is destroyed. Return to the landing zone."));
    assert_eq!((g.outcome(), g.kills(), g.apex_state()), (None, 1, ApexState::Dead));
    assert_eq!(g.snapshot()["apex"]["state"], "dead");
    assert_eq!(g.mutation(g.test_entity(1)), Some(KILL_MUTATION), "a kill gives mutation");
    g.test_damage(2, 99);
    g.test_damage(3, 99);
    g.test_act("extract");
    assert_eq!(g.outcome(), Some(Outcome::Victory));
    // All units die: a defeat, also after the apex kill.
    let mut g = open_game();
    kill_apex(&mut g);
    for id in [1, 2, 3] {
        g.test_damage(id, 99);
    }
    assert_eq!(g.outcome(), Some(Outcome::Defeat));
}

// ----- Extract with 0 AP -----

#[test]
fn a_unit_that_enters_the_landing_zone_with_its_last_ap_can_extract() {
    let mut g = open_game();
    g.test_place(1, Hex::new(-4, 0));
    g.test_make_active(1);
    g.test_act("go -1 0");
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((0, 3))));
    assert_eq!(action_texts(&g), ["extract", "end_turn"]);
    // An open offer is listed too.
    let e = g.test_entity(1);
    let mut m = g.world.get_mut::<Mutation>(e).unwrap();
    (m.level, m.offer) = (1, vec![Bonus::Hide]);
    assert_eq!(action_texts(&g), ["mutate hide", "extract", "end_turn"]);
    let round = g.round();
    g.test_act("extract");
    assert_eq!((g.extracted(), g.round()), (vec!["Ada"], round));
}

#[test]
fn a_unit_that_starts_in_the_landing_zone_ends_its_turn_at_0_ap() {
    let use_all_ap = |g: &mut Game| {
        for to in ["move -1 0", "move -1 1", "move -1 0"] {
            g.test_act(to);
        }
    };
    // The apex is alive.
    let mut g = open_game();
    use_all_ap(&mut g);
    assert!(g.is_landing(g.pos(g.test_entity(1))));
    assert_eq!(active_name(&g), "Cog");
    assert!(g.test_event_texts().contains(&"Ada ends the turn (all AP used)."));
    // The apex is dead: the turn goes on.
    let mut g = open_game();
    kill_apex(&mut g);
    use_all_ap(&mut g);
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((0, 3))));
    assert_eq!(action_texts(&g), ["extract", "end_turn"]);
    g.test_act("end_turn");
    assert_eq!(active_name(&g), "Cog");
}

// ----- The apex sign -----

#[test]
fn the_apex_sign_shows_direction_and_band() {
    let line = |g: &Game| lines_with(g, "APEX SIGN: ");
    // (apex, nearest unit, direction, band). Ada (0, 0), Brask (1, 0), Cog (0, 1).
    let cases = [
        (Hex::new(-6, 0), "Ada [1]", 1, "W", "4-6"),
        (Hex::new(-9, 0), "Ada [1]", 1, "W", "7-9"),
        (Hex::new(12, -11), "Brask [2]", 2, "NE", "10-12"),
        (Hex::new(0, 11), "Cog [3]", 3, "SE", "10-12"),
        (Hex::new(0, -8), "Ada [1]", 1, "NW", "7-9"),
    ];
    for (at, who, id, direction, band) in cases {
        let g = open_game_with_apex(at);
        assert_eq!(line(&g), [format!("APEX SIGN: the Brassback is to the {direction} of {who}, {band} hexes away")]);
        assert!(g.render_text_compact().contains("\nAPEX SIGN: "));
        let json = g.snapshot()["apex"].clone();
        assert_eq!(json["sign"], serde_json::json!({ "unit": id, "direction": direction, "band": band }));
        assert!(json["hp"].is_null(), "{json}");
        // Not in the signs of the Blightlings.
        assert!(g.signs().is_empty(), "{at}: {:?}", g.signs());
        assert!(!lines_with(&g, "FAR SIGN").iter().any(|l| l.contains("Brassback")));
    }
    // More than 12 hexes away.
    let mut g = open_game_with_apex(Hex::new(12, 0));
    for (id, r) in [(1, 0), (2, 1), (3, 2)] {
        g.test_place(id, Hex::new(-3, r));
    }
    assert_eq!(line(&g), ["APEX SIGN: the Brassback is to the E of Ada [1], 13+ hexes away"]);
    // Hidden behind a rock: band 1-3.
    let mut g = open_game_with_apex(Hex::new(-2, 0));
    g.test_set_terrain(Hex::new(-1, 0), Terrain::Rock);
    assert_eq!(line(&g), ["APEX SIGN: the Brassback is to the W of Ada [1], 1-3 hexes away"]);
    // In sight or dead: no sign.
    let mut g = open_game_with_apex(Hex::new(-5, 0));
    assert!(line(&g).is_empty() && g.apex_sign().is_none());
    let json = g.snapshot()["apex"].clone();
    assert!(json["sign"].is_null());
    assert_eq!(json["hp"], APEX_HP);
    kill_apex(&mut g);
    assert!(line(&g).is_empty() && g.snapshot()["apex"]["sign"].is_null());
}

#[test]
fn a_hidden_apex_position_is_not_in_the_state() {
    // The state is the same for two hidden positions with the same sign.
    let state = |at: Hex| {
        let g = open_game_with_apex(at);
        assert!(!g.in_sight(g.test_entity(APEX_ID)));
        (g.snapshot(), g.render_text(), g.legal_actions().len())
    };
    let (a, b) = (state(Hex::new(-8, 0)), state(Hex::new(-9, 1)));
    assert_eq!(a, b);
    let keys: Vec<&String> = a.0["apex"].as_object().unwrap().keys().collect();
    assert!(!keys.iter().any(|k| ["pos", "q", "r", "waypoint"].contains(&k.as_str())), "{keys:?}");
    // The spawns too: no unit entry, no id.
    for seed in 1..=5 {
        let snap = Game::new(seed).snapshot();
        assert!(snap["units"].as_array().unwrap().iter().all(|u| u["id"] != APEX_ID));
        assert!(!snap["turn_order"].to_string().contains("10"));
    }
}

// ----- Measurement -----

/// Kills of Blightlings before the squad goes to the apex.
const RUSH: u32 = 0;
const GROW: u32 = 2;

/// Both scripts: take the first offered bonus; attack the apex when possible, else the enemy with the
/// lowest HP (with Aim first when there is AP for it); else jab, brace; else walk (or climb) to the
/// target. The target of all units is the apex after `first_kills` kills, before that the Blightling
/// nearest to the squad. The script reads the position of the target directly: the signs give a player
/// nearly the same. After the apex kill, at a blight warning or from round 17 on, the squad goes home
/// and extracts.
fn apex_policy(g: &Game, first_kills: u32) -> Action {
    let legal = g.legal_actions_raw();
    if matches!(legal[0], Action::Mutate { .. }) {
        return legal[0].clone();
    }
    let me = g.active_unit();
    let here = g.pos(me);
    let home = g.apex().is_none() || g.round() >= 17 || !g.blight_warnings().is_empty();
    if home && legal.contains(&Action::Extract) {
        return Action::Extract;
    }
    let by_value = |id: u32| (id != APEX_ID, g.vitals(g.test_entity(id)).hp, id);
    if !home || g.apex().is_none() {
        let attack = legal.iter().filter_map(|a| if let Action::Attack { target } = a { Some(*target) } else { None });
        if let Some(target) = attack.min_by_key(|id| by_value(*id)) {
            let aim = Action::Play { card: Card::Aim, target: None };
            let enough = g.vitals(me).ap > Action::ATTACK_AP;
            return if enough && legal.contains(&aim) { aim } else { Action::Attack { target } };
        }
        let jab = |a: &&Action| matches!(a, Action::Play { card: Card::Jab, .. });
        if let Some(a) = legal.iter().find(jab) {
            return a.clone();
        }
    }
    let targets: Vec<Hex> = if home {
        vec![ORIGIN]
    } else {
        let squad: Vec<Hex> =
            g.units.iter().filter(|e| g.unit(**e).faction == Faction::Squad).map(|e| g.pos(*e)).collect();
        let far = |h: Hex| squad.iter().map(|s| s.distance(h)).sum::<i32>();
        let hunt_apex = g.kills() >= first_kills;
        g.units
            .iter()
            .filter(|e| g.unit(**e).faction == Faction::Enemy && g.is_apex(**e) == hunt_apex)
            .map(|e| g.pos(*e))
            .min_by_key(|h| (far(*h), *h))
            .into_iter()
            .collect()
    };
    let range = g.stats(me).range as i32;
    let in_range = !home && targets.iter().any(|t| t.distance(here) <= range && g.fog.is_visible(*t));
    let brace = Action::Play { card: Card::Brace, target: None };
    if in_range {
        return if legal.contains(&brace) { brace } else { Action::EndTurn };
    }
    let occupied: BTreeSet<Hex> = g.units.iter().map(|e| g.pos(*e)).collect();
    ai::first_step_toward(&g.map, here, &occupied, &targets)
        .map(|to| if g.map.is_high(to) && !g.map.is_high(here) { Action::Climb { to } } else { Action::Move { to } })
        .filter(|a| legal.contains(a))
        .unwrap_or(Action::EndTurn)
}

/// The result of one script on seeds 1-20.
struct Measured {
    victories: u32,
    text: String,
}

/// Plays the script with these apex values on the given seeds.
fn measure_apex(
    seeds: std::ops::RangeInclusive<u64>,
    first_kills: u32,
    apex_hp: u32,
    apex_damage: u32,
) -> Measured {
    let (mut victories, mut retreats, mut defeats, mut deaths) = (0, 0, 0, 0);
    let mut rounds: Vec<i32> = Vec::new();
    let label = format!("{}-{}", seeds.start(), seeds.end());
    for seed in seeds {
        let mut g = Game::new(seed);
        let e = g.test_entity(APEX_ID);
        let mut stats = g.world.get_mut::<Stats>(e).unwrap();
        (stats.max_hp, stats.damage) = (apex_hp, apex_damage);
        g.test_set_hp(APEX_ID, apex_hp);
        for _ in 0..1000 {
            if g.outcome().is_some() {
                break;
            }
            let action = apex_policy(&g, first_kills);
            g.act(&action).unwrap_or_else(|e| panic!("seed {seed}: {action}: {e}"));
        }
        match g.outcome().unwrap_or_else(|| panic!("seed {seed} does not end")) {
            Outcome::Victory => victories += 1,
            Outcome::Retreat => retreats += 1,
            Outcome::Defeat => defeats += 1,
        }
        deaths += 3 - g.extracted.len();
        rounds.push(g.round() as i32);
    }
    let name = if first_kills == RUSH { "rush" } else { "grow" };
    let text = format!(
        "slice 8, {name}, apex HP {apex_hp}, damage {apex_damage}, seeds {label}: {victories} victories, {retreats} \
         retreats, {defeats} defeats, {deaths} squad deaths, median end round {}",
        spread(rounds).1
    );
    Measured { victories, text }
}

/// Growth before the hunt must pay off (run with `--nocapture` to see the numbers).
#[test]
fn slice8_measurements_rush_and_grow() {
    let [rush, grow] = [RUSH, GROW].map(|kills| measure_apex(1..=20, kills,APEX_HP, APEX_DAMAGE));
    println!("{}\n{}", rush.text, grow.text);
    assert!((8..=16).contains(&grow.victories), "{}", grow.text);
    assert!(rush.victories < grow.victories, "{}; {}", rush.text, grow.text);
}

/// The allowed apex values on seeds 1-20, to select `APEX_HP` and `APEX_DAMAGE`, then the selected
/// values on seeds that did not help to select them.
#[test]
#[ignore = "a table for the balance work, no check"]
fn slice8_tuning_table() {
    std::thread::scope(|s| {
        for damage in 4..=6 {
            s.spawn(move || {
                for hp in (18..=36).step_by(3) {
                    let [rush, grow] = [RUSH, GROW].map(|kills| measure_apex(1..=20, kills, hp, damage).text);
                    println!("{rush}\n{grow}");
                }
            });
        }
        s.spawn(|| {
            let [rush, grow] = [RUSH, GROW].map(|kills| measure_apex(21..=100, kills, APEX_HP, APEX_DAMAGE).text);
            println!("{rush}\n{grow}");
        });
    });
}
