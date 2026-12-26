//! Tests of the campaign: the two phases, the stock, analysis, research, upgrades and the roster.

use super::*;
use crate::market::Trait;

fn act(c: &mut Campaign, action: &str) -> String {
    c.act_text(action).unwrap_or_else(|e| panic!("'{action}' must be accepted: {e}"))
}

/// The reason of a rejected action. Checks that the rejection changes nothing.
fn reject(c: &mut Campaign, action: &str) -> String {
    let before = (c.snapshot(), c.events().len());
    let err = c.act_text(action).expect_err("the action must be rejected");
    assert_eq!((c.snapshot(), c.events().len()), before, "{action}");
    err
}

fn game(c: &mut Campaign) -> &mut Game {
    c.expedition.as_mut().expect("an expedition")
}

/// All squad units on the map extract.
fn extract_all(c: &mut Campaign) {
    while c.expedition().is_some() {
        act(c, "extract");
    }
}

/// A campaign with a large stock.
fn rich() -> Campaign {
    let mut c = Campaign::new(1);
    c.stock = Materials::new(50, 50, 50);
    c
}

fn names(c: &Campaign) -> [&str; 3] {
    [0, 1, 2].map(|i| c.roster()[i].name.as_str())
}

// ----- Phases -----

#[test]
fn a_campaign_starts_on_the_ship() {
    let c = Campaign::new(7);
    assert!(c.expedition().is_none());
    assert_eq!((c.stock(), c.round()), (Materials::new(4, 2, 0), 0));
    assert_eq!(names(&c), ["Ada", "Brask", "Cog"]);
    let snap = c.snapshot();
    assert_eq!((&snap["phase"], &snap["next_expedition"]), (&"ship".into(), &1.into()));
    assert!(snap["last_expedition"].is_null());
    let text = c.ship_text(true);
    for part in [
        "STOCK: minerals 4, bio material 2, apex parts 0\n",
        "ANALYSIS: minerals not done | bio not done | apex not done\n",
        "RESEARCH: plating not done | lens not done | piston not done | piercer not done | escape not done | springs not done | \
         seismograph not done\nSHIP UPGRADES: none\n",
        "LAST EXPEDITION: none\n",
        "  [1] Ada ",
        "SHIP RULES: 'launch' starts",
    ] {
        assert!(text.contains(part), "{part}: {text}");
    }
    assert!(!c.ship_text(false).contains("SHIP RULES"));
}

#[test]
fn expedition_1_is_the_game_of_the_seed() {
    for seed in 1..=5 {
        let mut c = Campaign::new(seed);
        act(&mut c, "launch");
        let g = Game::new(seed);
        let e = c.expedition().unwrap();
        assert_eq!(e.snapshot(), g.snapshot());
        assert_eq!(e.events(), g.events());
        assert_eq!(e.render_text(), g.render_text());
        assert!(c.events().ends_with(g.events()));
    }
}

#[test]
fn later_seeds_come_from_the_seed_and_the_number() {
    let c = Campaign::new(5);
    let seeds: Vec<u64> = (1..=6).map(|n| c.expedition_seed(n)).collect();
    assert_eq!(seeds, (1..=6).map(|n| Campaign::new(5).expedition_seed(n)).collect::<Vec<_>>());
    assert_eq!(seeds[0], 5);
    for (i, s) in seeds.iter().enumerate() {
        assert!(!seeds[..i].contains(s), "{seeds:?}");
    }
    assert_ne!(c.expedition_seed(2), Campaign::new(6).expedition_seed(2));
    let mut c = Campaign::new(5);
    act(&mut c, "launch");
    extract_all(&mut c);
    act(&mut c, "launch");
    assert_eq!(c.expedition().unwrap().seed(), seeds[1]);
}

#[test]
fn actions_of_the_other_phase_are_rejected() {
    let mut c = Campaign::new(1);
    for action in ["end_turn", "go 1 1", "extract"] {
        let err = reject(&mut c, action);
        assert!(err.contains("is an expedition action") && err.contains("'launch'"), "{err}");
    }
    assert!(reject(&mut c, "dance").contains("unknown ship action 'dance'"));
    assert!(reject(&mut c, "launch now").contains("missing or extra words"));
    act(&mut c, "launch");
    for action in ["launch", "analyse bio", "fit lens 1"] {
        assert!(reject(&mut c, action).contains("is a ship action"), "{action}");
    }
    assert!(c.ship_act(ShipAction::Launch).unwrap_err().contains("on an expedition"));
    assert!(c.ship_actions().is_empty());
}

#[test]
fn same_seed_and_actions_give_the_same_two_expeditions() {
    assert_two_equal_expeditions(&["analyse minerals", "research plating", "fit plating 2"], &[]);
}

#[test]
fn market_purchases_give_the_same_two_expeditions() {
    let first = ["hire agna 1", "buy ripper 2", "buy strider 3"];
    assert_two_equal_expeditions(&first, &["hire sabeth 3", "buy rampart 1"]);
}

