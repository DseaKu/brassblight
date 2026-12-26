//! Tests of the HUD and the mouse: they use the real click positions.

use super::*;
use crate::frame::Frame;
use crate::input::{Key, hex_of, offered};
use crate::paint::Shape;
use crate::radial::EntryAction;
use crate::rows::CHAR_W;
use crate::session::Grab;
use brassblight_core::{Campaign, Rng};
use std::collections::BTreeSet;

/// The window sizes that the design names. The last one is a screen with the scale factor 2.
fn frames() -> [Frame; 3] {
    [(1280, 720, 1.0), (1920, 1080, 1.0), (3024, 1800, 2.0)].map(|(w, h, sf)| Frame::new(w, h, sf))
}

fn view(s: &Session) -> View {
    View::from_game(s.game())
}

fn hex_rect(s: &Session, hex: Hex) -> Rect {
    s.map_layout().sprite_box(hex)
}

/// Centers the camera on `hex`, as a player does before a click on a hex that is out of the window.
fn point_at(s: &mut Session, hex: Hex) -> (f32, f32) {
    if s.menu.is_none() {
        s.center_on(hex);
    }
    s.point_of(hex_rect(s, hex))
}

/// A short press of the left button.
fn left(s: &mut Session, hex: Hex) {
    let (x, y) = point_at(s, hex);
    s.mouse_down(Grab::Left, x, y);
    s.mouse_up(Grab::Left);
}

fn right(s: &mut Session, hex: Hex) {
    let (x, y) = point_at(s, hex);
    s.right_click_at(x, y);
}

fn unit_hexes(s: &Session) -> Vec<(u32, Hex)> {
    view(s).units.iter().map(|u| (u.id, u.pos)).collect()
}

/// The open radial menu with the places of its entries.
fn open_menu(s: &Session) -> (radial::Menu, radial::Ring) {
    super::open_menu(s).expect("an open menu")
}

/// Clicks the entry with `action` in the open menu.
fn click_entry(s: &mut Session, action: &Action) {
    let (menu, ring) = open_menu(s);
    let wanted = EntryAction::Game(action.clone());
    let i = menu.entries.iter().position(|e| e.action == wanted).unwrap_or_else(|| panic!("no entry {action}: {menu:?}"));
    s.click_rect(ring.boxes[i]);
}

/// A random legal action. The squad does not leave the planet, and it attacks more often than the other actions.
fn pick(game: &Game, rng: &mut Rng) -> Action {
    let legal = legal_actions(game);
    if let Some(a) = legal.iter().find(|a| matches!(a, Action::Attack { .. })).filter(|_| rng.below(2) == 0) {
        return a.clone();
    }
    let stay: Vec<&Action> = legal.iter().filter(|a| !matches!(a, Action::Extract | Action::Escape)).collect();
    stay[(rng.next_u64() % stay.len() as u64) as usize].clone()
}

/// All parts are in the window and do not overlap, each button is in a part and does not overlap another button, and
/// each text is in a part and does not overlap another text.
pub(crate) fn check_places(s: &Session) {
    let hud = build(s);
    for (i, (name, r)) in hud.parts.iter().enumerate() {
        assert!(r.w > 0 && r.h > 0 && s.frame.rect().contains(r), "{name} {r:?} {:?}", s.frame);
        for (other, o) in &hud.parts[..i] {
            assert!(!r.overlaps(o), "{name} {r:?} is on {other} {o:?} {:?}", s.frame);
        }
    }
    let in_part = |r: &Rect| hud.parts.iter().any(|(_, p)| p.contains(r));
    for (i, w) in hud.widgets.iter().enumerate() {
        assert!(in_part(&w.rect), "{w:?}");
        assert!(hud.widgets[..i].iter().all(|o| !o.rect.overlaps(&w.rect)), "{w:?}");
    }
    let mut texts: Vec<(Rect, &str)> = Vec::new();
    for p in &hud.paints {
        let Shape::Text { text, size, .. } = &p.shape else { continue };
        if text.trim().is_empty() {
            continue;
        }
        let w = (text.chars().count() as f32 * size * CHAR_W).ceil() as i32;
        let r = Rect { w, h: (*size * 1.1) as i32, ..p.rect };
        assert!(in_part(&r), "'{text}' {r:?} is not in a part: {:?}", s.frame);
        for (o, other) in &texts {
            assert!(!r.overlaps(o), "'{text}' {r:?} is on '{other}' {o:?}: {:?}", s.frame);
        }
        texts.push((r, text));
    }
}

fn count_parts(s: &Session, wanted: &str) -> usize {
    build(s).parts.iter().filter(|(name, _)| *name == wanted).count()
}

#[test]
fn the_parts_do_not_overlap_and_all_texts_fit() {
    let (mut offers, mut boxes) = (0, 0);
    for seed in 1..=3 {
        let mut s = Session::flying(seed);
        let mut rng = Rng::new(seed);
        for step in 0..160 {
            if s.campaign.expedition().is_none() {
                break;
            }
            if step % 4 == 0 {
                for frame in frames() {
                    s.set_frame(frame);
                    for panel in [None, Some(Panel::Log), Some(Panel::Details)] {
                        s.panel = panel;
                        check_places(&s);
                    }
                }
                offers += count_parts(&s, "offer");
                boxes += count_parts(&s, "warnings");
            }
            // Half of the steps end the turn, so that the blight rises.
            let action = if rng.below(2) == 0 { Action::EndTurn } else { pick(s.game(), &mut rng) };
            s.apply_all(&[action.to_string()]).unwrap();
        }
    }
    assert!(offers > 0 && boxes > 0, "{offers} {boxes}");
}

#[test]
fn the_hud_never_hides_a_hex_with_a_closed_panel() {
    for frame in frames() {
        let mut s = Session::flying(1);
        s.set_frame(frame);
        while s.game().round() < 8 {
            s.key(Key::EndTurn);
        }
        assert_eq!(count_parts(&s, "offer"), 3);
        // At the smallest scale: the full map.
        s.show_all();
        for t in view(&s).tiles {
            let (x, y) = s.point_of(hex_rect(&s, t.hex()));
            s.mouse_move(Some((x, y)));
            assert_eq!(s.hover(), Some(t.hex()), "{frame:?}");
        }
    }
}

