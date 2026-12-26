//! Tests of UI 3: the cues of `Game::cues`, and the warning of an action that ends the turn on the landing zone.

use super::*;

const NO_EXTRACT: &str = "[ends the turn: no extract in this turn]";

/// A plain map with Ada active on (0, 0). All enemies are far away and dormant.
fn plain_game() -> Game {
    let mut g = Game::test_without_spitters(1);
    g.test_clear_map();
    g.test_place(APEX_ID, Hex::new(-12, 12));
    for (id, (q, r)) in (4..=9).zip([(12, -12), (12, -9), (12, -6), (12, -3), (12, 0), (9, 3)]) {
        g.test_place(id, Hex::new(q, r));
    }
    (g.wrecks, g.caches, g.pods) = (Vec::new(), Vec::new(), Vec::new());
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((3, 3))));
    g
}

/// The steps of unit `id` in the cues.
fn steps(g: &Game, id: u32) -> Vec<(Option<Hex>, Option<Hex>)> {
    let step = |c: &Cue| match c {
        Cue::Step { unit, from, to } if unit.id == id => Some((*from, *to)),
        _ => None,
    };
    g.cues().iter().filter_map(step).collect()
}

/// (attacker, from, target, HP of the target, at, damage) of each attack in the cues.
#[allow(clippy::type_complexity)]
fn attacks(g: &Game) -> Vec<(u32, Option<Hex>, u32, u32, Hex, Option<u32>)> {
    let attack = |c: &Cue| match c {
        Cue::Attack { attacker, from, target, at, damage } => {
            Some((*attacker, *from, target.id, target.hp, *at, *damage))
        }
        _ => None,
    };
    g.cues().iter().filter_map(attack).collect()
}

fn hex(q: i32, r: i32) -> Option<Hex> {
    Some(Hex::new(q, r))
}

// ----- The cues -----

#[test]
fn a_move_and_a_go_give_their_steps_in_order() {
    let mut g = plain_game();
    assert!(g.cues().is_empty());
    g.test_act("move -1 0");
    assert_eq!(steps(&g, 1), [(hex(0, 0), hex(-1, 0))]);
    // The next action starts a new list. A rejected action has an empty one.
    g.test_act("go -3 0");
    assert_eq!(steps(&g, 1), [(hex(-1, 0), hex(-2, 0)), (hex(-2, 0), hex(-3, 0))]);
    g.test_rejection("move 12 12");
    assert!(g.cues().is_empty());
}

#[test]
fn a_flank_makes_two_steps() {
    let mut g = plain_game();
    g.test_place(4, Hex::new(-3, 0));
    g.test_place(2, Hex::new(-4, 0));
    g.test_act("flank -2 0");
    assert_eq!(steps(&g, 1), [(hex(0, 0), hex(-1, 0)), (hex(-1, 0), hex(-2, 0))]);
}

#[test]
fn a_hit_and_a_miss_give_the_damage_of_the_event() {
    let mut g = plain_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_force_rolls(&[0]);
    let msg = g.test_act("attack 4");
    let [(1, from, 4, hp, at, Some(damage))] = attacks(&g)[..] else { panic!("{:?}", g.cues()) };
    assert_eq!((from, Some(at)), (hex(0, 0), hex(-1, 0)));
    assert!(msg.contains(&format!("HIT for {damage} damage. Blightling a HP {hp}/12.")), "{msg}");

    let mut g = plain_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_force_rolls(&[99]);
    assert!(g.test_act("attack 4").contains("MISS"));
    assert_eq!(attacks(&g), [(1, hex(0, 0), 4, 12, Hex::new(-1, 0), None)]);
}

#[test]
fn a_kill_and_an_extract_give_a_leave_cue_after_their_cause() {
    let mut g = plain_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_hp(4, 1);
    g.test_force_rolls(&[0]);
    g.test_act("attack 4");
    let place = |g: &Game, wanted: &dyn Fn(&Cue) -> bool| g.cues().iter().position(wanted).expect("a cue");
    let hit = place(&g, &|c| matches!(c, Cue::Attack { target, .. } if target.hp == 0));
    let dead = Cue::Leave { unit: 4, at: Hex::new(-1, 0), fate: Fate::Dead };
    assert!(hit < place(&g, &|c| *c == dead), "{:?}", g.cues());

    let mut g = plain_game();
    g.test_act("extract");
    assert_eq!(g.cues()[0], Cue::Leave { unit: 1, at: Hex::new(0, 0), fate: Fate::Extracted });
}