/// Does the actions `first` on the ship, then expedition 1, then the actions `second` and expedition 2.
/// Two campaigns with a large stock and the same seed must be equal at the end.
fn assert_two_equal_expeditions(first: &[&str], second: &[&str]) {
    let run = |seed: u64| {
        let mut c = Campaign::new(seed);
        c.stock = Materials::new(50, 50, 50);
        for a in first.iter().chain(&["launch"]) {
            act(&mut c, a);
        }
        for expedition in 1..=2 {
            while c.expedition().is_some() {
                // Walk and fight for some rounds, then wait until the expedition ends.
                let legal = game(&mut c).legal_actions();
                let round = c.round();
                let pick = |verb: &str| legal.iter().find(|a| a.action.starts_with(verb)).map(|a| a.action.clone());
                let action = pick("attack").or_else(|| pick("move").filter(|_| round < 8)).or_else(|| pick("extract"));
                act(&mut c, &action.unwrap_or("end_turn".to_string()));
            }
            if expedition == 1 {
                for a in second.iter().chain(&["launch"]) {
                    act(&mut c, a);
                }
            }
        }
        c
    };
    for seed in 1..=3 {
        let (a, b) = (run(seed), run(seed));
        assert_eq!(a.reports().len(), 2);
        assert_eq!(a.events(), b.events());
        assert_eq!(a.snapshot(), b.snapshot());
        assert_eq!(a.ship_text(true), b.ship_text(true));
    }
}

// ----- Materials -----

#[test]
fn victory_and_retreat_keep_the_materials() {
    for (victory, outcome) in [(true, Outcome::Victory), (false, Outcome::Retreat)] {
        let mut c = Campaign::new(1);
        act(&mut c, "launch");
        let g = game(&mut c);
        g.test_damage(4, 99);
        if victory {
            g.test_damage(crate::apex::APEX_ID, 99);
        }
        assert_eq!(c.stock(), START_STOCK, "not before the end");
        extract_all(&mut c);
        let parts = if victory { 2 } else { 0 };
        let report = &c.reports()[0];
        assert_eq!((report.outcome, report.materials), (outcome, Materials::new(0, 1, parts)));
        // A victory on Rustmoor also pays 3 minerals.
        let pay = if victory { 3 } else { 0 };
        assert_eq!((report.planet, report.pay), (Planet::Rustmoor, Materials::new(pay, 0, 0)));
        assert_eq!(c.stock(), Materials::new(4 + pay, 3, parts));
    }
}

#[test]
fn defeat_loses_only_the_materials_of_the_expedition() {
    let mut c = Campaign::new(1);
    act(&mut c, "analyse minerals");
    act(&mut c, "launch");
    for id in [4, 5, 1, 2, 3] {
        game(&mut c).test_damage(id, 99);
    }
    c.finish_expedition();
    assert!(c.expedition().is_none());
    let report = &c.reports()[0];
    assert_eq!((report.outcome, report.materials), (Outcome::Defeat, Materials::new(0, 2, 0)));
    assert_eq!(c.stock(), Materials::new(3, 2, 0));
    assert!(c.analysed.contains(&Analysis::Minerals), "the analysis stays");
    assert!(c.ship_text(false).contains("LAST EXPEDITION: number 1, DEFEAT in round 1: "), "{}", c.ship_text(false));
}

// ----- Analysis, research, fit -----

#[test]
fn the_costs_and_unlocks_are_the_table() {
    let m = Materials::new;
    let analyses = [
        (Analysis::Minerals, m(1, 0, 0), vec![Upgrade::Plating, Upgrade::Escape]),
        (Analysis::Bio, m(0, 1, 0), vec![Upgrade::Lens, Upgrade::Piston, Upgrade::Springs]),
        (Analysis::Apex, m(0, 0, 1), vec![Upgrade::Piercer]),
    ];
    for (a, cost, unlocks) in analyses {
        let mut c = rich();
        act(&mut c, &format!("analyse {a}"));
        let mut left = m(50, 50, 50);
        assert!(left.pay(cost));
        assert_eq!((c.stock(), a.unlocks()), (left, unlocks.clone()));
        for u in Upgrade::ALL {
            assert_eq!(c.ship_action_problem(ShipAction::Research(u)).is_none(), unlocks.contains(&u), "{a}: {u}");
        }
    }
    let costs = [m(2, 0, 0), m(0, 1, 0), m(2, 2, 0), m(2, 0, 1), m(1, 0, 0), m(0, 1, 0)];
    assert_eq!(Upgrade::ALL.map(research_cost), costs);
    assert_eq!(FIT_COST, m(1, 0, 0));
}