/// The mouse gives points: also with the scale factor 2, and after a change of the window size, the hex is correct.
#[test]
fn the_mouse_finds_the_hex_after_a_resize() {
    let mut s = Session::flying(1);
    let hex = Hex::new(4, -7);
    for (w, h, sf) in [(1280, 720, 1.0), (3024, 1800, 2.0), (1920, 1080, 1.0), (2560, 1440, 2.0), (1500, 1000, 1.0)] {
        s.set_frame(Frame::new(w, h, sf));
        s.center_on(hex);
        let (x, y) = s.map_layout().hex_center(hex);
        let (x, y) = (x as f32 / sf, y as f32 / sf);
        s.mouse_move(Some((x, y)));
        assert_eq!(s.hover(), Some(hex), "{w} {h} {sf}");
        s.click_at(x, y);
        assert_eq!(s.menu, Some(hex));
        s.key(Key::Cancel);
    }
    s.mouse_move(None);
    assert_eq!(s.hover(), None);
}

/// In random games each legal action has a place for the mouse: an entry of the radial menu, or the button of a bonus.
/// A click on this place, on a card or on `End turn` does exactly this action. Each part has its own seeds, so that the
/// parts run at the same time.
#[test]
fn each_legal_action_is_available_with_the_mouse_part_1() {
    check_each_legal_action(&[1], [30, 0, 0, 3]);
}

#[test]
fn each_legal_action_is_available_with_the_mouse_part_2() {
    check_each_legal_action(&[2], [30, 0, 0, 1]);
}

#[test]
fn each_legal_action_is_available_with_the_mouse_part_3() {
    check_each_legal_action(&[3], [30, 2, 0, 0]);
}

#[test]
fn each_legal_action_is_available_with_the_mouse_part_4() {
    check_each_legal_action(&[4], [30, 3, 0, 0]);
}

#[test]
fn each_legal_action_is_available_with_the_mouse_part_5() {
    check_each_legal_action(&[22], [30, 1, 0, 1]);
}

#[test]
fn each_legal_action_is_available_with_the_mouse_part_6() {
    check_each_legal_action(&[11], [30, 1, 1, 1]);
}

/// Clicks the squad card of the unit that gets the bonus of this `mutate` action.
fn show_offer_of(s: &mut Session, action: &Action) {
    let Action::Mutate { target, .. } = action else { panic!("{action}") };
    let card = hud_card(s, target.or(view(s).active_unit).unwrap());
    s.click_rect(card);
}

/// A session in round 8: each squad unit has an offer, and Ada is active.
fn with_offers(frame: Frame) -> Session {
    let mut s = Session::flying(1);
    s.set_frame(frame);
    while s.game().round() < 8 {
        s.key(Key::EndTurn);
    }
    assert_eq!(view(&s).active_unit, Some(1));
    s
}

/// The title above the bonuses, and the actions of the buttons below it.
fn shown_offer(s: &Session) -> Option<(String, Vec<Action>)> {
    let hud = build(s);
    let (_, area) = hud.parts.iter().find(|(name, _)| *name == "offer title")?;
    let title = hud.paints.iter().find_map(|p| match &p.shape {
        Shape::Text { text, .. } if area.contains(&Rect { w: 1, h: 1, ..p.rect }) => Some(text.clone()),
        _ => None,
    });
    let bonus = |w: &Widget| if let Button::Bonus(a) = &w.button { Some(a.clone()) } else { None };
    Some((title.expect("a title"), hud.widgets.iter().filter_map(bonus).collect()))
}

/// The bonuses that this unit has, by key.
fn bonuses_of(s: &Session, id: u32) -> Vec<String> {
    let snap = s.game().snapshot();
    let unit = snap["units"].as_array().unwrap().iter().find(|u| u["id"] == id).unwrap();
    unit["mutations"].as_array().unwrap().iter().map(|b| b.as_str().unwrap().to_string()).collect()
}

/// The HUD shows the offer of one unit. The mouse alone selects the unit and takes the bonus.
#[test]
fn the_hud_shows_the_offer_of_one_unit_and_a_card_selects_it() {
    for frame in frames() {
        let mut s = with_offers(frame);
        let check = |s: &Session, name: &str, target: Option<u32>| {
            let (title, actions) = shown_offer(s).expect("an offer");
            assert_eq!((title, actions.len()), (format!("{name}: choose a bonus"), 3), "{frame:?}");
            assert!(actions.iter().all(|a| matches!(a, Action::Mutate { target: t, .. } if *t == target)), "{actions:?}");
            check_places(s);
            actions
        };
        check(&s, "Ada", None);
        // A click on the card of Cog: its offer, and the camera on Cog.
        let card = hud_card(&s, 3);
        s.click_rect(card);
        let mut centered = s.camera;
        centered.center_on(view(&s).unit(3).unwrap().pos, &s.frame, false);
        assert_eq!(s.map_layout(), centered.layout(&s.frame));
        let actions = check(&s, "Cog", Some(3));
        let Action::Mutate { bonus, .. } = &actions[1] else { unreachable!() };
        s.click_button(&Button::Bonus(actions[1].clone()));
        assert_eq!((bonuses_of(&s, 3), bonuses_of(&s, 1).len()), (vec![bonus.to_string()], 0));
        assert_eq!(view(&s).active_unit, Some(1));
        // Then the next open offer: the active unit, then the last one. The keys take a bonus of the shown offer.
        let actions = check(&s, "Ada", None);
        s.click_button(&Button::Bonus(actions[0].clone()));
        check(&s, "Brask", Some(2));
        s.key(Key::Mutate(2));
        assert_eq!((bonuses_of(&s, 1).len(), bonuses_of(&s, 2).len()), (1, 1));
        assert_eq!((shown_offer(&s), count_parts(&s, "offer")), (None, 0));
        // A card without an offer selects nothing.
        let card = hud_card(&s, 2);
        s.click_rect(card);
        assert_eq!((s.offer_unit, shown_offer(&s)), (None, None));
    }
}

