//! The tiles and the radial menus of the black market: the mech models and the pilots. All values, costs and reasons
//! come from `brassblight-core`.

use crate::areas::Tile;
use crate::layout::Rect;
use crate::paint::{LARGE, NORMAL, wrapped};
use crate::radial::Entry;
use crate::ship::{Look, PAD, Painter, TITLE, Tip, entry, kept_upgrades, not_now};
use crate::view::squad_sprite;
use brassblight_core::{Campaign, Model, Pilot, ShipAction};

/// The title and the entries of the menu of a model: `Replace Ada [1]` for each mech.
pub(crate) fn model_menu(campaign: &Campaign, model: Model) -> (String, Vec<Entry>) {
    let entries = (1..).zip(campaign.roster()).map(|(id, m)| {
        let upgrades = kept_upgrades(&m.upgrades);
        let text = format!("{} [{id}] gets a {model} ({}) for the {}. {upgrades}", m.name, model.describe(), m.model);
        entry(campaign, ShipAction::Buy(model, id), format!("Replace {} [{id}]", m.name), text)
    });
    (format!("Mech: {model}"), entries.collect())
}

/// The title and the entries of the menu of a pilot: `Replace Ada [1]` for each mech.
pub(crate) fn pilot_menu(campaign: &Campaign, pilot: Pilot) -> (String, Vec<Entry>) {
    let entries = (1..).zip(campaign.roster()).map(|(id, m)| {
        let (name, skill) = (pilot.name(), pilot.skill());
        let text = format!(
            "{name} ({skill}: {}) takes the place of {} [{id}] in the {}. {} leaves the crew. The mech and its upgrades stay.",
            skill.effect(),
            m.name,
            m.model,
            m.name
        );
        entry(campaign, ShipAction::Hire(pilot, id), format!("Replace {} [{id}]", m.name), text)
    });
    (format!("Pilot: {}", pilot.name()), entries.collect())
}

/// The reasons when no mech can take the offer: each reason one time.
fn problem(entries: &[Entry]) -> Option<String> {
    let mut why: Vec<&str> = Vec::new();
    for e in entries {
        let reason = e.locked.as_deref()?;
        if !why.contains(&reason) {
            why.push(reason);
        }
    }
    Some(not_now(&why.join("; ")))
}

/// The station `Black market` on the ship.
pub(crate) fn station(p: &mut Painter, rect: Rect) {
    let free = Pilot::ALL.into_iter().filter(|pilot| !p.session.campaign.is_hired(*pilot)).count();
    p.market_station(rect, [format!("Mech models: {}", Model::ALL.len()), format!("Pilots to hire: {free}")]);
}

pub(crate) fn model_tile(p: &mut Painter, rect: Rect, model: Model) {
    let problem = problem(&model_menu(&p.session.campaign, model).1);
    let look = if problem.is_some() { Look::Grey } else { Look::Normal };
    let mut tip: Tip = vec![
        (format!("{model}: {}.", model.describe()), 'w'),
        ("Click, then select the mech that it replaces. The upgrades stay.".to_string(), 'T'),
    ];
    tip.extend(problem.map(|why| (why, 'C')));
    p.tile(Tile::Model(model), rect, look, tip);

    let (pad, s) = (p.px(PAD), model.stats());
    let (left, top) = (rect.x + pad, rect.y + pad);
    // The start mechs have the sprite of their place in the squad.
    let id = Model::START.iter().position(|m| *m == model).map_or(1, |i| i as u32 + 1);
    let x = p.icon(left, top, 48, squad_sprite(Some(model.key()), id));
    p.canvas.text(x, top + p.px(16), LARGE, look.key('w'), model.key());
    let mut rows = vec![
        (format!("HP {}  Damage {}", s.max_hp, s.damage), look.key('w')),
        (format!("Range {}  Speed {}", s.range, s.speed), look.key('w')),
    ];
    let frame = p.canvas.frame;
    // The cost of the ripper needs two rows: one for each material.
    let cost = model.cost().cost_text().replace(", ", ",\n");
    let cost: Vec<(String, char)> = cost.lines().map(|part| (part.to_string(), look.key('B'))).collect();
    rows.extend(cost);
    let rows = wrapped(&frame, rect.w - 2 * pad, NORMAL, &rows);
    p.canvas.rows(left, top + p.px(56), NORMAL, rows);
}

pub(crate) fn pilot_tile(p: &mut Painter, rect: Rect, pilot: Pilot) {
    let hired = p.session.campaign.is_hired(pilot);
    let problem = problem(&pilot_menu(&p.session.campaign, pilot).1);
    let look = if problem.is_some() { Look::Grey } else { Look::Normal };
    let skill = pilot.skill();
    let mut tip: Tip = vec![
        (format!("Trait {skill}: {}.", skill.effect()), 'w'),
        ("Click, then select the pilot who leaves. The mech stays.".to_string(), 'T'),
    ];
    tip.extend(problem.map(|why| (why, 'C')));
    p.tile(Tile::Pilot(pilot), rect, look, tip);

    let (left, top) = (rect.x + p.px(PAD), rect.y + p.px(PAD));
    p.canvas.text(left, top, TITLE, look.key('w'), pilot.name());
    if hired {
        let x = rect.x + rect.w - p.px(PAD) - p.canvas.text_w("HIRED", TITLE);
        p.canvas.text(x, top, TITLE, 's', "HIRED");
    }
    p.canvas.text(left, top + p.px(28), NORMAL, look.key('w'), format!("Trait: {skill}"));
    p.canvas.text(left, top + p.px(46), NORMAL, look.key('B'), pilot.cost().cost_text());
}