#[test]
fn analyse_research_and_fit_reject_missing_things_and_repeats() {
    // Missing cost.
    let mut c = Campaign::new(1);
    let err = reject(&mut c, "analyse apex");
    assert!(err.contains("it costs 1 apex part, and the stock is minerals 4, bio material 2, apex parts 0"), "{err}");
    // Missing requirement; both reasons together.
    let err = reject(&mut c, "research piercer");
    assert!(err.contains("it needs 'analyse apex' first; it costs 2 minerals, 1 apex part"), "{err}");
    assert!(reject(&mut c, "research plating").contains("it needs 'analyse minerals' first"));
    assert!(reject(&mut c, "fit plating 1").contains("it needs 'research plating' first"));
    // Repeats.
    act(&mut c, "analyse minerals");
    assert!(reject(&mut c, "analyse minerals").contains("the analysis of minerals is done"));
    act(&mut c, "research plating");
    assert!(reject(&mut c, "research plating").contains("the research plating is done"));
    act(&mut c, "fit plating 1");
    assert_eq!(c.stock(), Materials::new(0, 2, 0));
    assert!(reject(&mut c, "fit plating 1").contains("the mech of Ada [1] has plating already"));
    assert!(reject(&mut c, "fit plating 2").contains("it costs 1 mineral, and the stock is minerals 0"));
    act(&mut c, "analyse bio");
    assert!(reject(&mut c, "research piston").contains("it costs 2 minerals, 2 bio material"));
    // Wrong words and ids.
    for id in [0, 4] {
        assert!(reject(&mut c, &format!("fit plating {id}")).contains(&format!("no unit on the ship has id {id}")));
    }
    assert!(reject(&mut c, "fit plating Ada").contains("bad unit id: Ada"));
    assert!(reject(&mut c, "fit wings 1").contains("unknown upgrade 'wings'"));
    assert!(reject(&mut c, "analyse gold").contains("unknown material 'gold'"));
    assert!(reject(&mut c, "research").contains("missing or extra words"));
}

#[test]
fn a_mech_has_two_slots() {
    let mut c = rich();
    for a in ["analyse minerals", "analyse bio", "research plating", "research lens", "research piston"] {
        act(&mut c, a);
    }
    act(&mut c, "fit plating 3");
    act(&mut c, "fit lens 3");
    let err = reject(&mut c, "fit piston 3");
    assert!(err.contains("the mech of Cog [3] has no free slot (2/2 used: plating, lens)"), "{err}");
    act(&mut c, "fit piston 2");
    assert_eq!(c.roster()[2].upgrades, [Upgrade::Plating, Upgrade::Lens]);
}

#[test]
fn the_action_list_agrees_with_the_rules() {
    let mut c = rich();
    act(&mut c, "analyse bio");
    act(&mut c, "research lens");
    act(&mut c, "fit lens 1");
    let list = c.ship_actions();
    assert_eq!(list.last().unwrap().action, "launch");
    for info in &list {
        let Ok(action) = ShipAction::parse(&info.action) else {
            // One line for all units: legal when one unit or more can take it.
            let start = info.action.strip_suffix("<unit id>").unwrap_or_else(|| panic!("{info:?}"));
            let one = |id: u32| ShipAction::parse(&format!("{start}{id}")).unwrap();
            let legal: Vec<u32> = (1..=3).filter(|id| c.ship_action_problem(one(*id)).is_none()).collect();
            assert_eq!(info.locked.is_none(), !legal.is_empty(), "{info:?}");
            continue;
        };
        assert_eq!(action.to_string(), info.action);
        assert_eq!(c.ship_action_problem(action), info.locked, "{info:?}");
    }
    let text = c.ship_actions_text();
    let (legal, locked) = text.split_once("LOCKED").unwrap();
    assert!(legal.contains("  fit lens 2 ") && legal.contains("  research piston ") && legal.contains("  launch "), "{text}");
    assert!(legal.contains("cost: 2 minerals, 2 bio material."), "{text}");
    assert!(locked.contains("  fit lens 1 ") && locked.contains("Locked: the analysis of bio material is done."), "{text}");
    assert!(locked.contains("  fit plating <unit id> ") && locked.contains("it needs 'analyse minerals' first"), "{text}");
}

// ----- Roster -----

#[test]
fn an_extracted_pilot_keeps_the_upgrades_and_a_lost_pilot_is_replaced() {
    let mut c = rich();
    for a in ["analyse minerals", "research plating", "fit plating 1", "fit plating 2", "fit plating 3", "launch"] {
        act(&mut c, a);
    }
    // Brask dies. The mutation of Cog is over the limit, so Cog turns at its next turn.
    let g = game(&mut c);
    assert_eq!(g.stats(g.test_entity(2)).max_hp, 13);
    g.test_damage(2, 99);
    g.test_place(1, crate::hex::Hex::new(-1, 0));
    g.test_set_kills(3, 8);
    act(&mut c, "end_turn");
    let g = game(&mut c);
    assert!(g.test_event_texts().iter().any(|t| t.starts_with("Cog mutates completely")), "{:?}", g.test_event_texts());
    extract_all(&mut c);
    let report = &c.reports()[0];
    assert_eq!((report.outcome, report.extracted.as_slice()), (Outcome::Retreat, &["Ada".to_string()][..]));
    assert_eq!(report.lost, ["Brask", "Cog"]);
    assert_eq!(names(&c), ["Ada", "Tilda", "Orrin"]);
    let upgrades: Vec<usize> = c.roster().iter().map(|m| m.upgrades.len()).collect();
    assert_eq!(upgrades, [1, 0, 0]);
    // The next expedition: the recruit has the stats of the place, and the upgrade of Ada still works.
    act(&mut c, "launch");
    let g = game(&mut c);
    for (id, name, max_hp, speed) in [(1, "Ada", 13, 5), (2, "Tilda", 10, 3), (3, "Orrin", 10, 4)] {
        let (e, s) = (g.test_entity(id), g.stats(g.test_entity(id)));
        assert_eq!((g.test_name(e), s.max_hp, g.vitals(e).hp, s.speed), (name, max_hp, max_hp, speed));
        let mut deck = Model::START[id as usize - 1].deck().to_vec();
        deck.sort();
        assert_eq!(g.test_deck(id).all_cards(), deck);
    }
}