/// At the start of each squad turn the offer of the active unit shows, or else the first other one.
#[test]
fn a_new_turn_shows_the_offer_of_the_active_unit() {
    let mut s = with_offers(frames()[1]);
    let title = |s: &Session| shown_offer(s).unwrap().0;
    let card = hud_card(&s, 2);
    s.click_rect(card);
    // The keys use the unit that the player selected, and the details show it first.
    assert_eq!(title(&s), "Brask: choose a bonus");
    let first = crate::panel::panel_lines(&s).into_iter().find(|l| l.text.starts_with("MUTATION OFFER")).unwrap();
    assert!(first.text.contains("Brask [2]"), "{}", first.text);
    // Also during the animations, the old state shows until the new turn starts.
    s.animate = true;
    s.click_button(&Button::EndTurn);
    s.tick(60.0);
    assert_eq!((view(&s).active_unit, title(&s).as_str()), (Some(3), "Cog: choose a bonus"));
    // Cog has no offer in its next turn: the first other unit by id.
    s.key(Key::Mutate(1));
    assert_eq!((bonuses_of(&s, 3).len(), title(&s).as_str()), (1, "Ada: choose a bonus"));
}

/// The lines in `Details` work for a unit that is not active.
#[test]
fn a_click_on_an_offer_line_in_the_details_gives_the_bonus_to_its_unit() {
    let mut s = with_offers(frames()[1]);
    s.click_button(&Button::Details);
    let panel = build(&s).panel.unwrap();
    let to_brask = |l: &Line| matches!(l.click, Some(Action::Mutate { target: Some(2), .. }));
    let i = panel.rows.iter().position(to_brask).expect("a line for Brask");
    let (x, y) = panel.area.row_pos(i);
    s.click_at(x as f32 + 5.0, y as f32 + 3.0);
    assert_eq!([1, 2, 3].map(|id| bonuses_of(&s, id).len()), [0, 1, 0], "{}", s.message);
    assert_eq!(view(&s).active_unit, Some(1));
}

/// `least` has the smallest number of actions by a menu, actions by a card, bonuses and `go` actions for these seeds.
fn check_each_legal_action(seeds: &[u64], least: [usize; 4]) {
    let (mut by_menu, mut by_card, mut bonuses, mut gos) = (0, 0, 0, 0);
    for &seed in seeds {
        let mut s = Session::new(seed);
        let script = "analyse bio; research springs; fit springs 1; fit springs 2; launch";
        let mut text = Campaign::new(seed);
        for action in script.split("; ") {
            s.apply_all(&[action.to_string()]).unwrap();
            text.act_text(action).unwrap();
        }
        s.set_frame(frames()[seed as usize % 3]);
        let mut rng = Rng::new(seed);
        for _ in 0..45 {
            let Some(game) = s.campaign.expedition() else { break };
            let legal = legal_actions(game);
            let units = unit_hexes(&s);
            let here = view(&s).active().unwrap().pos;
            let place = |a: &Action| hex_of(a, &units, here);
            let hexes: BTreeSet<Hex> = legal.iter().filter_map(place).collect();
            for hex in hexes {
                let (x, y) = point_at(&mut s, hex);
                s.click_at(x, y);
                let (menu, ring) = open_menu(&s);
                for action in legal.iter().filter(|a| place(a) == Some(hex)) {
                    let wanted = EntryAction::Game(action.clone());
                    let i = menu.entries.iter().position(|e| e.action == wanted).unwrap_or_else(|| panic!("{action}"));
                    let b = ring.boxes[i];
                    // `hit` uses the same function.
                    assert_eq!(ring.entry_at(b.x as f32 + 3.0, b.y as f32 + 3.0), Some(i), "{action}");
                }
                s.key(Key::Cancel);
                assert_eq!(s.menu, None);
            }
            // The bonuses of a unit show after a click on its card, with `Details` closed.
            assert_eq!(s.panel, None);
            for bonus in offered(&legal) {
                show_offer_of(&mut s, bonus);
                assert!(build(&s).widgets.iter().any(|w| w.button == Button::Bonus(bonus.clone())), "{bonus}");
                bonuses += 1;
            }

            // One action with the mouse. The text mode gives the same state.
            let mut action = pick(s.game(), &mut rng);
            let tiles = view(&s).tiles;
            let far = tiles[(rng.next_u64() % tiles.len() as u64) as usize].hex();
            if rng.below(4) == 0 && here.distance(far) >= 2 && s.game().go_preview(far).is_ok() {
                action = Action::Go { to: far };
                gos += 1;
            }
            text.expedition_act(&action).unwrap();
            let hand = view(&s).active().unwrap().playable();
            let card = match action {
                Action::Play { card, .. } => Some(card),
                Action::PlaceTrap { .. } => Some(Card::Trap),
                Action::Leap { .. } => Some(Card::Leap),
                _ => None,
            };
            match (card, &action) {
                (Some(card), _) if rng.below(2) == 0 => {
                    s.click_button(&Button::Card(hand.iter().position(|c| *c == card).unwrap()));
                    if card.needs_hex() || card.needs_target() {
                        assert_eq!(s.pending, Some(card));
                        left(&mut s, place(&action).unwrap());
                    }
                    by_card += 1;
                }
                (_, Action::Mutate { .. }) => {
                    show_offer_of(&mut s, &action);
                    s.click_button(&Button::Bonus(action.clone()));
                }
                (_, Action::EndTurn) => s.click_button(&Button::EndTurn),
                _ => {
                    left(&mut s, place(&action).unwrap());
                    click_entry(&mut s, &action);
                    by_menu += 1;
                }
            }
            assert_eq!(s.campaign.snapshot(), text.snapshot(), "{action}: {}", s.message);
            assert_eq!((s.menu, s.pending), (None, None));
        }
    }
    let found = [by_menu, by_card, bonuses, gos];
    assert!(found.iter().zip(least).all(|(n, least)| *n >= least), "{found:?}");
}

#[test]
fn a_click_outside_a_right_click_and_esc_close_the_menu_without_an_action() {
    let mut s = Session::flying(1);
    let before = s.campaign.snapshot();
    let here = view(&s).active().unwrap().pos;
    for way in 0..4 {
        left(&mut s, here);
        assert_eq!(s.menu, Some(here));
        match way {
            0 => left(&mut s, Hex::new(-9, 0)),
            1 => right(&mut s, Hex::new(-9, 0)),
            2 => s.key(Key::Cancel),
            // Also a click on a button of the HUD only closes the menu.
            _ => s.click_button(&Button::EndTurn),
        }
        assert_eq!((s.menu, s.campaign.snapshot() == before), (None, true), "{way}");
    }
}

