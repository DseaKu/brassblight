//! Tests of the ship, the market and the result view: they use the real places and the real clicks. The tests of each
//! single ship action are in `session`.

use super::*;
use crate::frame::Frame;
use crate::hud::tests::check_places;
use crate::hud::{Hit, open_menu, overlay};
use crate::input::Key;
use crate::paint::Shape;
use brassblight_core::{Model, Pilot};

/// The sizes of the acceptance criteria, each also with the scale factor 2.
fn frames() -> Vec<Frame> {
    let sizes = [(1280, 720), (1920, 1080), (3024, 1800)];
    sizes.into_iter().flat_map(|(w, h)| [1.0, 2.0].map(|sf| Frame::new(w, h, sf))).collect()
}

fn after(script: &str) -> Session {
    let mut s = Session::new(1);
    let actions: Vec<String> = script.split("; ").filter(|a| !a.is_empty()).map(str::to_string).collect();
    s.apply_all(&actions).unwrap();
    s
}

/// All tiles with a radial menu.
fn menu_tiles() -> Vec<Tile> {
    let mut out = vec![Tile::Mech(1), Tile::Mech(2), Tile::Mech(3), Tile::Analysis, Tile::Research];
    out.extend(Model::ALL.map(Tile::Model));
    out.extend(Pilot::ALL.map(Tile::Pilot));
    out
}

/// Each painted text of the open radial menu is in the window, and the texts of an entry are in its box.
fn check_menu(s: &Session) {
    let (menu, ring) = open_menu(s).expect("an open menu");
    let window = s.frame.rect();
    let below = Rect { y: areas_of(s).unwrap().top_bar.h, ..window };
    let mut boxes = ring.boxes.clone();
    boxes.push(ring.middle);
    for (i, b) in boxes.iter().enumerate() {
        assert!(window.contains(b) && b.y >= below.y, "{:?}: {b:?}", s.frame);
        assert!(boxes[..i].iter().all(|o| !o.overlaps(b)), "{:?}: {menu:?}", s.frame);
    }
    let canvas = Canvas::new(s.ui_frame());
    for (e, b) in menu.entries.iter().zip(&ring.boxes) {
        assert!(canvas.text_w(&e.label, LARGE) <= b.w && canvas.text_w(&e.cost, SMALL) <= b.w, "{e:?}");
    }
    assert!(canvas.text_w(menu.title.as_ref().unwrap(), LARGE) <= ring.middle.w, "{menu:?}");
}

/// Each text that the player sees, also of a menu or a tooltip, is in the window.
fn check_window(s: &Session) {
    for p in overlay(s) {
        if let Shape::Text { text, .. } = &p.shape {
            assert!(s.frame.rect().contains(&p.rect), "'{text}' {:?} {:?}", p.rect, s.frame);
        }
    }
}

#[test]
fn all_tiles_and_menus_fit_at_each_size() {
    let scripts = ["", "analyse minerals; research plating; fit plating 1", "analyse minerals; launch; extract; extract; extract"];
    for script in scripts {
        for frame in frames() {
            let mut s = after(script);
            s.set_frame(frame);
            check_places(&s);
            check_window(&s);
            if s.screen() == Screen::Result {
                s.key(Key::Other);
            }
            for log in [None, Some(Panel::Log)] {
                s.panel = log;
                for tile in menu_tiles() {
                    s.open_tile_menu(tile).unwrap();
                    check_places(&s);
                    check_menu(&s);
                    // The mouse on each entry: its description is in the window.
                    for b in open_menu(&s).unwrap().1.boxes {
                        let point = s.point_of(b);
                        s.mouse_move(Some(point));
                        assert!(matches!(s.hit, Hit::Entry(_)));
                        check_window(&s);
                    }
                }
                s.key(Key::Cancel);
            }
        }
    }
}

/// Each tooltip of the ship and of the market is in the window.
#[test]
fn all_tooltips_fit_in_the_window() {
    for frame in frames() {
        for market in [false, true] {
            let mut s = after("hire corvin 1");
            s.set_frame(frame);
            if market {
                s.open_market().unwrap();
            }
            for w in build(&s).unwrap().widgets {
                let point = s.point_of(w.rect);
                s.mouse_move(Some(point));
                assert_eq!(s.hit, Hit::Button(w.button));
                check_window(&s);
            }
        }
    }
}