#[test]
fn mutation_and_hp_loss_do_not_go_to_the_next_expedition() {
    let mut c = Campaign::new(1);
    act(&mut c, "launch");
    let g = game(&mut c);
    g.test_set_blight(4);
    g.test_set_kills(1, 2);
    g.test_set_hp(1, 2);
    extract_all(&mut c);
    act(&mut c, "launch");
    let g = game(&mut c);
    for id in 1..=3 {
        let e = g.test_entity(id);
        assert_eq!((g.mutation(e), g.vitals(e).hp), (Some(0), 10), "unit {id}");
    }
    assert!(!g.render_text().contains("bonuses:"));
    assert_eq!((g.round(), g.kills(), g.materials()), (1, 0, Materials::default()));
}

#[test]
fn recruit_names_are_new_every_time() {
    let mut c = Campaign::new(1);
    let mut seen: Vec<String> = Game::basic_squad().map(|m| m.name).to_vec();
    for _ in 0..60 {
        let name = c.next_recruit();
        assert!(!seen.contains(&name), "{name}");
        seen.push(name);
    }
}

// ----- Escape device -----

/// An expedition in which the mechs of these units have the escape device. The mech of unit 1 also has
/// plating.
fn launched_with_device(ids: &[u32]) -> Campaign {
    let mut c = rich();
    for a in ["analyse minerals", "research plating", "research escape", "fit plating 1"] {
        act(&mut c, a);
    }
    for id in ids {
        act(&mut c, &format!("fit escape {id}"));
    }
    act(&mut c, "launch");
    c
}

fn leave(c: &mut Campaign, id: u32, action: &str) {
    game(c).test_make_active(id);
    act(c, action);
}

#[test]
fn an_escaped_unit_keeps_the_pilot_and_the_mech_but_not_the_device() {
    let mut c = launched_with_device(&[1, 2]);
    let squad = c.roster().clone();
    game(&mut c).test_set_kills(1, 2);
    leave(&mut c, 1, "escape");
    leave(&mut c, 2, "extract");
    leave(&mut c, 3, "extract");
    assert_eq!(names(&c), ["Ada", "Brask", "Cog"]);
    assert_eq!((c.roster()[0].model, c.roster()[0].skill), (squad[0].model, squad[0].skill));
    // The second upgrade stays. A device that is not used stays too.
    assert_eq!(c.roster()[0].upgrades, [Upgrade::Plating]);
    assert_eq!(c.roster()[1].upgrades, [Upgrade::Escape]);
    let r = &c.reports()[0];
    assert_eq!((r.extracted.as_slice(), r.escaped.as_slice()), (&["Brask".into(), "Cog".into()][..], &["Ada".into()][..]));
    assert_eq!((r.back(), r.lost.len(), r.recruits.len()), (vec!["Ada".into(), "Brask".into(), "Cog".into()], 0, 0));
    let text = c.ship_text(false);
    assert!(text.contains("  Ada [1]: escaped in round 1 | damage taken 0 | mutation 4 (level "), "{text}");
    for part in ["  Brask [2]: extracted in round 1 | ", "  Cog [3]: extracted in round 2 | ", "Back on the ship: Ada, Brask, Cog."] {
        assert!(text.contains(part), "{part}: {text}");
    }
    // A new device has the normal cost, and the mutation is gone.
    act(&mut c, "fit escape 1");
    act(&mut c, "launch");
    let g = game(&mut c);
    assert_eq!(g.mutation(g.test_entity(1)), Some(0));
}

#[test]
fn the_materials_and_the_pay_need_an_extraction() {
    // (apex dead, action of each unit, outcome, the stock gets the materials)
    let cases = [
        (false, ["escape"; 3], Outcome::Retreat, false),
        (true, ["escape"; 3], Outcome::Retreat, false),
        (true, ["extract", "escape", "escape"], Outcome::Victory, true),
        (false, ["extract", "escape", "escape"], Outcome::Retreat, true),
    ];
    for (apex_dead, actions, outcome, carried) in cases {
        let mut c = launched_with_device(&[1, 2, 3]);
        let before = c.stock();
        game(&mut c).test_damage(4, 99);
        if apex_dead {
            game(&mut c).test_damage(crate::apex::APEX_ID, 99);
        }
        for (id, action) in (1..).zip(actions) {
            leave(&mut c, id, action);
        }
        let r = &c.reports()[0];
        assert_eq!((r.outcome, r.apex_destroyed), (outcome, apex_dead));
        assert_eq!((r.materials.bio, r.pay), (1, if outcome == Outcome::Victory { r.planet.pay() } else { Materials::default() }));
        let mut stock = before;
        if carried {
            stock.add(r.materials);
        }
        stock.add(r.pay);
        assert_eq!(c.stock(), stock, "{apex_dead} {actions:?}");
        // The end text states the loss.
        assert_eq!(r.reason().contains("Materials lost: "), !carried, "{}", r.reason());
        assert_eq!(c.victories(Planet::Rustmoor), usize::from(outcome == Outcome::Victory));
    }
}