/// A right click attacks an enemy in range, moves to a free hex, and opens the menu when the action has a warning.
#[test]
fn a_right_click_does_the_default_action_or_opens_the_menu() {
    let (mut attacks, mut moves, mut warned) = (0, 0, 0);
    for seed in 1..=30 {
        let mut s = Session::flying(seed);
        let mut text = Campaign::new(seed);
        text.act_text("launch").unwrap();
        let mut rng = Rng::new(seed);
        for _ in 0..120 {
            if attacks > 0 && moves > 0 && warned > 0 {
                return;
            }
            let Some(game) = s.campaign.expedition() else { break };
            let v = view(&s);
            let warnings = game.legal_actions().into_iter().map(|i| i.warning);
            let legal: Vec<(Action, Option<String>)> = legal_actions(game).into_iter().zip(warnings).collect();
            let units = unit_hexes(&s);
            let here = v.active().unwrap().pos;
            // Each action with a warning only opens the menu.
            let usual = |a: &Action| matches!(a, Action::Attack { .. } | Action::Move { .. });
            for (action, _) in legal.iter().filter(|(a, w)| usual(a) && w.is_some()) {
                let hex = hex_of(action, &units, here).unwrap();
                right(&mut s, hex);
                assert_eq!((s.menu, s.campaign.snapshot() == text.snapshot()), (Some(hex), true), "{action}");
                s.key(Key::Cancel);
                warned += 1;
            }
            // The squad attacks, or it walks to an enemy in sight.
            let foe = v.units.iter().find(|u| !u.is_squad()).map(|u| u.pos);
            let near = |a: &Action| match (a, foe) {
                (Action::Attack { .. }, _) => true,
                (Action::Move { to }, Some(f)) => to.distance(f) < here.distance(f),
                _ => false,
            };
            let step = legal.iter().find(|(a, w)| near(a) && w.is_none()).map(|(a, _)| a.clone());
            let next = step.unwrap_or_else(|| pick(s.game(), &mut rng));
            text.expedition_act(&next).unwrap();
            let warning = legal.iter().find(|(a, _)| *a == next).and_then(|(_, w)| w.as_ref());
            if usual(&next) && warning.is_none() {
                right(&mut s, hex_of(&next, &units, here).unwrap());
                attacks += usize::from(matches!(next, Action::Attack { .. }));
                moves += usize::from(matches!(next, Action::Move { .. }));
            } else {
                s.apply_all(&[next.to_string()]).unwrap();
            }
            assert_eq!((s.menu, s.campaign.snapshot()), (None, text.snapshot()), "{next}");
        }
    }
    panic!("attacks {attacks}, moves {moves}, warnings {warned}");
}

/// A click on a part of the HUD without a button does nothing, and no click on the HUD gives an action on the map. One
/// test for each window size, so that they run at the same time.
#[test]
fn a_click_on_the_hud_gives_no_map_action_in_the_smallest_window() {
    check_clicks_on_the_hud(frames()[0]);
}

#[test]
fn a_click_on_the_hud_gives_no_map_action_at_1920x1080() {
    check_clicks_on_the_hud(frames()[1]);
}

#[test]
fn a_click_on_the_hud_gives_no_map_action_at_scale_factor_2() {
    check_clicks_on_the_hud(frames()[2]);
}

fn check_clicks_on_the_hud(frame: Frame) {
    for panel in [None, Some(Panel::Log), Some(Panel::Details)] {
        let mut s = Session::flying(1);
        s.set_frame(frame);
        s.panel = panel;
        let before = s.campaign.snapshot();
        let mut blocked = 0;
        for (name, r) in build(&s).parts {
            for i in 0..40 {
                let (x, y) = ((r.x + r.w * (i % 8) / 8) as f32 + 1.0, (r.y + r.h * (i / 8) / 5) as f32 + 1.0);
                let found = hit(&s, x, y);
                assert!(!matches!(found, Hit::Map(_) | Hit::Nothing), "{name} {found:?}");
                if found == Hit::Blocked {
                    s.click_at(x / frame.sf, y / frame.sf);
                    s.right_click_at(x / frame.sf, y / frame.sf);
                    blocked += 1;
                }
            }
        }
        assert!(blocked > 30, "{blocked}");
        assert_eq!((s.campaign.snapshot() == before, s.menu, s.panel), (true, None, panel));
    }
}

#[test]
fn log_and_details_are_never_open_together_and_the_wheel_scrolls() {
    let mut s = Session::flying(1);
    s.apply_all(&vec!["end_turn".to_string(); 12]).unwrap();
    assert_eq!(s.panel, None, "both are closed at the start");
    for (button, panel) in [
        (Button::Log, Some(Panel::Log)),
        (Button::Details, Some(Panel::Details)),
        (Button::Log, Some(Panel::Log)),
        (Button::Log, None),
        (Button::Details, Some(Panel::Details)),
        (Button::Details, None),
    ] {
        s.click_button(&button);
        assert_eq!(s.panel, panel);
        assert_eq!(count_parts(&s, "panel"), usize::from(panel.is_some()));
    }
    // The log starts at the newest event. The wheel goes up to the oldest event, and back.
    s.set_frame(frames()[0]);
    s.click_button(&Button::Log);
    let shown = |s: &Session| {
        let rows = build(s).panel.unwrap().rows;
        rows.iter().map(|r| r.text.trim().to_string()).collect::<Vec<_>>().join(" ")
    };
    let last_event = s.game().events().last().unwrap().text.clone();
    let newest = shown(&s);
    assert!(newest.ends_with(&last_event), "{newest}");
    let area = build(&s).panel.unwrap().rect;
    let on_panel = s.point_of(area);
    let map = s.map_layout();
    // The wheel scrolls only with the mouse on the panel, and it does not change the map then.
    s.mouse_move(Some((400.0, 5.0)));
    s.wheel(1000.0, 60.0);
    assert_eq!(s.scroll, 0);
    s.mouse_move(Some(on_panel));
    s.wheel(1000.0, 60.0);
    assert_eq!(s.map_layout(), map);
    assert!(s.scroll > 0 && shown(&s).contains("The squad lands on the planet"), "{}", shown(&s));
    s.wheel(-0.5, 0.0);
    s.wheel(-1000.0, 0.0);
    assert_eq!((s.scroll, shown(&s)), (0, newest));
    // The details start at the top.
    s.click_button(&Button::Details);
    assert!(shown(&s).starts_with("BRASSBLIGHT "));
    s.mouse_move(Some(on_panel));
    s.wheel(1.0, 0.0);
    assert_eq!(s.scroll, 0);
    s.wheel(-1000.0, 0.0);
    assert!(s.scroll > 0 && shown(&s).contains("> "), "{}", shown(&s));
}