#[test]
fn a_trap_and_a_turned_pilot_give_a_cue() {
    let mut g = plain_game();
    g.test_place(4, Hex::new(-5, 0));
    g.test_wake(4);
    g.test_set_items(1, &[Card::Trap]);
    g.test_act("play trap -1 0");
    // The enemy acts at some time in this round or the next one.
    let snap = (0..6).find_map(|_| {
        g.test_act("end_turn");
        g.cues().iter().find(|c| matches!(c, Cue::Trap { .. })).cloned()
    });
    let Some(Cue::Trap { at, unit, hex: on, damage }) = snap else { panic!("no trap cue") };
    assert_eq!((at, unit.id, unit.hp, damage), (hex(-1, 0), 4, 12 - TRAP_DAMAGE, TRAP_DAMAGE));
    assert!(on.is_some());

    let mut g = plain_game();
    g.test_set_blight(TURN_LIMIT);
    g.test_act("end_turn");
    let turned: Vec<u32> = g
        .cues()
        .iter()
        .filter_map(|c| match c {
            Cue::Turn { unit, .. } => Some(unit.id),
            _ => None,
        })
        .collect();
    assert!(!turned.is_empty(), "{:?}", g.cues());
}

#[test]
fn enemy_turns_after_end_turn_give_cues() {
    let mut g = plain_game();
    g.test_place(4, Hex::new(-4, 0));
    g.test_wake(4);
    let (mut walked, mut attacked) = (false, false);
    for _ in 0..6 {
        g.test_act("end_turn");
        walked |= !steps(&g, 4).is_empty();
        attacked |= attacks(&g).iter().any(|a| a.0 == 4 && a.1.is_some());
    }
    assert!(walked && attacked);
}

#[test]
fn an_enemy_that_comes_into_sight_has_no_start_hex() {
    let mut g = plain_game();
    // 7 hexes from Ada and out of sight. It hunts.
    g.test_place(4, Hex::new(-7, 0));
    g.test_wake(4);
    assert!(!g.in_sight(g.test_entity(4)));
    let first = (0..3).find_map(|_| {
        g.test_act("end_turn");
        steps(&g, 4).first().copied()
    });
    let (from, to) = first.expect("a step into sight");
    assert!(from.is_none() && to.is_some());
}

/// Random games: no cue has a hex that the squad does not see at its moment, each attack agrees with its event,
/// and the cues change nothing.
#[test]
fn cues_of_seeded_games_have_only_hexes_in_sight() {
    let (mut steps, mut hits, mut leaves) = (0, 0, 0);
    for seed in 1..=8 {
        let mut g = Game::new(seed);
        let mut pick = Rng::new(seed + 100);
        for _ in 0..250 {
            if g.outcome().is_some() {
                break;
            }
            let mut legal = g.legal_actions_raw();
            legal.retain(|a| *a != Action::Extract);
            // Attacks first, so that units die.
            let fights: Vec<Action> = legal.iter().filter(|a| matches!(a, Action::Attack { .. })).cloned().collect();
            let from = if fights.is_empty() { legal } else { fights };
            let action = from[pick.below(from.len() as u32) as usize].clone();
            let old = g.events().len();
            g.act(&action).unwrap();
            assert_eq!(g.cues.len(), g.cue_sight.len());
            for (cue, seen) in g.cues.iter().zip(&g.cue_sight) {
                assert!(cue.hexes().iter().all(|h| seen.contains(h)), "seed {seed}: {cue:?}");
                match cue {
                    Cue::Step { from, to, .. } => {
                        assert!(from.is_some() || to.is_some());
                        steps += 1;
                    }
                    Cue::Attack { target, damage: Some(damage), .. } => {
                        let hp = format!("{} HP {}/{}.", target.name, target.hp, target.max_hp);
                        let new = &g.events()[old..];
                        let hit = format!("HIT for {damage} damage");
                        assert!(new.iter().any(|e| e.text.contains(&hit) && e.text.contains(&hp)), "{cue:?}");
                        hits += 1;
                    }
                    Cue::Leave { .. } => leaves += 1,
                    _ => (),
                }
            }
        }
    }
    assert!(steps > 100 && hits > 10 && leaves > 5, "{steps} {hits} {leaves}");
}

// ----- The last AP on the landing zone -----

/// A landing hex next to (0, 0), without a unit.
fn free_landing(g: &Game) -> Hex {
    let near = |h: &&Hex| h.distance(Hex::new(0, 0)) == 1 && g.unit_at(**h).is_none();
    *g.landing.iter().find(near).expect("a free landing hex")
}

