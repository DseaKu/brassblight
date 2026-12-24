//! The market view of the ship as rows of text: the stock, the roster, the mech models and the pilots.
//! All values, costs and reasons come from `brassblight-core`.

use crate::panel::{Click, Line, Style};
use crate::rows::TextArea;
use crate::session::{Choice, Session};
use crate::ship::{action_lines, click_on, launch_lines, roster_lines, with_message};
use brassblight_core::gear::upgrade_keys;
use brassblight_core::{Model, Pilot, ShipActionInfo};

/// The line of one mech model or pilot and, when it is selected, one line for each mech.
fn choice_lines(session: &Session, infos: &[ShipActionInfo], choice: Choice, text: &str) -> Vec<Line> {
    let campaign = &session.campaign;
    let entry = infos.iter().find(|i| i.action.starts_with(&format!("{choice} ")));
    let click = match entry.and_then(|i| i.locked.clone()) {
        Some(why) => Click::Locked { action: choice.to_string(), why },
        None => Click::Select(choice),
    };
    let cost = choice.action(1).cost().cost_text();
    let mut out = action_lines("[click]", &choice.to_string(), &cost, text, click);
    if session.selected == Some(choice) {
        out[0].style = Style::Accent;
        for (id, m) in (1..).zip(campaign.roster()) {
            let action = choice.action(id);
            let text = format!("{} [{id}] in the mech {}, upgrades: {}", m.name, m.model, upgrade_keys(&m.upgrades));
            out.extend(action_lines("  [mech]", &format!("  {action}"), &cost, &text, click_on(campaign, action)));
        }
    }
    out
}

fn market_lines(session: &Session) -> Vec<Line> {
    let campaign = &session.campaign;
    let infos = campaign.ship_actions();
    let mut out = vec![Line::new(format!("BRASSBLIGHT   seed {}   THE BLACK MARKET", session.seed), Style::Title)];
    out.push(Line::new("STOCK", Style::Heading));
    out.push(Line::new(campaign.stock().to_string(), Style::Accent));
    out.extend(roster_lines(session));

    let heading = "MECHS (click the model, then the mech that it replaces; the upgrades stay; Esc cancels the selection)";
    out.push(Line::new(heading, Style::Heading));
    for m in Model::ALL {
        out.extend(choice_lines(session, &infos, Choice::Buy(m), &m.describe()));
    }
    let heading = "PILOTS (click the pilot, then the mech; the old pilot leaves the crew; one time in a campaign)";
    out.push(Line::new(heading, Style::Heading));
    for p in Pilot::ALL {
        let hired = if campaign.is_hired(p) { "   HIRED" } else { "" };
        let text = format!("{}, trait {}: {}{hired}", p.name(), p.skill(), p.skill().effect());
        out.extend(choice_lines(session, &infos, Choice::Hire(p), &text));
    }
    out.push(Line::new("SHIP AND LAUNCH", Style::Heading));
    out.extend(action_lines("[key M]", "ship", "nothing", "Close the market and show the ship screen.", Click::Market));
    out.extend(launch_lines(&infos));
    out
}

/// The rows of the market view.
pub fn market_rows(session: &Session, area: &TextArea) -> Vec<Line> {
    with_message(&market_lines(session), session, area)
}