/// With a closed log the last 3 events show for a short time. The open log has them, so they do not show with it.
#[test]
fn the_last_events_show_for_a_short_time() {
    let mut s = Session::flying(1);
    s.apply_all(&["end_turn".to_string()]).unwrap();
    // The newest events that fit completely in 4 rows, in their order.
    let events: Vec<String> = s.game().events().iter().rev().take(TOAST_EVENTS).rev().map(|e| e.text.clone()).collect();
    let text = message_rows(&s);
    let shown = text.join(" ");
    assert!(!shown.is_empty() && (0..TOAST_EVENTS).any(|i| events[i..].join(" ") == shown), "{shown}: {events:?}");
    s.toggle_panel(Panel::Log);
    assert_eq!(count_parts(&s, "last events"), 0);
    s.toggle_panel(Panel::Log);
    s.hud_dirty = false;
    s.tick(60.0);
    assert_eq!((count_parts(&s, "last events"), s.hud_dirty), (0, true));
    // An action shows them again.
    s.apply_all(&["end_turn".to_string()]).unwrap();
    assert_eq!(count_parts(&s, "last events"), 1);
}

/// The mouse alone marches: a click on a hex, a click on `March`. After the animation the last events show the reasons.
#[test]
fn a_click_on_march_moves_the_squad_and_shows_the_stop_reasons() {
    for frame in frames() {
        let mut s = Session::flying(1);
        s.set_frame(frame);
        s.animate = true;
        let to = Hex::new(5, -4);
        left(&mut s, to);
        s.click_entry("march 5 -4");
        assert!(s.playback.is_some() && s.menu.is_none());
        s.tick(60.0);
        let (_, reasons) = s.message.split_once(" stopped: ").expect("a summary");
        let reasons = reasons.split_once(". ").unwrap().0;
        let shown = message_rows(&s).join(" ");
        assert!(shown.contains(&format!("March toward {to} stopped: {reasons}")), "{shown}");
        // The same as the text mode.
        let mut text = Session::flying(1);
        text.apply_all(&["march 5 -4".to_string()]).unwrap();
        assert_eq!((&s.message, s.campaign.snapshot()), (&text.message, text.campaign.snapshot()));
    }
}

/// The rows of the box with the last events and the note.
fn message_rows(s: &Session) -> Vec<String> {
    let hud = build(s);
    let Some((_, area)) = hud.parts.iter().find(|(name, _)| *name == "last events") else { return Vec::new() };
    let inside = hud.paints.iter().filter(|p| area.has(p.rect.x as f32, p.rect.y as f32));
    let text = |p: &Paint| if let Shape::Text { text, .. } = &p.shape { Some(text.trim().to_string()) } else { None };
    inside.filter_map(text).collect()
}

/// The box never has more than 4 rows. A note comes before the events, and a long note ends with dots.
#[test]
fn the_messages_have_4_rows_at_most() {
    let mut most = 0;
    for frame in frames() {
        let mut s = Session::flying(1);
        s.set_frame(frame);
        for _ in 0..25 {
            if s.campaign.expedition().is_none() {
                break;
            }
            let rows = message_rows(&s).len();
            assert!((1..=TOAST_ROWS).contains(&rows), "{rows}");
            most = most.max(rows);
            s.note = Some("A short note.".to_string());
            assert!(message_rows(&s).last().unwrap().ends_with("> A short note."), "{:?}", message_rows(&s));
            s.note = Some("A long note. ".repeat(40));
            let rows = message_rows(&s);
            assert!(rows.len() == TOAST_ROWS && rows[0].starts_with("> A long") && rows[3].ends_with(" ..."), "{rows:?}");
            s.key(Key::EndTurn);
        }
    }
    assert!(most >= 3, "{most}");
}

/// A drag with the left or the middle button moves the map. It gives no menu and no action, also with a card that
/// waits for a target. A short press still opens the menu.
#[test]
fn a_drag_moves_the_map_and_gives_no_action_and_no_menu() {
    for frame in frames() {
        let mut s = Session::flying(1);
        s.set_frame(frame);
        let before = s.campaign.snapshot();
        let here = view(&s).active().unwrap().pos;
        let (x, y) = point_at(&mut s, here);
        for (button, pending) in [(Grab::Left, None), (Grab::Middle, None), (Grab::Left, Some(Card::Patch))] {
            s.center_on(here);
            s.pending = pending;
            let from = s.map_layout().origin;
            s.mouse_down(button, x, y);
            for i in 1..=10 {
                s.drag_to(x + 6.0 * i as f32, y - 3.0 * i as f32);
                s.mouse_move(Some((x + 6.0 * i as f32, y - 3.0 * i as f32)));
                assert_eq!(s.hit, Hit::Nothing, "no tooltip while the map moves");
            }
            s.mouse_up(button);
            let to = s.map_layout().origin;
            let moved = [(to.0 - from.0) as f32 / frame.sf - 60.0, (to.1 - from.1) as f32 / frame.sf + 30.0];
            assert!(moved.iter().all(|d| d.abs() <= 1.0), "{frame:?}: {from:?} {to:?}");
            assert_eq!((s.menu, s.pending, s.campaign.snapshot() == before), (None, pending, true));
        }
        s.pending = None;
        // The same hex is under the mouse after the drag: the click and the map use the same camera.
        s.mouse_move(Some((x + 60.0, y - 30.0)));
        assert_eq!(s.hover(), Some(here));
        // A small movement of the hand is still a click. The middle button does not click.
        for (button, menu) in [(Grab::Middle, None), (Grab::Left, Some(here))] {
            s.mouse_down(button, x + 60.0, y - 30.0);
            s.drag_to(x + 62.0, y - 29.0);
            s.mouse_up(button);
            assert_eq!(s.menu, menu);
        }
        // An open menu closes when the camera moves, with a drag and with the wheel.
        s.mouse_down(Grab::Left, 700.0, 600.0);
        s.drag_to(730.0, 600.0);
        assert_eq!(s.menu, None);
        s.mouse_up(Grab::Left);
        s.open_menu(here).unwrap();
        s.mouse_move(Some((700.0, 600.0)));
        let scale = s.map_layout().scale;
        s.wheel(1.0, 1.0);
        assert!(s.map_layout().scale > scale && s.menu.is_none());
        assert!(s.campaign.snapshot() == before);
        // A press on a part of the HUD moves nothing.
        let map = s.map_layout();
        s.mouse_down(Grab::Left, 400.0, 5.0);
        s.drag_to(500.0, 90.0);
        s.mouse_up(Grab::Left);
        assert_eq!((s.map_layout(), s.menu), (map, None));
    }
}