#[test]
fn the_last_ap_on_the_landing_zone_has_a_warning() {
    let mut g = plain_game();
    g.test_place(4, Hex::new(-1, 0));
    let to = free_landing(&g);
    let step = format!("move {} {}", to.q, to.r);
    // AP are left after a move with 3 AP.
    assert!(g.legal_actions().iter().all(|a| !a.description.contains("no extract")));
    assert_eq!(g.go_preview(to).unwrap().warning, None);
    g.test_set_ap(1, 1);
    g.test_set_hand(1, &[Card::Jab, Card::Brace]);
    for action in [step.as_str(), "play jab 4", "play brace"] {
        let info = info_for(&g, action);
        assert!(info.description.ends_with(NO_EXTRACT), "{}", info.description);
        assert!(info.description.contains(&info.warning.unwrap()));
    }
    assert_eq!(g.go_preview(to).unwrap().warning.as_deref(), Some(NO_EXTRACT));
    assert_eq!(info_for(&g, "extract").warning, None);
    assert!(!info_for(&g, "end_turn").description.contains("no extract"));
    // A walk that ends outside the zone has no warning.
    let outside = Hex::new(-4, 0);
    assert!(!g.is_landing(outside));
    g.test_place(1, Hex::new(-3, 0));
    g.test_set_ap(1, 1);
    g.turn_started_off_landing = false;
    assert_eq!(g.go_preview(outside).unwrap().warning, None);
    // The attack that uses the last AP.
    let mut g = plain_game();
    g.test_place(4, Hex::new(-1, 0));
    g.test_set_ap(1, 2);
    assert_eq!(info_for(&g, "attack 4").warning.as_deref(), Some(NO_EXTRACT));
    // The warning is true: the turn ends.
    g.test_act("attack 4");
    assert_ne!(active_name(&g), "Ada");
}

#[test]
fn a_turn_that_stays_open_has_no_warning() {
    // The unit started its turn outside of the landing zone.
    let mut g = plain_game();
    let to = free_landing(&g);
    let step = format!("move {} {}", to.q, to.r);
    g.test_set_ap(1, 1);
    assert_eq!(info_for(&g, &step).warning.as_deref(), Some(NO_EXTRACT));
    g.turn_started_off_landing = true;
    assert_eq!(info_for(&g, &step).warning, None);
    assert_eq!(g.go_preview(to).unwrap().warning, None);
    g.test_act(&step);
    assert_eq!((active_name(&g), g.active_ap()), ("Ada", Some((0, 3))));
    // The apex is dead.
    let mut g = plain_game();
    g.test_damage(APEX_ID, 99);
    g.test_set_ap(1, 1);
    assert!(g.legal_actions().iter().all(|a| !a.description.contains("no extract")));
}

#[test]
fn an_attack_that_can_kill_the_apex_says_when_the_turn_ends() {
    let mut g = plain_game();
    g.test_place(APEX_ID, Hex::new(-1, 0));
    g.test_set_hp(APEX_ID, 1);
    g.test_set_ap(1, 2);
    let warning = info_for(&g, &format!("attack {APEX_ID}")).warning.unwrap();
    assert!(warning.contains("[ends the turn if the Brassback survives: no extract in this turn]"), "{warning}");
}

/// In random games each action with the warning ends the turn of its unit on the landing zone.
#[test]
fn the_warning_is_true_in_seeded_games() {
    let mut count = 0;
    for seed in 1..=6 {
        let mut g = Game::new(seed);
        let mut pick = Rng::new(seed);
        for _ in 0..60 {
            if g.outcome().is_some() {
                break;
            }
            let (turn, me) = (g.turn, g.active_unit());
            for info in g.legal_actions() {
                let action = Action::parse(&info.action).unwrap();
                let mut copy = g.test_clone();
                copy.act(&action).unwrap();
                let warned = info.description.ends_with(NO_EXTRACT);
                let ended = copy.outcome().is_some() || copy.turn != turn;
                if warned {
                    assert!(ended, "seed {seed}: {}", info.description);
                    count += 1;
                } else if ended && !matches!(action, Action::EndTurn | Action::Extract | Action::Escape) {
                    let end = match action {
                        Action::Move { to } | Action::Climb { to } | Action::Flank { to } => to,
                        _ => g.pos(me),
                    };
                    assert!(!g.is_landing(end), "seed {seed}: {}", info.description);
                }
            }
            let legal: Vec<Action> = g.legal_actions_raw().into_iter().filter(|a| *a != Action::Extract).collect();
            g.act(&legal[pick.below(legal.len() as u32) as usize]).unwrap();
        }
    }
    assert!(count > 20, "{count}");
}

// ----- The texts -----

#[test]
fn the_new_texts_of_the_level_the_time_and_the_route() {
    assert_eq!(
        Game::carapace_level_note(1, 1),
        " (level effect, not the bonus: its hits now ignore 1 carapace point of the apex)"
    );
    let mut g = plain_game();
    let text = g.render_text();
    assert!(text.contains("turns in 19 rounds, counting only the blight: each kill or pod makes it shorter (level 0"), "{text}");
    assert!(text.contains("This is no fixed countdown") && !text.contains("without kills or pods"), "{text}");
    // The route around a rock: 4 steps, 3 of them with 3 AP.
    g.test_place(1, Hex::new(-3, 0));
    for (q, r) in [(-4, 0), (-4, 1), (-3, -1)] {
        g.test_set_terrain(Hex::new(q, r), Terrain::Rock);
    }
    let total = g.go_path(Hex::new(-5, 0)).unwrap().len();
    assert!(total > 3);
    let msg = g.test_act("go -5 0");
    assert!(msg.contains(&format!(" Whole route: {total} steps, 3 done (straight distance 2). ")), "{msg}");
}