#[test]
fn an_expedition_with_an_escape_is_the_same_for_the_same_seed() {
    let run = || {
        let mut c = launched_with_device(&[1, 3]);
        for a in ["end_turn", "escape", "end_turn", "escape"] {
            act(&mut c, a);
        }
        while c.expedition().is_some() {
            act(&mut c, "end_turn");
        }
        c
    };
    let (a, b) = (run(), run());
    assert_eq!(a.reports()[0].escaped, ["Ada", "Cog"]);
    assert_eq!(a.events(), b.events());
    assert_eq!(a.snapshot(), b.snapshot());
    assert_eq!(a.ship_text(true), b.ship_text(true));
}

// ----- Springs and the seismograph -----

#[test]
fn springs_puts_2_leaps_into_the_deck_of_the_roster_and_of_the_expedition() {
    let mut c = Campaign::new(1);
    act(&mut c, "analyse bio");
    act(&mut c, "research springs");
    assert_eq!(c.stock(), Materials::new(4, 0, 0));
    act(&mut c, "fit springs 1");
    assert_eq!((c.stock(), c.roster()[0].upgrades.as_slice()), (Materials::new(3, 0, 0), &[Upgrade::Springs][..]));
    let text = c.ship_text(false);
    assert!(text.contains("deck: aim x3, brace x1, jab x2, leap x2\n"), "{text}");
    assert_eq!(c.snapshot()["roster"][0]["deck"].as_array().unwrap().len(), 8);
    act(&mut c, "launch");
    let leaps = |g: &Game, id| g.test_deck(id).all_cards().iter().filter(|x| x.key() == "leap").count();
    let g = game(&mut c);
    assert_eq!([1, 2, 3].map(|id| leaps(g, id)), [2, 0, 0]);
}

#[test]
fn research_seismograph_costs_2_minerals_and_works_once() {
    let mut c = Campaign::new(1);
    assert!(reject(&mut c, "research seismograph").contains("it needs 'analyse minerals' first"));
    assert!(act(&mut c, "analyse minerals").contains("Unlocked research: plating, escape, seismograph."));
    assert_eq!(c.snapshot()["ship_upgrades"], json!([]));
    assert!(c.ship_text(false).contains("\nSHIP UPGRADES: none\n"));
    let msg = act(&mut c, "research seismograph");
    assert!(msg.contains("It needs no 'fit'.") && !msg.contains("<unit id>"), "{msg}");
    assert_eq!((c.stock(), c.ship_upgrades()), (Materials::new(1, 2, 0), &[ShipUpgrade::Seismograph][..]));
    let text = c.ship_text(true);
    assert!(text.contains(" | seismograph done\nSHIP UPGRADES: seismograph\n"), "{text}");
    let snap = c.snapshot();
    assert_eq!(snap["ship_upgrades"], json!(["seismograph"]));
    let entry = snap["research"].as_array().unwrap().iter().find(|r| r["key"] == "seismograph").unwrap();
    assert_eq!((&entry["done"], &entry["cost"]["minerals"]), (&json!(true), &json!(2)));
    assert!(reject(&mut c, "research seismograph").contains("the research seismograph is done"));
    // It uses no slot, and `fit` has its own reason.
    assert!(c.roster().iter().all(|m| m.upgrades.is_empty()));
    for text in ["fit seismograph 1", "fit seismograph"] {
        assert_eq!(reject(&mut c, text), "seismograph is a ship upgrade; it works without 'fit'");
    }
    // Too few minerals.
    let mut c = Campaign::new(1);
    act(&mut c, "analyse minerals");
    act(&mut c, "research plating");
    assert!(reject(&mut c, "research seismograph").contains("it costs 2 minerals, and the stock is minerals 1"));
}

#[test]
fn the_seismograph_stays_after_a_defeat() {
    let mut c = Campaign::new(1);
    act(&mut c, "analyse minerals");
    act(&mut c, "research seismograph");
    for _ in 0..2 {
        act(&mut c, "launch");
        let sign = c.expedition().unwrap().apex_sign().unwrap();
        let g = game(&mut c);
        assert_eq!(sign.pos, Some(g.pos(g.test_entity(crate::apex::APEX_ID))));
        for id in [1, 2, 3] {
            game(&mut c).test_damage(id, 99);
        }
        c.finish_expedition();
        assert_eq!(c.reports().last().unwrap().outcome, Outcome::Defeat);
        assert_eq!(c.ship_upgrades(), [ShipUpgrade::Seismograph]);
    }
}

#[test]
fn springs_and_the_seismograph_give_the_same_two_expeditions() {
    let first = ["analyse minerals", "research seismograph", "analyse bio", "research springs", "fit springs 1", "fit springs 3"];
    assert_two_equal_expeditions(&first, &["fit springs 2"]);
}

// ----- Black market -----