/// A click gives the correct hex for each scale step, for a moved camera, and at the scale factors 1 and 2.
#[test]
fn a_click_gives_the_correct_hex_at_each_scale_and_place_of_the_camera() {
    for frame in frames() {
        let mut s = Session::flying(1);
        s.set_frame(frame);
        s.show_all();
        let mut scales = BTreeSet::new();
        for _ in 0..crate::camera::STEPS {
            scales.insert(s.map_layout().scale);
            for center in [Hex::new(0, 0), Hex::new(5, -9), Hex::new(-12, 6), Hex::new(12, 0)] {
                s.center_on(center);
                // Two hexes around the middle of the view, on their real place.
                for hex in [center, Hex::new(center.q - center.q.signum(), center.r)] {
                    let (x, y) = s.map_layout().hex_center(hex);
                    let (x, y) = (x as f32 / frame.sf, y as f32 / frame.sf);
                    s.mouse_down(Grab::Left, x, y);
                    s.mouse_up(Grab::Left);
                    assert_eq!(s.menu, Some(hex), "{frame:?} {:?}", s.camera);
                    s.key(Key::Cancel);
                }
            }
            s.center_on(Hex::new(0, 0));
            let middle = s.point_of(hex_rect(&s, Hex::new(0, 0)));
            s.mouse_move(Some(middle));
            s.wheel(1.0, 1.0);
        }
        assert!(scales.len() >= 5, "{scales:?}");
    }
}

/// The camera centers on the active squad unit at the start of its turn. An action in the turn does not move it.
#[test]
fn the_camera_goes_to_the_unit_at_the_start_of_its_turn() {
    let mut s = Session::flying(1);
    let mut rng = Rng::new(5);
    let (mut turns, mut same) = (0, 0);
    let mut last = None;
    for _ in 0..80 {
        let Some(game) = s.campaign.expedition() else { break };
        let v = View::from_game(game);
        let unit = v.active().unwrap();
        let turn = Some((v.round, unit.id));
        let before = s.map_layout();
        if turn != last {
            let mut centered = s.camera;
            centered.center_on(unit.pos, &s.frame, false);
            assert_eq!(before, centered.layout(&s.frame), "{}", unit.label());
            assert!(s.frame.clear_area(false).contains(&hex_rect(&s, unit.pos)));
            turns += 1;
        }
        last = turn;
        // The player looks at another place, and then does an action.
        s.center_on(Hex::new(3, 3));
        let moved = s.map_layout();
        let action = pick(s.game(), &mut rng);
        s.apply_all(&[action.to_string()]).unwrap();
        let next = s.campaign.expedition().map(View::from_game).and_then(|v| Some((v.round, v.active_unit?)));
        if next == turn {
            assert_eq!(s.map_layout(), moved, "{action}");
            same += 1;
        }
    }
    assert!(turns > 10 && same > 10, "{turns} {same}");
}

/// A click on a squad card centers the camera on this unit.
#[test]
fn a_click_on_a_unit_card_centers_the_camera() {
    let mut s = Session::flying(1);
    s.center_on(Hex::new(12, -12));
    let away = s.map_layout();
    let card = hud_card(&s, 2);
    s.click_rect(card);
    let mut centered = s.camera;
    centered.center_on(view(&s).unit(2).unwrap().pos, &s.frame, false);
    assert_eq!(s.map_layout(), centered.layout(&s.frame));
    assert_ne!(s.map_layout(), away);
}

/// An enemy in sight and out of the window has an arrow, and a click on it shows the enemy. An enemy in the window has
/// no arrow.
#[test]
fn an_enemy_out_of_the_window_has_an_arrow() {
    let arrows = |s: &Session| -> BTreeSet<u32> {
        let hud = build(s);
        hud.widgets.iter().filter_map(|w| if let Button::Arrow(id) = w.button { Some(id) } else { None }).collect()
    };
    let (mut outside, mut inside) = (0, 0);
    for seed in 1..=6 {
        let mut s = Session::flying(seed);
        s.set_frame(frames()[seed as usize % 3]);
        let mut rng = Rng::new(seed);
        for _ in 0..80 {
            if s.campaign.expedition().is_none() || (outside > 30 && inside > 30) {
                break;
            }
            let v = view(&s);
            let enemies: Vec<&UnitView> = v.units.iter().filter(|u| !u.is_squad()).collect();
            if enemies.is_empty() {
                assert!(arrows(&s).is_empty());
            } else {
                // The largest scale, with the camera at each corner of the map.
                let zoomed = s.camera;
                let (x, y) = s.point_of(s.frame.clear_area(false));
                s.mouse_move(Some((x, y)));
                s.wheel(0.0, 20.0);
                for (q, r) in [(12, 0), (-12, 0), (0, -12), (0, 12)] {
                    s.center_on(Hex::new(q, r));
                    check_places(&s);
                    let shown = arrows(&s);
                    for u in &enemies {
                        let (cx, cy) = s.map_layout().hex_center(u.pos);
                        let in_window = s.frame.rect().has(cx as f32, cy as f32);
                        let in_view = s.frame.clear_area(false).has(cx as f32, cy as f32);
                        assert!(in_window || shown.contains(&u.id), "{} has no arrow", u.label());
                        assert!(!in_view || !shown.contains(&u.id), "{} has an arrow", u.label());
                        outside += usize::from(!in_window);
                        inside += usize::from(in_view);
                    }
                    if let Some(id) = shown.first() {
                        s.click_button(&Button::Arrow(*id));
                        assert!(!arrows(&s).contains(id));
                        let pos = v.unit(*id).unwrap().pos;
                        assert!(s.frame.clear_area(false).contains(&hex_rect(&s, pos)));
                    }
                }
                // The full map: no arrow.
                s.show_all();
                assert!(arrows(&s).is_empty());
                s.camera = zoomed;
            }
            let here = v.active().unwrap().pos;
            let away = |a: &&Action| matches!(a, Action::Move { to } if to.distance(Hex::new(0, 0)) > here.distance(Hex::new(0, 0)));
            let step = legal_actions(s.game()).iter().find(away).cloned().filter(|_| enemies.is_empty());
            let action = step.unwrap_or_else(|| pick(s.game(), &mut rng));
            s.apply_all(&[action.to_string()]).unwrap();
        }
    }
    assert!(outside > 10 && inside > 10, "{outside} {inside}");
}

