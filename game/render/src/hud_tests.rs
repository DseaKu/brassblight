//! Tests of the HUD and the mouse: they use the real click positions.

use super::*;
use crate::frame::Frame;
use crate::input::{Key, hex_of};
use crate::paint::Shape;
use crate::rows::CHAR_W;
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
    s.frame.map_layout().sprite_box(hex)
}

fn left(s: &mut Session, hex: Hex) {
    s.click_rect(hex_rect(s, hex));
}

fn right(s: &mut Session, hex: Hex) {
    let (x, y) = s.point_of(hex_rect(s, hex));
    s.right_click_at(x, y);
}

fn unit_hexes(s: &Session) -> Vec<(u32, Hex)> {
    view(s).units.iter().map(|u| (u.id, u.pos)).collect()
}

/// The open radial menu with the places of its entries.
fn open_menu(s: &Session) -> (radial::Menu, radial::Ring) {
    let menu = radial::menu(s.game(), &view(s), s.menu.expect("an open menu"));
    let ring = radial::ring(&s.frame, hex_rect(s, menu.hex), menu.entries.len(), s.frame.middle());
    (menu, ring)
}

/// Clicks the entry with `action` in the open menu.
fn click_entry(s: &mut Session, action: &Action) {
    let (menu, ring) = open_menu(s);
    let i = menu.entries.iter().position(|e| e.action == *action).unwrap_or_else(|| panic!("no entry {action}: {menu:?}"));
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
fn check_places(s: &Session) {
    let hud = build(s).expect("an expedition");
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
    build(s).unwrap().parts.iter().filter(|(name, _)| *name == wanted).count()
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
        let (x, y) = s.frame.map_layout().hex_center(hex);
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
/// A click on this place, on a card or on `End turn` does exactly this action.
#[test]
fn each_legal_action_is_available_with_the_mouse() {
    let (mut by_menu, mut by_card, mut bonuses, mut gos) = (0, 0, 0, 0);
    for seed in 1..=6 {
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
                left(&mut s, hex);
                let (menu, ring) = open_menu(&s);
                for action in legal.iter().filter(|a| place(a) == Some(hex)) {
                    let i = menu.entries.iter().position(|e| e.action == *action).unwrap_or_else(|| panic!("{action}"));
                    let b = ring.boxes[i];
                    // `hit` uses the same function.
                    assert_eq!(ring.entry_at(b.x as f32 + 3.0, b.y as f32 + 3.0), Some(i), "{action}");
                }
                s.key(Key::Cancel);
                assert_eq!(s.menu, None);
            }
            let hud = build(&s).unwrap();
            for bonus in offered(&legal) {
                assert!(hud.widgets.iter().any(|w| w.button == Button::Bonus(bonus.clone())), "{bonus}");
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
                (_, Action::Mutate { .. }) => s.click_button(&Button::Bonus(action.clone())),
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
    assert!(by_menu > 50 && by_card > 5 && bonuses > 0 && gos > 5, "{by_menu} {by_card} {bonuses} {gos}");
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

/// A click on a part of the HUD without a button does nothing, and no click on the HUD gives an action on the map.
#[test]
fn a_click_on_the_hud_gives_no_map_action() {
    for frame in frames() {
        for panel in [None, Some(Panel::Log), Some(Panel::Details)] {
            let mut s = Session::flying(1);
            s.set_frame(frame);
            s.panel = panel;
            let before = s.campaign.snapshot();
            let mut blocked = 0;
            for (name, r) in build(&s).unwrap().parts {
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
        let rows = build(s).unwrap().panel.unwrap().rows;
        rows.iter().map(|r| r.text.trim().to_string()).collect::<Vec<_>>().join(" ")
    };
    let last_event = s.game().events().last().unwrap().text.clone();
    let newest = shown(&s);
    assert!(newest.ends_with(&last_event), "{newest}");
    s.wheel(1000.0);
    assert!(s.scroll > 0 && shown(&s).contains("The squad lands on the planet"), "{}", shown(&s));
    s.wheel(-0.5);
    s.wheel(-1000.0);
    assert_eq!((s.scroll, shown(&s)), (0, newest));
    // The details start at the top.
    s.click_button(&Button::Details);
    assert!(shown(&s).starts_with("BRASSBLIGHT "));
    s.wheel(1.0);
    assert_eq!(s.scroll, 0);
    s.wheel(-1000.0);
    assert!(s.scroll > 0 && shown(&s).contains("> "), "{}", shown(&s));
}

/// With a closed log the last 3 events show for a short time. The open log has them, so they do not show with it.
#[test]
fn the_last_events_show_for_a_short_time() {
    let mut s = Session::flying(1);
    s.apply_all(&["end_turn".to_string()]).unwrap();
    let events: Vec<String> = s.game().events().iter().rev().take(TOAST_EVENTS).rev().map(|e| e.text.clone()).collect();
    let hud = build(&s).unwrap();
    let area = hud.parts.iter().find(|(name, _)| *name == "last events").unwrap().1;
    let mut text = Vec::new();
    for p in hud.paints.iter().filter(|p| area.has(p.rect.x as f32, p.rect.y as f32)) {
        if let Shape::Text { text: row, .. } = &p.shape {
            text.push(row.trim());
        }
    }
    assert_eq!(text.join(" "), events.join(" "));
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
    let hud = build(s).unwrap();
    let left = s.frame.left_column();
    hud.widgets.iter().find(|w| w.button == Button::Unit(id) && left.contains(&w.rect)).expect("a card").rect
}

#[test]
fn the_tooltip_has_the_terrain_the_content_and_the_values_of_the_unit() {
    fn tip(s: &Session, hex: Hex) -> String {
        hex_tip(s, &view(s), hex).into_iter().map(|(t, _)| t).collect::<Vec<_>>().join("\n")
    }
    let s = Session::flying(1);
    let v = view(&s);
    assert!(tip(&s, v.wrecks[0].pos).contains(&format!("Wreck: salvage gives 2 cards {}", v.wrecks[0].content.name())));
    assert!(tip(&s, v.caches[0].pos).contains(&format!("Supply cache: {}", v.caches[0].content)));
    assert!(tip(&s, v.pods[0].pos).contains("Blight pod: full"));
    let ada = tip(&s, v.unit(1).unwrap().pos);
    for part in ["Ada [1]  HP 10/10  AP 3/3", "damage 3, range 4, speed 5", "Landing zone", "mutation 0/15  turns in 19"] {
        assert!(ada.contains(part), "{part}: {ada}");
    }
    let scrub = v.tiles.iter().find(|t| v.terrain(t.hex()) == Some("scrub")).unwrap().hex();
    assert!(tip(&s, scrub).contains("Scrub: cover, "), "{}", tip(&s, scrub));
    let unseen = v.tiles.iter().find(|t| t.visibility == "unseen").unwrap().hex();
    assert!(tip(&s, unseen).contains("Not seen yet"));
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
        if let Some((_, rows)) = crate::rows::screen_rows(s) {
            texts.extend(rows.into_iter().map(|r| r.text));
        } else {
            texts.extend(crate::panel::panel_lines(s).into_iter().map(|l| l.text));
            texts.extend(build(s).unwrap().widgets.into_iter().flat_map(|w| w.tip).map(|(t, _)| t));
        }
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