#[test]
fn buy_pays_the_cost_and_keeps_the_pilot_the_trait_and_the_upgrades() {
    let mut c = rich();
    for a in ["analyse minerals", "research plating", "fit plating 2", "hire corvin 2"] {
        act(&mut c, a);
    }
    let stock = c.stock();
    let msg = act(&mut c, "buy rampart 2");
    assert!(msg.starts_with("Corvin [2] gets the mech rampart (max HP 15, damage 3, range 1, speed 2, deck: "), "{msg}");
    assert!(msg.contains("Upgrades that move to it: plating. The old mech bulwark is gone."), "{msg}");
    assert_eq!(c.stock().minerals, stock.minerals - 6);
    let member = SquadMember {
        name: "Corvin".to_string(),
        model: Model::Rampart,
        skill: Some(Trait::Veteran),
        upgrades: vec![Upgrade::Plating],
    };
    assert_eq!(c.roster()[1], member);
    let roster = &c.snapshot()["roster"][1];
    assert_eq!((&roster["mech"], &roster["trait"], &roster["max_hp"]), (&"rampart".into(), &"veteran".into(), &20.into()));
    assert_eq!(roster["deck"], json!(crate::cards::BRASK_DECK));
    assert!(c.ship_text(false).contains("\n      mech: rampart | trait: veteran | deck: aim x1, brace x3, jab x2\n"));
    // The other places stay.
    assert_eq!((&c.roster()[0], &c.roster()[2]), (&Game::basic_squad()[0], &Game::basic_squad()[2]));
}

#[test]
fn buy_rejects_a_missing_cost_an_unknown_unit_and_the_same_model() {
    let mut c = Campaign::new(1);
    let cost = "it costs 8 minerals, 1 bio material, and the stock is minerals 4, bio material 2, apex parts 0";
    assert!(reject(&mut c, "buy ripper 3").contains(cost));
    for id in [0, 4] {
        assert!(reject(&mut c, &format!("buy strider {id}")).contains(&format!("no unit on the ship has id {id}")));
    }
    assert!(reject(&mut c, "buy strider 1").contains("now: the mech of Ada [1] is a strider already."));
    // All reasons together.
    c.stock = Materials::default();
    let err = reject(&mut c, "buy strider 1");
    assert!(err.contains("the mech of Ada [1] is a strider already; it costs 3 minerals, and the stock is "), "{err}");
    // Wrong words.
    assert!(reject(&mut c, "buy tank 1").contains("unknown mech 'tank'. Valid keys: strider, bulwark, tinker, rampart, ripper."));
    assert!(reject(&mut c, "buy ripper Ada").contains("bad unit id: Ada"));
    assert!(reject(&mut c, "buy ripper").contains("missing or extra words"));
}

#[test]
fn hire_replaces_the_pilot_one_time_in_a_campaign() {
    let mut c = rich();
    for a in ["analyse minerals", "research plating", "fit plating 1", "buy ripper 1"] {
        act(&mut c, a);
    }
    let stock = c.stock();
    let msg = act(&mut c, "hire agna 1");
    assert!(msg.starts_with("Agna [1] joins the squad with the trait gunner (+5 to hit on attack, jab and harpoon)"), "{msg}");
    assert!(msg.contains("Ada leaves the crew."), "{msg}");
    assert_eq!((c.stock().minerals, names(&c)), (stock.minerals - 3, ["Agna", "Brask", "Cog"]));
    let member = &c.roster()[0];
    assert_eq!((member.model, member.skill), (Model::Ripper, Some(Trait::Gunner)));
    assert_eq!(member.upgrades, [Upgrade::Plating]);
    // A second hire of the same pilot, also after the pilot left the crew.
    assert!(reject(&mut c, "hire agna 2").contains("Agna is hired already (one time in a campaign)"));
    act(&mut c, "hire sabeth 1");
    assert!(reject(&mut c, "hire agna 1").contains("Agna is hired already"));
    assert!(c.ship_text(false).contains("trait gunner: +5 to hit on attack, jab and harpoon | hired already\n"));
    let hired: Vec<bool> =
        c.snapshot()["market"]["pilots"].as_array().unwrap().iter().map(|p| p["hired"].as_bool().unwrap()).collect();
    assert_eq!(hired, [true, false, true]);
    // A missing cost, an unknown unit and an unknown pilot. All reasons together.
    c.stock = Materials::default();
    assert!(reject(&mut c, "hire corvin 1").contains("now: it costs 3 minerals, and the stock is minerals 0"));
    let err = reject(&mut c, "hire agna 9");
    assert!(err.contains("Agna is hired already (one time in a campaign); no unit on the ship has id 9"), "{err}");
    assert!(err.contains("; it costs 3 minerals"), "{err}");
    assert!(reject(&mut c, "hire bob 1").contains("unknown pilot 'bob'. Valid keys: agna, corvin, sabeth."));
}