/// A grey card gives its reason in the tooltip. A click on it shows the same words.
#[test]
fn a_grey_card_has_one_name_for_its_reason() {
    let mut s = Session::flying(1);
    let mut found = 0;
    for _ in 0..12 {
        let hand = view(&s).active().unwrap().playable();
        for (i, card) in hand.into_iter().enumerate() {
            let hud = build(&s);
            let tip = &hud.widgets.iter().find(|w| w.button == Button::Card(i)).unwrap().tip;
            let why = card_problem(s.game(), card);
            let hint = tip.iter().find(|(text, _)| text.starts_with("Not now: "));
            assert_eq!(hint.map(|(text, _)| text.clone()), why, "{tip:?}");
            if let Some(why) = why {
                let before = s.campaign.snapshot();
                s.click_button(&Button::Card(i));
                assert_eq!((s.note.as_ref(), s.campaign.snapshot() == before), (Some(&why), true));
                found += 1;
            }
        }
        s.key(Key::EndTurn);
    }
    assert!(found > 3, "{found}");
}

/// The restart needs only the mouse, on the ship and in an expedition, and it asks first.
#[test]
fn the_menu_button_restarts_after_a_question() {
    fn press(s: &mut Session, button: Button) {
        let (rect, widgets) = system_menu(s).expect("an open menu");
        assert!(s.frame.rect().contains(&rect));
        let w = widgets.iter().find(|w| w.button == button).unwrap_or_else(|| panic!("no {button:?}"));
        assert!(rect.contains(&w.rect));
        s.click_rect(w.rect);
    }
    for start in ["analyse minerals", "launch"] {
        for frame in frames() {
            let mut s = Session::new(1);
            s.set_frame(frame);
            s.apply_all(&[start.to_string()]).unwrap();
            let before = s.campaign.snapshot();
            let menu = menu_button(&s);
            for (first, second) in [(Button::Close, None), (Button::Restart, Some(Button::CancelRestart))] {
                s.click_rect(menu);
                assert_eq!(s.system, System::List);
                press(&mut s, first);
                if let Some(second) = second {
                    assert_eq!(s.system, System::Confirm);
                    press(&mut s, second);
                }
                assert_eq!((s.system, s.campaign.snapshot() == before), (System::Closed, true));
            }
            s.click_rect(menu);
            press(&mut s, Button::Restart);
            press(&mut s, Button::ConfirmRestart);
            assert_eq!(s.campaign.snapshot(), Campaign::new(1).snapshot());
            assert_eq!((s.system, s.frame), (System::Closed, frame));
        }
    }
}

#[test]
fn a_click_on_a_unit_card_marks_the_unit_on_the_map() {
    let mut s = Session::flying(1);
    let before = overlay(&s).len();
    let card = hud_card(&s, 2);
    s.click_rect(card);
    assert_eq!(s.focus, Some(2));
    assert!(overlay(&s).len() > before);
    s.click_rect(card);
    assert_eq!(s.focus, None);
}

/// The squad card on the left with this unit.
fn hud_card(s: &Session, id: u32) -> Rect {
    let hud = build(s);
    let left = s.frame.left_column();
    hud.widgets.iter().find(|w| w.button == Button::Unit(id) && left.contains(&w.rect)).expect("a card").rect
}

#[test]
fn the_tooltip_has_the_terrain_the_content_and_the_values_of_the_unit() {
    fn tip(s: &Session, hex: Hex) -> String {
        hover_tip(s, &view(s), hex).into_iter().map(|(t, _)| t).collect::<Vec<_>>().join("\n")
    }
    let s = Session::flying(1);
    let v = view(&s);
    assert!(tip(&s, v.wrecks[0].pos).contains(&format!("Wreck: salvage gives 2 cards {}", v.wrecks[0].content.name())));
    assert!(tip(&s, v.caches[0].pos).contains(&format!("Supply cache: {}", v.caches[0].content)));
    assert!(tip(&s, v.pods[0].pos).contains("Blight pod: full"));
    let ada = tip(&s, v.unit(1).unwrap().pos);
    for part in ["Ada [1]  HP 10/10  AP 3/3", "damage 3, range 4, speed 5", "Landing zone", "mutation 0/15  blight: enemy in 19 rounds"] {
        assert!(ada.contains(part), "{part}: {ada}");
    }
    let scrub = v.tiles.iter().find(|t| v.terrain(t.hex()) == Some("scrub")).unwrap().hex();
    assert!(tip(&s, scrub).contains("Scrub: cover, "), "{}", tip(&s, scrub));
    let unseen = v.tiles.iter().find(|t| t.visibility == "unseen").unwrap().hex();
    let steps = s.game().go_preview(unseen).unwrap().steps;
    let text = tip(&s, unseen);
    assert!(text.contains("Not seen yet") && text.contains(&format!("Go: {steps} steps, into unseen ground")), "{text}");
    // An enemy with its next attack.
    let mut rng = Rng::new(1);
    for seed in 1..=20 {
        let mut s = Session::flying(seed);
        for _ in 0..150 {
            let Some(game) = s.campaign.expedition() else { break };
            let v = view(&s);
            if let Some((t, hit)) = v.threats.iter().find_map(|t| Some((t, t.target_hit()?))) {
                let text = tip(&s, v.unit(t.enemy).unwrap().pos);
                assert!(text.contains("Next turn: attacks ") && text.contains(&format!("{}% to hit", hit.chance)), "{text}");
                return;
            }
            let action = pick(game, &mut rng);
            s.apply_all(&[action.to_string()]).unwrap();
        }
    }
    panic!("no enemy with an attack");
}