/// Each model, pilot and upgrade on a tile, with the longest names and full slots.
#[test]
fn the_texts_fit_for_all_models_pilots_planets_and_upgrades() {
    // The start stock pays only one or two of these actions, so each case is a campaign of its own.
    let mut scripts: Vec<String> = Vec::new();
    for id in 1..=3 {
        scripts.extend(Model::START.iter().filter(|m| **m != Model::START[id - 1]).map(|m| format!("buy {m} {id}")));
        scripts.extend(Pilot::ALL.iter().map(|p| format!("hire {p} {id}")));
    }
    scripts.push("analyse minerals; research escape; fit escape 1; fit escape 2".to_string());
    scripts.push("analyse bio; research springs; fit springs 1; fit springs 2; fit springs 3; select fumefen".to_string());
    for script in scripts {
        for frame in frames() {
            for log in [None, Some(Panel::Log)] {
                let mut s = after(&script);
                s.set_frame(frame);
                s.panel = log;
                check_places(&s);
                s.open_market().unwrap();
                check_places(&s);
            }
        }
    }
    // The texts that no short campaign has: the narrowest mech tile is the one next to the open log.
    for frame in frames() {
        let f = areas::ship_frame(&frame);
        let canvas = Canvas::new(f);
        let tile = areas::ship(&f, true).place(Tile::Mech(1)).unwrap();
        let free = tile.w - f.px(2 * PAD + 80 + PAD);
        assert!(canvas.text_w("Dorrit-99 [1]", TITLE) <= free);
        for model in Model::ALL {
            assert!(canvas.text_w(&format!("Mech: {model}"), NORMAL) <= free);
        }
        for upgrade in Upgrade::ALL {
            let slot = (tile.w - f.px(2 * PAD + 8)) / 2;
            assert!(canvas.text_w(upgrade.key(), LARGE) <= slot, "{upgrade}");
        }
    }
}

/// A click on a grey entry changes nothing, shows the same reason as the description, and the menu stays open.
#[test]
fn a_click_on_a_grey_entry_shows_the_reason() {
    let mut found = 0;
    for script in ["", "analyse minerals; research plating; fit plating 1", "hire agna 1"] {
        for tile in menu_tiles() {
            let mut s = after(script);
            s.open_tile_menu(tile).unwrap();
            let before = s.campaign.snapshot();
            let (menu, ring) = open_menu(&s).unwrap();
            for (e, b) in menu.entries.iter().zip(ring.boxes) {
                let Some(why) = &e.locked else { continue };
                let EntryAction::Ship(action) = e.action else { panic!("{e:?}") };
                assert_eq!(s.campaign.ship_action_problem(action).as_ref(), Some(why));
                s.click_rect(b);
                assert_eq!(s.message, format!("Not now: {why}."));
                assert_eq!((s.tile_menu, s.campaign.snapshot() == before), (Some(tile), true), "{}", e.label);
                let point = s.point_of(b);
                s.mouse_move(Some(point));
                let shown: Vec<String> = overlay(&s)
                    .into_iter()
                    .filter_map(|p| if let Shape::Text { text, .. } = p.shape { Some(text.trim().to_string()) } else { None })
                    .collect();
                assert!(shown.join(" ").contains(&format!("Not now: {why}.")), "{shown:?}");
                found += 1;
            }
        }
    }
    assert!(found > 40, "{found}");
}

#[test]
fn esc_a_right_click_and_a_click_outside_close_the_menu_without_an_action() {
    for tile in menu_tiles() {
        for way in 0..4 {
            let mut s = Session::new(1);
            s.open_tile_menu(tile).unwrap();
            let before = s.campaign.snapshot();
            let (screen, areas) = (s.screen(), areas_of(&s).unwrap());
            let entry = open_menu(&s).unwrap().1.boxes[0];
            let ((x, y), large) = (s.point_of(entry), areas.tiles.last().unwrap().1);
            match way {
                0 => s.key(Key::Cancel),
                1 => s.right_click_at(x, y),
                2 => s.click_at(1.0, 1.0),
                // Also a click on the large button only closes the menu.
                _ => s.click_rect(large),
            }
            assert_eq!((s.tile_menu, s.screen(), s.campaign.snapshot() == before), (None, screen, true), "{tile:?} {way}");
        }
    }
}

#[test]
fn a_click_on_a_planet_selects_only_an_open_one() {
    for frame in frames() {
        let mut s = Session::new(1);
        s.set_frame(frame);
        s.click_tile(Tile::Planet(Planet::Fumefen));
        assert_eq!(s.campaign.planet(), Planet::Fumefen);
        let before = s.campaign.snapshot();
        s.click_tile(Tile::Planet(Planet::Ironreach));
        assert_eq!((s.campaign.planet(), s.campaign.snapshot() == before), (Planet::Fumefen, true));
        assert!(s.message.starts_with("Not now: Iron Reach is locked"), "{}", s.message);
    }
}

