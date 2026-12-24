//! The ship screen and the result screen as rows of text. All data and reasons come from `Campaign`.

use crate::panel::{Click, Line, Style};
use crate::rows::{TextArea, cut_rows, wrap_lines};
use crate::session::Session;
use brassblight_core::campaign::{ExpeditionReport, FIT_COST};
use brassblight_core::gear::{SLOTS, upgrade_keys};
use brassblight_core::{Game, Outcome, ShipAction, ShipActionInfo, Upgrade};

/// How many of the last events the result screen shows.
const RESULT_EVENTS: usize = 14;

fn names(list: &[String]) -> String {
    if list.is_empty() { "none".to_string() } else { list.join(", ") }
}

/// The result of an expedition: the outcome with its reason, then the pilots.
fn report_lines(r: &ExpeditionReport) -> Vec<Line> {
    let style = if r.outcome == Outcome::Victory { Style::Good } else { Style::Bad };
    let outcome = r.outcome.to_string().to_uppercase();
    vec![
        Line::new(format!("Expedition {}: {outcome} in round {}: {}", r.expedition, r.round, r.reason()), style),
        Line::new(
            format!(
                "Back on the ship: {}.   Lost: {}.   New recruits: {}.",
                names(&r.extracted),
                names(&r.lost),
                names(&r.recruits)
            ),
            Style::Normal,
        ),
    ]
}

/// One action: `[click] analyse minerals   1 mineral   Analyse minerals. ...`. An action that is not legal
/// is grey, and the next line gives the reason.
fn action_lines(hint: &str, action: &str, cost: &str, text: &str, click: Click) -> Vec<Line> {
    let line = |hint: &str| format!("{hint:<8}{action:<24}{cost:<28}{text}");
    if let Click::Locked { why, .. } = &click {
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
        Click::SelectUpgrade(upgrade)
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
    out.push(Line::new("STOCK", Style::Heading));
    out.push(Line::new(campaign.stock().to_string(), Style::Accent));

    out.push(Line::new("ROSTER (the values at the start of the next expedition)", Style::Heading));
    for (i, m) in campaign.roster().iter().enumerate() {
        let id = i as u32 + 1;
        let s = Game::squad_stats(i, &m.upgrades);
        let text = format!(
            "[{id}] {:<12} max HP {:<4} damage {:<3} range {:<3} speed {:<4} free slots: {} of {SLOTS}   upgrades: {}",
            m.name,
            s.max_hp,
            s.damage,
            s.range,
            s.speed,
            SLOTS.saturating_sub(m.upgrades.len()),
            upgrade_keys(&m.upgrades)
        );
        // With a selected upgrade, a click on the mech fits it, as the line in the FIT list does.
        let fit = session.selected.map(|u| ShipAction::Fit(u, id).to_string());
        let click = infos.iter().find(|info| Some(&info.action) == fit.as_ref()).map(click_for);
        out.push(Line { click, ..Line::new(text, Style::Normal) });
    }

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
        out.extend(fit_lines(&infos, u, session.selected == Some(u)));
    }
    out.push(Line::new("LAUNCH", Style::Heading));
    for i in infos.iter().filter(|i| i.action == ShipAction::Launch.to_string()) {
        out.extend(action_lines("[key L]", &i.action, &i.cost, &i.description, click_for(i)));
    }
    out
}

/// `lines`, cut so that the message always fits below them.
fn with_message(lines: &[Line], session: &Session, area: &TextArea) -> Vec<Line> {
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
        let round = if e.round == 0 { "ship".to_string() } else { e.round.to_string() };
        lines.push(Line::new(format!("[{round}] {}", e.text), Style::Dim));
    }
    lines.push(Line::new("Press a key or click to open the ship screen.", Style::Heading));
    with_message(&lines, session, area)
}