/// Only a hex with a known track has the sprite, the line of the tooltip and the line of the radial menu.
#[test]
fn only_known_tracks_have_a_sprite_and_a_text() {
    let mut new_later = 0;
    for seed in 1..=4 {
        let mut s = Session::flying(seed);
        let mut rng = Rng::new(seed);
        let mut before: BTreeSet<Hex> = BTreeSet::new();
        for step in 0..60 {
            let Some(game) = s.campaign.expedition() else { break };
            let v = view(&s);
            let known: Vec<(Hex, String, u32)> =
                game.tracks().iter().map(|t| (t.pos, t.direction.to_string(), t.round)).collect();
            let shown: Vec<(Hex, String, u32)> = v.tracks.iter().map(|t| (t.pos, t.direction.clone(), t.round)).collect();
            assert_eq!(known, shown);
            let marks: BTreeSet<Hex> = v.track_marks().into_iter().map(|(h, _)| h).collect();
            assert_eq!(marks, known.iter().map(|(h, _, _)| *h).collect());
            assert!(marks.iter().all(|h| v.fog(*h) != crate::view::Fog::Unseen));
            // A hex that the squad learns now had no sprite before.
            new_later += marks.difference(&before).filter(|_| step > 0).count();
            before = marks.clone();
            for t in v.tiles.iter().map(|t| t.hex()) {
                let line = hex_tip(&s, &v, t).into_iter().map(|(text, _)| text).find(|text| text.starts_with("Tracks: "));
                assert_eq!((line.is_some(), &line), (marks.contains(&t), &v.track_text(t)));
            }
            let action = pick(game, &mut rng);
            s.apply_all(&[action.to_string()]).unwrap();
        }
    }
    assert!(new_later > 5, "{new_later}");
}

#[test]
fn the_texts_of_the_tracks_have_the_known_data() {
    use crate::view::TrackView;
    let texts = |s: &Session| -> Vec<String> {
        let text = |p: Paint| if let Shape::Text { text, .. } = p.shape { Some(text) } else { None };
        overlay(s).into_iter().filter_map(text).collect()
    };
    let mut v = view(&Session::flying(1));
    let track = |q: i32, direction: &str, round: u32| TrackView { pos: Hex::new(q, 0), direction: direction.to_string(), round };
    v.round = 6;
    v.tracks = vec![track(5, "NE", 4), track(4, "E", 0), track(3, "SW", 0)];
    assert_eq!(v.track_text(Hex::new(5, 0)).unwrap(), "Tracks: the Brassback went NE, 2 rounds ago");
    assert_eq!(v.track_text(Hex::new(3, 0)).unwrap(), "Tracks: the Brassback went SW, before the landing");
    let line = "Tracks: the Brassback went NE at (5, 0), 2 rounds ago; E at (4, 0), before the landing";
    assert_eq!(crate::panel::tracks_line(&v).unwrap(), line);
    let third = std::f32::consts::FRAC_PI_3;
    assert_eq!(v.track_marks(), [(Hex::new(5, 0), third), (Hex::new(4, 0), 0.0), (Hex::new(3, 0), 4.0 * third)]);
    v.tracks.clear();
    assert_eq!((crate::panel::tracks_line(&v), v.track_text(Hex::new(5, 0))), (None, None));

    // In the window: the panel, the mouse on the hex, and the radial menu of the hex, with and without an entry.
    let (mut with_entries, mut with_reason) = (0, 0);
    for seed in 1..=6 {
        for frame in frames() {
            let mut s = Session::flying(seed);
            s.set_frame(frame);
            let v = view(&s);
            let line = crate::panel::tracks_line(&v).unwrap();
            let lines = crate::panel::panel_lines(&s);
            let at = lines.iter().position(|l| l.text == line).expect("the line of the tracks");
            assert!(lines[at - 1].text.contains("goal: destroy the Brassback"), "{lines:#?}");
            for t in &v.tracks {
                s.center_on(t.pos);
                let start: String = v.track_text(t.pos).unwrap().chars().take(24).collect();
                let (x, y) = s.point_of(hex_rect(&s, t.pos));
                s.mouse_move(Some((x, y)));
                assert_eq!(s.hover(), Some(t.pos));
                assert!(texts(&s).iter().any(|text| text.starts_with(&start)), "{start}: {:?}", texts(&s));
                s.open_menu(t.pos).unwrap();
                s.mouse_move(None);
                assert!(texts(&s).iter().any(|text| text.starts_with(&start)), "{start}: {:?}", texts(&s));
                let entries = open_menu(&s).0.entries.len();
                (with_entries, with_reason) = (with_entries + entries.min(1), with_reason + usize::from(entries == 0));
                s.key(Key::Cancel);
            }
        }
    }
    println!("{with_entries} menus with an entry, {with_reason} without one");
    assert!(with_entries > 0);
}

/// The texts of the UI name no key other than `Esc`.
#[test]
fn the_ui_names_no_key_other_than_esc() {
    fn check(s: &Session) {
        let mut texts: Vec<String> = Vec::new();
        for p in overlay(s) {
            if let Shape::Text { text, .. } = p.shape {
                texts.push(text);
            }
        }
        if s.campaign.expedition().is_some() {
            texts.extend(crate::panel::panel_lines(s).into_iter().map(|l| l.text));
        }
        texts.extend(build(s).widgets.into_iter().flat_map(|w| w.tip).map(|(t, _)| t));
        for t in texts {
            let t = t.to_lowercase();
            assert!(!t.contains("[key") && !t.contains("key ") && !t.contains("press "), "{t}");
        }
    }
    let mut s = Session::new(1);
    check(&s);
    s.open_market().unwrap();
    check(&s);
    s = Session::flying(1);
    while s.campaign.expedition().is_some() {
        check(&s);
        s.key(Key::EndTurn);
    }
    check(&s);
}