#[test]
fn the_market_lines_name_the_units_that_can_take_them() {
    let find = |c: &Campaign, action: &str| c.ship_actions().into_iter().find(|i| i.action == action).unwrap();
    let mut c = Campaign::new(1);
    let info = find(&c, "buy strider <unit id>");
    assert_eq!((info.locked, info.cost.as_str()), (None, "3 minerals"));
    assert!(info.description.ends_with("Legal unit ids: 2, 3."), "{}", info.description);
    assert!(find(&c, "hire agna <unit id>").description.ends_with("Legal unit ids: 1, 2, 3."));
    let locked = find(&c, "buy ripper <unit id>").locked.unwrap();
    assert_eq!(locked, "it costs 8 minerals, 1 bio material, and the stock is minerals 4, bio material 2, apex parts 0");
    act(&mut c, "hire agna 1");
    assert!(find(&c, "hire agna <unit id>").locked.unwrap().starts_with("Agna is hired already (one time in a campaign); "));
    assert_eq!(c.ship_actions().iter().filter(|i| i.action.starts_with("buy ") || i.action.starts_with("hire ")).count(), 8);
    // The ship text has the full stock of the market, and the rules name each source of the materials.
    let text = c.ship_text(true);
    for m in Model::ALL {
        assert!(text.lines().any(|l| l.starts_with(&format!("  mech {m} ")) && l.contains(&m.describe())), "{m}: {text}");
    }
    assert!(text.contains("minerals = mine a rock (+1) or salvage a wreck (+2)"), "{text}");
    let parts = "apex parts = from each destroyed apex (Brassback +2, Sporemaw +2, Gearhorn +3)";
    assert!(text.contains(parts), "{text}");
}

// ----- Planets -----

/// Launches, destroys the apex and extracts the squad.
fn win(c: &mut Campaign) {
    act(c, "launch");
    game(c).test_damage(crate::apex::APEX_ID, 99);
    extract_all(c);
}

#[test]
fn select_sets_the_planet_of_the_launch_and_the_selection_stays() {
    let mut c = Campaign::new(3);
    assert_eq!(c.planet(), Planet::Rustmoor);
    let err = reject(&mut c, "select rustmoor");
    assert!(err.contains("Rustmoor is selected already"), "{err}");
    let err = reject(&mut c, "select mars");
    assert!(err.contains("unknown planet 'mars'. Valid keys: rustmoor, fumefen, ironreach."), "{err}");
    assert!(reject(&mut c, "select").contains("missing or extra words"));
    act(&mut c, "select fumefen");
    assert_eq!((c.planet(), c.stock()), (Planet::Fumefen, START_STOCK));
    for _ in 0..2 {
        let msg = act(&mut c, "launch");
        assert!(msg.contains("Fume Fen") && msg.contains("Sporemaw"), "{msg}");
        let seed = c.expedition_seed(c.reports().len() as u32 + 1);
        let expected = Game::on_planet(seed, Planet::Fumefen, c.roster());
        assert_eq!(c.expedition().unwrap().snapshot(), expected.snapshot());
        assert!(reject(&mut c, "select rustmoor").contains("is a ship action"));
        extract_all(&mut c);
        assert_eq!(c.planet(), Planet::Fumefen);
    }
}

#[test]
fn iron_reach_opens_after_one_victory_on_an_easy_planet() {
    for easy in [Planet::Rustmoor, Planet::Fumefen] {
        let mut c = Campaign::new(1);
        if easy != c.planet() {
            act(&mut c, &format!("select {easy}"));
        }
        let reason = "Iron Reach is locked: it opens after 1 VICTORY on Rustmoor or Fume Fen";
        assert!(reject(&mut c, "select ironreach").contains(reason));
        // A retreat does not open it.
        act(&mut c, "launch");
        extract_all(&mut c);
        assert!(reject(&mut c, "select ironreach").contains(reason));
        assert_eq!((c.victories(easy), c.planet_lock(Planet::Ironreach).as_deref()), (0, Some(reason)));
        win(&mut c);
        assert_eq!((c.victories(easy), c.planet_lock(Planet::Ironreach)), (1, None));
        assert!(c.events().iter().any(|e| e.text == "Iron Reach is open now: 'select ironreach'."));
        act(&mut c, "select ironreach");
        act(&mut c, "launch");
        assert_eq!(c.expedition().unwrap().apex_name(), "Gearhorn");
    }
}

#[test]
fn the_next_open_planet_skips_a_locked_planet() {
    let mut c = Campaign::new(1);
    assert_eq!(c.next_open_planet(), Planet::Fumefen);
    act(&mut c, "select fumefen");
    assert_eq!(c.next_open_planet(), Planet::Rustmoor);
    win(&mut c);
    assert_eq!(c.next_open_planet(), Planet::Ironreach);
}

#[test]
fn only_a_victory_adds_the_pay_of_the_planet() {
    for planet in Planet::ALL {
        for outcome in [Outcome::Victory, Outcome::Retreat, Outcome::Defeat] {
            let mut c = Campaign::new(1);
            c.planet = planet;
            act(&mut c, "launch");
            if outcome != Outcome::Retreat {
                game(&mut c).test_damage(crate::apex::APEX_ID, 99);
            }
            if outcome == Outcome::Defeat {
                (1..=3).for_each(|id| game(&mut c).test_damage(id, 99));
                c.finish_expedition();
            } else {
                extract_all(&mut c);
            }
            let mut stock = START_STOCK;
            if outcome == Outcome::Victory {
                stock.add(planet.pay());
                stock.apex_parts += planet.apex().parts;
            }
            let report = &c.reports()[0];
            assert_eq!((report.outcome, report.planet), (outcome, planet));
            assert_eq!(c.stock(), stock, "{planet} {outcome:?}");
            let pay = if outcome == Outcome::Victory { planet.pay() } else { Materials::default() };
            assert_eq!(report.pay, pay);
            let text = format!("Planet: {}. Pay: {}.", planet.name(), pay.cost_text());
            assert!(c.ship_text(false).contains(&text), "{text}: {}", c.ship_text(false));
            let last = &c.snapshot()["last_expedition"];
            assert_eq!((&last["planet"], &last["pay"]), (&json!(planet), &json!(pay)));
        }
    }
    assert_eq!(Planet::Ironreach.pay(), Materials::new(8, 3, 0));
    assert_eq!([Planet::Rustmoor, Planet::Fumefen].map(Planet::pay), [Materials::new(3, 0, 0); 2]);
}