/// The first input only closes the result view, each kind of it, also when it is on a tile behind the box.
#[test]
fn the_first_input_on_the_result_view_only_closes_it() {
    let end = "launch; extract; extract; extract";
    let launch = areas_of(&Session::new(1)).unwrap().place(Tile::Launch).unwrap();
    for way in 0..6 {
        let mut s = after(end);
        assert_eq!(s.screen(), Screen::Result);
        let before = s.campaign.snapshot();
        let (x, y) = s.point_of(launch);
        match way {
            0 => s.click_button(&Button::ToShip),
            1 => s.click_at(x, y),
            2 => s.right_click_at(x, y),
            3 => s.key(Key::Launch),
            4 => s.key(Key::Cancel),
            _ => {
                let menu = areas_of(&s).unwrap().menu_button;
                s.click_rect(menu);
            }
        }
        assert_eq!((s.screen(), s.system, s.campaign.snapshot() == before), (Screen::Ship, System::Closed, true), "{way}");
    }
    // Before the first expedition the tile is grey and opens nothing.
    let mut s = Session::new(1);
    s.click_tile(Tile::LastExpedition);
    assert_eq!((s.screen(), s.message.as_str()), (Screen::Ship, "Not now: no expedition is finished."));
}

#[test]
fn the_log_on_the_ship_has_all_events_and_scrolls() {
    let mut s = after("analyse minerals; launch; extract; extract; extract; analyse bio");
    for frame in frames() {
        s.set_frame(frame);
        s.click_button(&Button::Log);
        assert_eq!(s.panel, Some(Panel::Log));
        let shown = |s: &Session| {
            let rows = build(s).unwrap().panel.unwrap().rows;
            rows.iter().map(|r| r.text.trim().to_string()).collect::<Vec<_>>().join(" ")
        };
        let events = s.campaign.events();
        let (first, last) = (events[0].text.clone(), events.last().unwrap().text.clone());
        assert!(shown(&s).ends_with(&last), "{}", shown(&s));
        let panel = build(&s).unwrap().panel.unwrap();
        let point = s.point_of(panel.rect);
        s.mouse_move(Some(point));
        s.wheel(1000.0, 0.0);
        assert!(shown(&s).starts_with(&format!("--- SHIP --- {first}")), "{}", shown(&s));
        assert_eq!(s.scroll, panel.scroll_max);
        // The tiles still work next to the open log. A click on the log does nothing.
        s.click_rect(panel.rect);
        s.click_tile(Tile::Mech(3));
        assert_eq!((s.tile_menu, s.panel), (Some(Tile::Mech(3)), Some(Panel::Log)));
        s.key(Key::Cancel);
        s.click_button(&Button::Log);
        assert_eq!(s.panel, None);
    }
}

/// A long message has 2 rows, and its tooltip has the full text.
#[test]
fn the_message_has_two_rows_at_most() {
    let mut s = Session::new(1);
    s.message = "A long message. ".repeat(40);
    check_places(&s);
    let hud = build(&s).unwrap();
    let area = areas_of(&s).unwrap().message;
    let rows = hud.paints.iter().filter(|p| matches!(p.shape, Shape::Text { .. }) && area.contains(&p.rect)).count();
    assert_eq!(rows, MESSAGE_ROWS);
    let tip = &hud.widgets.iter().find(|w| w.button == Button::Info("message")).unwrap().tip;
    assert_eq!(tip[0].0, s.message);
}

/// The options for screenshots: the menu opens on the correct screen, and not in an expedition.
#[test]
fn the_menu_and_the_log_open_for_a_screenshot() {
    let mut s = after("launch; extract; extract; extract");
    s.open_tile_menu(Tile::Research).unwrap();
    assert_eq!((s.screen(), s.tile_menu), (Screen::Ship, Some(Tile::Research)));
    s.open_tile_menu(Tile::Pilot(Pilot::Agna)).unwrap();
    assert_eq!(s.screen(), Screen::Market);
    assert!(s.open_tile_menu(Tile::Launch).is_err());
    let mut s = after("launch; extract; extract; extract");
    s.open_panel(Panel::Log).unwrap();
    assert_eq!((s.screen(), s.panel), (Screen::Ship, Some(Panel::Log)));
    assert!(s.open_panel(Panel::Details).is_err());
    assert!(Session::flying(1).open_tile_menu(Tile::Mech(1)).is_err());
}
