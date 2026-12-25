//! The ship screen and the result screen as rows of text. All data and reasons come from `Campaign`.

use crate::panel::{Click, Line, Style};
use crate::rows::{TextArea, cut_rows, wrap_lines};
use crate::session::{Choice, Session};
use brassblight_core::campaign::{ExpeditionReport, FIT_COST};
use brassblight_core::gear::{SLOTS, ship_upgrade_keys, upgrade_keys};
use brassblight_core::market::trait_key;
use brassblight_core::{Campaign, Game, Outcome, Planet, ShipAction, ShipActionInfo, Upgrade};

/// How many of the last events the result screen shows.
const RESULT_EVENTS: usize = 14;

fn names(list: &[String]) -> String {
    if list.is_empty() { "none".to_string() } else { list.join(", ") }
}

/// The result of an expedition: the outcome with its reason, the pilots, then one line for each unit. `cut_rows`
/// removes these lines last.
fn report_lines(r: &ExpeditionReport) -> Vec<Line> {
    let style = if r.outcome == Outcome::Victory { Style::Good } else { Style::Bad };
    let outcome = r.outcome.to_string().to_uppercase();
    let mut out = vec![
        Line::new(format!("Expedition {}: {outcome} in round {}: {}", r.expedition, r.round, r.reason()), style),
        Line::new(
            format!(
                "Planet: {}.   Pay: {}.   Back on the ship: {}.   Lost: {}.   New recruits: {}.",
                r.planet.name(),
                r.pay.cost_text(),
                names(&r.back()),
                names(&r.lost),
                names(&r.recruits)
            ),
            Style::Normal,
        ),
    ];
    out.extend(r.units.iter().map(|u| Line::new(format!("  {u}"), Style::Normal)));
    out.into_iter().map(Line::kept).collect()
}

/// One action: `[click] analyse minerals   1 mineral   Analyse minerals. ...`. An action that is not legal
/// is grey, and its reason is at the end of the same row, or on the next row when the row has no space for it.
pub(crate) fn action_lines(hint: &str, action: &str, cost: &str, text: &str, click: Click) -> Vec<Line> {
    let line = |hint: &str| format!("{hint:<8}{action:<24}{cost:<28}{text}");
    if let Click::Locked { why, .. } = &click {
        let one = format!("{}   Not legal: {why}.", line("  -"));
        if one.chars().count() <= TextArea::full().cols() {
            return vec![Line { click: Some(click), ..Line::new(one, Style::Dim) }];
        }
        let why = format!("{:<8}Not legal: {why}.", "");
        return vec![
            Line { click: Some(click.clone()), ..Line::new(line("  -"), Style::Dim) },
            Line { click: Some(click), ..Line::new(why, Style::Dim) },
        ];
    }
    vec![Line { click: Some(click), ..Line::new(line(hint), Style::Normal) }]
}

/// The click on an entry of the action list: do it, or show why it is not legal.
fn click_for(info: &ShipActionInfo) -> Click {
    match (&info.locked, ShipAction::parse(&info.action)) {
        (None, Ok(action)) => Click::Ship(action),
        (why, _) => Click::Locked { action: info.action.clone(), why: why.clone().unwrap_or_default() },
    }
}

/// The click for one ship action: do it, or show why it is not legal.
pub(crate) fn click_on(campaign: &Campaign, action: ShipAction) -> Click {
    match campaign.ship_action_problem(action) {
        None => Click::Ship(action),
        Some(why) => Click::Locked { action: action.to_string(), why },
    }
}

/// The `fit` entries of one upgrade: one for each mech, or one entry for all mechs before the research.
fn fit_infos(infos: &[ShipActionInfo], upgrade: Upgrade) -> Vec<&ShipActionInfo> {
    let start = format!("fit {upgrade} ");
    infos.iter().filter(|i| i.action.starts_with(&start)).collect()
}

/// The line of one upgrade in the FIT list and, when it is selected, one line for each mech.
fn fit_lines(infos: &[ShipActionInfo], upgrade: Upgrade, selected: bool) -> Vec<Line> {
    let fits = fit_infos(infos, upgrade);
    let action = format!("fit {upgrade}");
    let text = format!("For one mech: {}.", upgrade.effect());
    let click = if fits.iter().any(|i| i.locked.is_none()) {
        Click::Select(Choice::Fit(upgrade))
    } else {
        // One entry has all the reasons; the same reason shows once.
        let mut why: Vec<&str> = fits.iter().filter_map(|i| i.locked.as_deref()).collect();
        why.dedup();
        Click::Locked { action: action.clone(), why: why.join("; ") }
    };
    let mut out = action_lines("[click]", &action, &FIT_COST.cost_text(), &text, click);
    if selected {
        out[0].style = Style::Accent;
        for info in fits {
            out.extend(action_lines("  [mech]", &format!("  {}", info.action), &info.cost, &info.description, click_for(info)));
        }
    }
    out
}

/// The roster with a heading. With a selection, a click on a mech does the action, as the line of this
/// mech below the selected line does.
pub(crate) fn roster_lines(session: &Session) -> Vec<Line> {
    let campaign = &session.campaign;
    let mut out = vec![Line::new("ROSTER (the values at the start of the next expedition)", Style::Heading)];
    for (id, m) in (1..).zip(campaign.roster()) {
        let s = Game::squad_stats(m);
        let text = format!(
            "[{id}] {:<12} {:<8} trait: {:<9} max HP {:<3} damage {:<2} range {:<2} speed {:<2} free slots: {} of {SLOTS}   \
             upgrades: {}",
            m.name,
            m.model.key(),
            trait_key(m.skill),
            s.max_hp,
            s.damage,
            s.range,
            s.speed,
            SLOTS.saturating_sub(m.upgrades.len()),
            upgrade_keys(&m.upgrades)
        );
        let click = session.selected.map(|choice| click_on(campaign, choice.action(id)));
        out.push(Line { click, ..Line::new(text, Style::Normal) });
    }
    out
}