#[test]
fn the_ship_text_and_the_json_show_the_planets() {
    let mut c = Campaign::new(1);
    let text = c.ship_text(false);
    let row = |text: &str, key: &str| {
        text.lines().find(|l| l.starts_with(&format!("  {key} "))).unwrap_or_else(|| panic!("{key}: {text}")).to_string()
    };
    assert!(text.contains("\nPLANETS ("), "{text}");
    for p in Planet::ALL {
        let line = row(&text, p.key());
        for part in [p.name(), p.level().name(), &p.terrain().to_string(), &p.apex().describe(), "victories: 0"] {
            assert!(line.contains(part), "{part}: {line}");
        }
    }
    assert!(row(&text, "rustmoor").contains("| SELECTED |") && row(&text, "fumefen").contains("| open |"));
    assert!(row(&text, "ironreach").contains("LOCKED (") && row(&text, "ironreach").contains("pay 8 minerals, 3 bio material"));
    let snap = c.snapshot();
    assert_eq!(snap["planet"], "rustmoor");
    let planets = snap["planets"].as_array().unwrap();
    assert_eq!(planets.len(), 3);
    assert_eq!((&planets[0]["selected"], &planets[1]["selected"]), (&true.into(), &false.into()));
    assert!(planets[1]["locked"].is_null() && planets[2]["locked"].as_str().unwrap().contains("opens after 1 VICTORY"));
    assert_eq!(planets[2]["apex"]["name"], "Gearhorn");
    win(&mut c);
    assert!(row(&c.ship_text(false), "rustmoor").contains("victories: 1"));
    assert_eq!(c.snapshot()["planets"][0]["victories"], 1);
}

#[test]
fn an_extracted_pilot_keeps_the_trait_and_the_mech_and_a_lost_one_does_not() {
    let mut c = rich();
    let actions =
        ["hire agna 1", "buy ripper 1", "hire corvin 2", "buy rampart 2", "hire sabeth 3", "buy strider 3", "launch"];
    for a in actions {
        act(&mut c, a);
    }
    let squad = c.roster().clone();
    // Corvin dies, and Sabeth turns at the start of the next turn.
    let g = game(&mut c);
    assert_eq!(g.stats(g.test_entity(2)).max_hp, 17);
    g.test_damage(2, 99);
    g.test_make_active(1);
    g.test_place(1, crate::hex::Hex::new(-1, 0));
    g.test_set_kills(3, 8);
    act(&mut c, "end_turn");
    while !game(&mut c).test_event_texts().iter().any(|t| t.starts_with("Sabeth mutates completely")) {
        act(&mut c, "end_turn");
    }
    extract_all(&mut c);
    assert_eq!(c.reports()[0].lost, ["Corvin", "Sabeth"]);
    assert_eq!(c.roster()[0], squad[0]);
    assert_eq!((squad[0].model, squad[0].skill), (Model::Ripper, Some(Trait::Gunner)));
    assert_eq!(c.roster()[1], Game::basic_member(1, "Tilda"));
    assert_eq!(c.roster()[2], Game::basic_member(2, "Orrin"));
    assert_eq!((c.roster()[1].model, c.roster()[2].model), (Model::Bulwark, Model::Tinker));
    assert!(reject(&mut c, "hire corvin 2").contains("Corvin is hired already"), "a dead pilot does not come back");
    assert!(c.events().iter().any(|e| e.ship && e.text.contains("The recruit Tilda [2] gets the start mech bulwark")));
}

#[test]
fn only_ship_events_have_the_ship_tag() {
    let mut c = Campaign::new(1);
    act(&mut c, "launch");
    let tags: Vec<String> = c.events()[..5].iter().map(Event::tag).collect();
    // The start and the launch on the ship, the landing and the first tracks (also round 0), and the first turn.
    assert_eq!(tags, ["[ship]", "[ship]", "[round 0]", "[round 0]", "[round 1]"]);
    assert_eq!(c.events()[0].round, 0);
    extract_all(&mut c);
    assert_eq!(c.events().last().unwrap().tag(), "[ship]");
}

#[test]
fn a_batch_stops_when_the_phase_changes() {
    let mut c = Campaign::new(1);
    let watch = c.batch_watch();
    act(&mut c, "analyse minerals");
    assert_eq!(c.batch_stop_reason(&watch), None);
    act(&mut c, "launch");
    assert_eq!(c.batch_stop_reason(&watch).unwrap(), "expedition 1 started");
    let watch = c.batch_watch();
    extract_all(&mut c);
    assert_eq!(c.batch_stop_reason(&watch).unwrap(), "expedition 1 is over (retreat); the squad is on the ship");
}