/// One row for each planet: `[click] select fumefen   Fume Fen, easy   open   apex Sporemaw: ...`. A click
/// selects the planet, or shows why it is not legal.
fn planet_lines(campaign: &Campaign) -> Vec<Line> {
    let row = |p: Planet| {
        let action = ShipAction::Select(p);
        let click = click_on(campaign, action);
        let hint = if matches!(click, Click::Ship(_)) { "[click]" } else { "  -" };
        let (state, style) = if p == campaign.planet() {
            ("SELECTED", Style::Accent)
        } else if campaign.planet_lock(p).is_some() {
            ("LOCKED", Style::Dim)
        } else {
            ("open", Style::Normal)
        };
        let text = format!(
            "{hint:<8}{:<24}{:<18}{state:<10}apex {}: {}   VICTORY: {}",
            action.to_string(),
            format!("{}, {}", p.name(), p.level().name()),
            p.apex().name,
            p.apex().describe(),
            p.rewards_text()
        );
        Line { click: Some(click), ..Line::new(text, style) }
    };
    Planet::ALL.into_iter().map(row).collect()
}

/// The line of `launch`.
pub(crate) fn launch_lines(infos: &[ShipActionInfo]) -> Vec<Line> {
    let launch = infos.iter().filter(|i| i.action == ShipAction::Launch.to_string());
    launch.flat_map(|i| action_lines("[key L]", &i.action, &i.cost, &i.description, click_for(i))).collect()
}

fn ship_lines(session: &Session) -> Vec<Line> {
    let campaign = &session.campaign;
    let infos = campaign.ship_actions();
    let mut out = vec![Line::new(
        format!("BRASSBLIGHT   seed {}   THE SHIP   expeditions finished: {}", session.seed, campaign.reports().len()),
        Style::Title,
    )];
    out.push(Line::new("LAST EXPEDITION", Style::Heading));
    match campaign.reports().last() {
        Some(report) => out.extend(report_lines(report)),
        None => out.push(Line::new("None.", Style::Dim)),
    }
    let upgrades = ship_upgrade_keys(campaign.ship_upgrades());
    out.push(Line::new(format!("STOCK: {}   SHIP UPGRADES: {upgrades}", campaign.stock()), Style::Accent));
    out.extend(roster_lines(session));
    out.push(Line::new("PLANETS (the planet of the next launch; P selects the next open planet)", Style::Heading));
    out.extend(planet_lines(campaign));

    let plain = |verb: &str| -> Vec<Line> {
        infos
            .iter()
            .filter(|i| i.action.starts_with(verb))
            .flat_map(|i| action_lines("[click]", &i.action, &i.cost, &i.description, click_for(i)))
            .collect()
    };
    out.push(Line::new("ANALYSE (action, cost, effect)", Style::Heading));
    out.extend(plain("analyse "));
    out.push(Line::new("RESEARCH", Style::Heading));
    out.extend(plain("research "));
    out.push(Line::new("FIT (click the upgrade, then the mech; Esc cancels the selection)", Style::Heading));
    for u in Upgrade::ALL {
        out.extend(fit_lines(&infos, u, session.selected == Some(Choice::Fit(u))));
    }
    out.push(Line::new("MARKET AND LAUNCH", Style::Heading));
    let text = "Open the black market: new mechs and new pilots.";
    out.extend(action_lines("[key M]", "market", "nothing", text, Click::Market));
    out.extend(launch_lines(&infos));
    out
}

/// `lines`, cut so that the message always fits below them.
pub(crate) fn with_message(lines: &[Line], session: &Session, area: &TextArea) -> Vec<Line> {
    let message = wrap_lines(&[Line::new(format!("> {}", session.message), Style::Accent)], area.cols());
    let mut rows = wrap_lines(lines, area.cols());
    cut_rows(&mut rows, area.max_rows().saturating_sub(message.len()));
    rows.extend(message);
    rows
}

/// The rows of the ship screen.
pub fn ship_rows(session: &Session, area: &TextArea) -> Vec<Line> {
    with_message(&ship_lines(session), session, area)
}

/// The rows of the result screen after the end of an expedition.
pub fn result_rows(session: &Session, area: &TextArea) -> Vec<Line> {
    let campaign = &session.campaign;
    let mut lines = vec![Line::new(format!("BRASSBLIGHT   seed {}   THE EXPEDITION IS OVER", session.seed), Style::Title)];
    lines.extend(campaign.reports().last().map(report_lines).unwrap_or_default());
    lines.push(Line::new(format!("Stock of the ship: {}", campaign.stock()), Style::Accent));
    lines.push(Line::new("LAST EVENTS", Style::Heading));
    let events = campaign.events();
    for e in &events[events.len().saturating_sub(RESULT_EVENTS)..] {
        lines.push(Line::new(format!("{} {}", e.tag(), e.text), Style::Dim));
    }
    lines.push(Line::new("Press a key or click to open the ship screen.", Style::Heading).kept());
    with_message(&lines, session, area)
}
