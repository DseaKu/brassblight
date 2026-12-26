//! The ship screen with its tiles and radial menus, and the result view. The tiles of the market are in `market`. All
//! data, costs and reasons come from `Campaign`; the places come from `areas`.

use crate::areas::{self, Areas, Tile};
use crate::hud::{Button, Hud, PanelView, Widget, button, mouse_on, panel_box, shorten};
use crate::layout::{Rect, TILE};
use crate::market;
use crate::paint::{Canvas, LARGE, NORMAL, Paint, SMALL, cols, wrapped};
use crate::radial::{Entry, EntryAction, Menu};
use crate::session::{Panel, Screen, Session, System};
use crate::view::{CACHE_SPRITE, POD_SPRITE, TRAP_SPRITE, WRECK_SPRITE, squad_sprite};
use brassblight_core::campaign::Analysis;
use brassblight_core::gear::{SLOTS, ship_upgrade_keys, upgrade_keys};
use brassblight_core::market::{deck_text, trait_key};
use brassblight_core::{Campaign, ExpeditionReport, Fate, Game, Outcome, Planet, ShipAction, ShipUpgrade, Upgrade};

/// The font size of the name on a tile, in points.
pub(crate) const TITLE: f32 = 15.0;
/// The space between the border of a tile and its content, in points.
pub(crate) const PAD: i32 = 10;
/// The most rows of the message area.
pub const MESSAGE_ROWS: usize = 2;

pub(crate) type Tip = Vec<(String, char)>;

/// How a tile looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Look {
    Normal,
    /// The selected planet.
    Selected,
    /// Not available now.
    Grey,
}

impl Look {
    /// The palette key of a text that has the key `key` on a normal tile.
    pub(crate) fn key(self, key: char) -> char {
        if self == Look::Grey { 's' } else { key }
    }
}

/// `Not now: <reason>.`, the words for each action that is not legal.
pub fn not_now(why: &str) -> String {
    format!("Not now: {why}.")
}

/// The effect of an upgrade without the command of the text mode.
fn effect(upgrade: Upgrade) -> String {
    upgrade.effect().replace("'play leap <q> <r>', ", "")
}

fn plural(n: usize, word: &str) -> String {
    format!("{n} {word}{}", if n == 1 { "" } else { "s" })
}

fn names(list: &[String]) -> String {
    if list.is_empty() { "none".to_string() } else { list.join(", ") }
}

/// The entry of a radial menu for a ship action. The cost and the reason come from the campaign.
pub(crate) fn entry(campaign: &Campaign, action: ShipAction, label: String, detail: String) -> Entry {
    Entry {
        label,
        cost: action.cost().cost_text(),
        action: EntryAction::Ship(action),
        detail,
        warning: None,
        locked: campaign.ship_action_problem(action),
    }
}

/// The radial menu of a tile. `None` for a tile without a menu, and in an expedition.
pub fn tile_menu(campaign: &Campaign, tile: Tile) -> Option<Menu> {
    if campaign.expedition().is_some() {
        return None;
    }
    let (title, entries) = match tile {
        Tile::Mech(id) => {
            let m = campaign.roster().get((id as usize).checked_sub(1)?)?;
            let used = m.upgrades.len();
            let fit = |u: Upgrade| {
                let text = format!("The mech of {} [{id}] gets {} (slots used: {used}/{SLOTS}).", m.name, effect(u));
                entry(campaign, ShipAction::Fit(u, id), format!("Fit {u}"), text)
            };
            (format!("{} [{id}]", m.name), Upgrade::ALL.into_iter().map(fit).collect())
        }
        Tile::Analysis => {
            let analyse = |a: Analysis| {
                let text = format!("Unlocks the research: {}.", a.unlocked_keys().join(", "));
                entry(campaign, ShipAction::Analyse(a), format!("Analyse {a}"), text)
            };
            ("Analysis".to_string(), Analysis::ALL.into_iter().map(analyse).collect())
        }
        Tile::Research => {
            let mech = Upgrade::ALL.into_iter().map(|u| {
                let text = format!("For one mech: {}. After the research, a click on a mech fits it.", effect(u));
                entry(campaign, ShipAction::Research(u), format!("Research {u}"), text)
            });
            let ship = ShipUpgrade::ALL.into_iter().map(|u| {
                let text = format!("For the ship: {}. It works at once and uses no slot.", u.effect());
                entry(campaign, ShipAction::ResearchShip(u), format!("Research {u}"), text)
            });
            ("Research".to_string(), mech.chain(ship).collect())
        }
        Tile::Model(model) => market::model_menu(campaign, model),
        Tile::Pilot(pilot) => market::pilot_menu(campaign, pilot),
        Tile::Market | Tile::LastExpedition | Tile::Planet(_) | Tile::Launch | Tile::Back => return None,
    };
    Some(Menu { title: Some(title), entries, reason: None, note: None })
}

/// The places of the current screen. The result view is above the ship. `None` in an expedition.
pub fn areas_of(session: &Session) -> Option<Areas> {
    let (f, log_open) = (session.ui_frame(), session.panel == Some(Panel::Log));
    match session.screen() {
        Screen::Expedition => None,
        Screen::Market => Some(areas::market(&f, log_open)),
        Screen::Ship | Screen::Result => Some(areas::ship(&f, log_open)),
    }
}

/// Paints the tiles and collects their click areas.
pub(crate) struct Painter<'a> {
    pub session: &'a Session,
    pub canvas: Canvas,
    parts: Vec<(&'static str, Rect)>,
    widgets: Vec<Widget>,
}

impl Painter<'_> {
    fn new(session: &Session) -> Painter<'_> {
        Painter { session, canvas: Canvas::new(session.ui_frame()), parts: Vec::new(), widgets: Vec::new() }
    }

    pub(crate) fn px(&self, points: i32) -> i32 {
        self.canvas.frame.px(points)
    }

    /// True for a button under the mouse. An open menu and the result view take the mouse first.
    fn hot(&self, rect: &Rect) -> bool {
        let s = self.session;
        let covered = s.tile_menu.is_some() || s.system != System::Closed || s.help || s.screen() == Screen::Result;
        !covered && mouse_on(s, rect)
    }

    fn widget(&mut self, rect: Rect, button: Button, tip: Tip) {
        self.widgets.push(Widget { rect, button, tip });
    }

    /// The background, the border and the click area of a tile.
    pub(crate) fn tile(&mut self, tile: Tile, rect: Rect, look: Look, tip: Tip) {
        self.parts.push(("tile", rect));
        let marked = self.hot(&rect) || self.session.tile_menu == Some(tile);
        self.canvas.fill(rect, if look == Look::Grey { 'k' } else { 'd' }, 1.0);
        let (key, width) = match look {
            _ if marked => ('w', 2),
            Look::Selected => ('B', 3),
            Look::Normal => ('b', 1),
            Look::Grey => ('i', 1),
        };
        self.canvas.border(rect, key, width);
        self.widget(rect, Button::Tile(tile), tip);
    }

    /// A sprite of about `size` points at `(x, y)`: a whole number of screen pixels for each sprite pixel. Returns the
    /// left border of the text next to it.
    pub(crate) fn icon(&mut self, x: i32, y: i32, size: i32, id: &'static str) -> i32 {
        let space = self.px(size);
        let real = (space / TILE).max(1) * TILE;
        self.canvas.sprite(Rect { x: x + (space - real) / 2, y: y + (space - real) / 2, w: real, h: real }, id);
        x + space + self.px(PAD)
    }

    fn mech(&mut self, rect: Rect, id: u32) {
        let m = &self.session.campaign.roster()[id as usize - 1];
        let s = Game::squad_stats(m);
        let mut tip = vec![(format!("Click to fit an upgrade on the mech of {}.", m.name), 'w')];
        tip.push(match m.skill {
            Some(skill) => (format!("Trait {skill}: {}.", skill.effect()), 'T'),
            None => ("No trait. The pilots of the black market have one.".to_string(), 's'),
        });
        tip.extend(m.upgrades.iter().map(|u| (format!("{u}: {}.", effect(*u)), 'G')));
        tip.push((format!("Deck: {}.", deck_text(&Game::squad_deck(m))), 's'));
        self.tile(Tile::Mech(id), rect, Look::Normal, tip);

        let pad = self.px(PAD);
        let (left, top) = (rect.x + pad, rect.y + pad);
        let x = self.icon(left, top, 80, squad_sprite(Some(m.model.key()), id));
        self.canvas.text(x, top + self.px(8), TITLE, 'w', format!("{} [{id}]", m.name));
        self.canvas.text(x, top + self.px(32), NORMAL, 'w', format!("Mech: {}", m.model));
        self.canvas.text(x, top + self.px(51), NORMAL, 'w', format!("Trait: {}", trait_key(m.skill)));
        let (y, half) = (top + self.px(88), (rect.w - 2 * pad) / 2);
        for (i, (name, value)) in
            [("HP", s.max_hp), ("Damage", s.damage), ("Range", s.range), ("Speed", s.speed)].into_iter().enumerate()
        {
            let (column, row) = (i as i32 % 2, i as i32 / 2);
            self.canvas.text(left + half * column, y + self.px(17) * row, NORMAL, 'B', format!("{name} {value}"));
        }
        let (gap, h) = (self.px(8), self.px(40));
        let w = (rect.w - 2 * pad - gap * (SLOTS as i32 - 1)) / SLOTS as i32;
        for i in 0..SLOTS {
            let slot = Rect { x: left + (w + gap) * i as i32, y: y + self.px(40), w, h };
            let upgrade = m.upgrades.get(i);
            self.canvas.fill(slot, 'k', 1.0);
            self.canvas.border(slot, if upgrade.is_some() { 'G' } else { 'i' }, 1);
            self.canvas.centered(slot, slot.y + self.px(4), SMALL, 's', &format!("Slot {}", i + 1));
            let (text, key) = upgrade.map_or(("free", 's'), |u| (u.key(), 'G'));
            self.canvas.centered(slot, slot.y + self.px(19), LARGE, key, text);
        }
    }

    /// A station: its sign (the sprite and the name) and two short rows.
    fn station(&mut self, tile: Tile, rect: Rect, look: Look, sign: (&'static str, &str), rows: [String; 2], tip: Tip) {
        let (sprite, name) = sign;
        self.tile(tile, rect, look, tip);
        let pad = self.px(PAD);
        let x = self.icon(rect.x + pad, rect.y + pad, 32, sprite);
        self.canvas.text(x, rect.y + pad + self.px(7), LARGE, look.key('w'), name);
        for (i, row) in rows.into_iter().enumerate() {
            let y = rect.y + pad + self.px(42) + self.px(18) * i as i32;
            self.canvas.text(rect.x + pad, y, NORMAL, look.key('B'), row);
        }
    }

    /// The station `Analysis` or `Research`: how many entries of its menu are legal now.
    fn work_station(&mut self, tile: Tile, rect: Rect, sprite: &'static str, name: &str, tip: &str) {
        let entries = tile_menu(&self.session.campaign, tile).map(|m| m.entries).unwrap_or_default();
        let legal = entries.iter().filter(|e| e.locked.is_none()).count();
        let rows = ["Click for the list".to_string(), format!("Possible now: {legal} of {}", entries.len())];
        self.station(tile, rect, Look::Normal, (sprite, name), rows, vec![(tip.to_string(), 'w')]);
    }

    fn last_expedition(&mut self, rect: Rect) {
        let (look, rows, tip) = match self.session.campaign.reports().last() {
            Some(r) => {
                let rows = [format!("{}: {}", r.expedition, outcome_text(r)), format!("{}, round {}", r.planet.name(), r.round)];
                (Look::Normal, rows, "Click to see the result of the last expedition again.")
            }
            None => (Look::Grey, ["None yet".to_string(), String::new()], "The result shows here after the first expedition."),
        };
        let sign = (WRECK_SPRITE, "Last expedition");
        self.station(Tile::LastExpedition, rect, look, sign, rows, vec![(tip.to_string(), 'w')]);
    }

    fn planet(&mut self, rect: Rect, planet: Planet) {
        let campaign = &self.session.campaign;
        let lock = campaign.planet_lock(planet);
        let (state, look, key) = match &lock {
            _ if planet == campaign.planet() => ("SELECTED", Look::Selected, 'B'),
            Some(_) => ("LOCKED", Look::Grey, 's'),
            None => ("open", Look::Normal, 'T'),
        };
        let apex = planet.apex();
        let mut tip = vec![
            (format!("{}: {}.", apex.name, apex.describe()), 'w'),
            (format!("A VICTORY gives {}.", planet.rewards_text()), 'B'),
        ];
        tip.push(match lock {
            Some(why) => (not_now(&why), 'C'),
            None if look == Look::Selected => ("The next expedition goes to this planet.".to_string(), 'T'),
            None => ("Click to select this planet for the next expedition.".to_string(), 'T'),
        });
        self.tile(Tile::Planet(planet), rect, look, tip);
        let (pad, top) = (self.px(PAD), rect.y + self.px(PAD));
        let x = self.icon(rect.x + pad, top, 128, apex_sprite(planet));
        self.canvas.text(x, top + self.px(12), TITLE, look.key('w'), planet.name());
        self.canvas.text(x, top + self.px(38), NORMAL, look.key('w'), format!("Level: {}", planet.level().name()));
        self.canvas.text(x, top + self.px(58), NORMAL, look.key('w'), format!("Apex: {}", apex.name));
        self.canvas.text(x, top + self.px(88), TITLE, key, state);
    }

    /// A large button at the bottom.
    fn large_button(&mut self, tile: Tile, rect: Rect, label: &str, tip: Tip) {
        self.parts.push(("large button", rect));
        let hot = self.hot(&rect);
        self.canvas.fill(rect, if hot { 'h' } else { 't' }, 1.0);
        self.canvas.border(rect, if hot { 'w' } else { 'B' }, 2);
        let y = rect.y + (rect.h - self.canvas.row_h(TITLE)) / 2;
        self.canvas.centered(rect, y, TITLE, 'w', label);
        self.widget(rect, Button::Tile(tile), tip);
    }

    /// The stock, the ship upgrades, the finished expeditions, and the buttons `Log`, `Help` and `Menu`.
    fn top_bar(&mut self, areas: &Areas) {
        let (campaign, bar) = (&self.session.campaign, areas.top_bar);
        self.parts.push(("top bar", bar));
        self.canvas.fill(bar, 'k', 1.0);
        let stock = campaign.stock();
        let upgrades = campaign.ship_upgrades();
        let mut upgrade_tip: Tip = upgrades.iter().map(|u| (format!("{u}: {}.", u.effect()), 'w')).collect();
        if upgrade_tip.is_empty() {
            upgrade_tip.push(("The ship has no upgrade. The station Research has them.".to_string(), 'w'));
        }
        let stock_tip = || vec![("The stock of the ship. The squad brings more from the planets.".to_string(), 'w')];
        let y = (bar.h - self.canvas.row_h(LARGE)) / 2;
        let mut x = self.px(12);
        for (name, text, key, tip) in [
            ("minerals", format!("Minerals {}", stock.minerals), 'H', stock_tip()),
            ("bio material", format!("Bio material {}", stock.bio), 'G', stock_tip()),
            ("apex parts", format!("Apex parts {}", stock.apex_parts), 'P', stock_tip()),
            ("ship upgrades", format!("Ship upgrades: {}", ship_upgrade_keys(upgrades)), 'w', upgrade_tip),
            ("expeditions", format!("Expeditions finished: {}", campaign.reports().len()), 'w', Vec::new()),
        ] {
            let w = self.canvas.text_w(&text, LARGE);
            self.canvas.text(x, y, LARGE, key, text);
            self.widget(Rect { x, w, ..bar }, Button::Info(name), tip);
            x += w + self.px(26);
        }
        let log = self.session.panel == Some(Panel::Log);
        let system = self.session.system != System::Closed;
        for (rect, label, what, active, tip) in [
            (areas.log_button, "Log", Button::Log, log, "All events of this campaign"),
            (areas.help_button, "Help", Button::Help, false, "The rules and the mouse control"),
            (areas.menu_button, "Menu", Button::Menu, system, "Restart the campaign"),
        ] {
            let hot = self.hot(&rect);
            button(&mut self.canvas, rect, label, hot, active);
            self.widget(rect, what, vec![(tip.to_string(), 'w')]);
        }
    }

    /// The result of the last input. The tooltip has the full text when it is too long.
    fn message(&mut self, rect: Rect) {
        self.parts.push(("message", rect));
        self.canvas.boxed(rect, 'i');
        let (f, pad) = (self.canvas.frame, self.px(PAD));
        let w = rect.w - 2 * pad;
        let mut rows = wrapped(&f, w, NORMAL, &[(self.session.message.clone(), 'B')]);
        let mut tip = Vec::new();
        if rows.len() > MESSAGE_ROWS {
            tip.push((self.session.message.clone(), 'w'));
            shorten(&mut rows, MESSAGE_ROWS, cols(&f, w, NORMAL));
        }
        let h = self.canvas.row_h(NORMAL) * rows.len() as i32;
        self.canvas.rows(rect.x + pad, rect.y + (rect.h - h) / 2, NORMAL, rows);
        self.widget(rect, Button::Info("message"), tip);
    }

    /// The whole ship screen or the market.
    fn screen(&mut self, areas: &Areas) -> Option<PanelView> {
        let campaign = &self.session.campaign;
        self.top_bar(areas);
        for (name, rect) in &areas.headings {
            self.parts.push(("heading", *rect));
            self.canvas.text(rect.x, rect.y + self.px(1), LARGE, 'T', *name);
        }
        for (tile, rect) in areas.tiles.clone() {
            match tile {
                Tile::Mech(id) => self.mech(rect, id),
                Tile::Analysis => {
                    let tip = "Analyse a material. This unlocks research.";
                    self.work_station(tile, rect, POD_SPRITE, "Analysis", tip);
                }
                Tile::Research => {
                    let tip = "Research upgrades for the mechs and for the ship.";
                    self.work_station(tile, rect, TRAP_SPRITE, "Research", tip);
                }
                Tile::Market => market::station(self, rect),
                Tile::LastExpedition => self.last_expedition(rect),
                Tile::Planet(planet) => self.planet(rect, planet),
                Tile::Model(model) => market::model_tile(self, rect, model),
                Tile::Pilot(pilot) => market::pilot_tile(self, rect, pilot),
                Tile::Launch => {
                    let planet = campaign.planet();
                    let text = format!(
                        "Start expedition {} on {} with these 3 mechs. Apex: {}.",
                        campaign.reports().len() + 1,
                        planet.name(),
                        planet.apex().name
                    );
                    self.large_button(tile, rect, &format!("Launch to {}", planet.name()), vec![(text, 'w')]);
                }
                Tile::Back => {
                    let tip = vec![("Close the market.".to_string(), 'w')];
                    self.large_button(tile, rect, "Back to the ship", tip);
                }
            }
        }
        self.message(areas.message);
        let log = areas.log?;
        self.parts.push(("panel", log));
        Some(panel_box(&mut self.canvas, self.session, Panel::Log, log))
    }

    /// The station `Black market`.
    pub(crate) fn market_station(&mut self, rect: Rect, rows: [String; 2]) {
        let tip = vec![("Click to buy new mechs and to hire new pilots.".to_string(), 'w')];
        self.station(Tile::Market, rect, Look::Normal, (CACHE_SPRITE, "Black market"), rows, tip);
    }

    fn result(&mut self, r: &ExpeditionReport) {
        let f = self.canvas.frame;
        let texts = wrapped(&f, areas::result_text_w(&f), NORMAL, &result_texts(r));
        let title_h = self.px(30);
        let places = areas::result(&f, title_h + self.canvas.row_h(NORMAL) * texts.len() as i32);
        self.parts.push(("result", places.rect));
        let good = r.outcome == Outcome::Victory;
        self.canvas.fill(places.rect, 'k', 1.0);
        self.canvas.border(places.rect, if good { 'G' } else { 'C' }, 2);
        let title = format!("Expedition {}: {}", r.expedition, outcome_text(r));
        self.canvas.centered(places.text, places.text.y, 20.0, if good { 'G' } else { 'C' }, &title);
        self.canvas.rows(places.text.x, places.text.y + title_h, NORMAL, texts);
        for (u, rect) in r.units.iter().zip(places.units) {
            self.canvas.fill(rect, 'd', 1.0);
            self.canvas.border(rect, if u.fate.is_back() { 'G' } else { 'r' }, 1);
            let sprite = match u.fate {
                Fate::Turned => "turned_pilot",
                _ => self.session.squad_sprites[(u.id as usize).clamp(1, 3) - 1],
            };
            let pad = self.px(6);
            let x = self.icon(rect.x + pad, rect.y + pad, 48, sprite);
            let key = if u.fate.is_back() { 'w' } else { 'C' };
            self.canvas.text(x, rect.y + self.px(9), TITLE, key, format!("{} [{}]: {} in round {}", u.name, u.id, u.fate, u.round));
            let values = format!(
                "Damage taken {}   Mutation {} (level {})   {}   {}",
                u.damage_taken,
                u.mutation,
                u.mutation_level,
                plural(u.kills as usize, "kill"),
                plural(u.pods as usize, "pod")
            );
            self.canvas.text(x, rect.y + self.px(34), NORMAL, 's', values);
        }
        let hot = mouse_on(self.session, &places.button);
        button(&mut self.canvas, places.button, "To the ship", hot, true);
        self.widget(places.button, Button::ToShip, Vec::new());
    }
}

fn outcome_text(r: &ExpeditionReport) -> String {
    r.outcome.to_string().to_uppercase()
}

/// The texts of the result view below its title.
fn result_texts(r: &ExpeditionReport) -> Tip {
    // The core starts the reason with a small letter, because it follows a colon in the text mode.
    let mut reason = r.reason().to_string();
    if let Some(first) = reason.get_mut(..1) {
        first.make_ascii_uppercase();
    }
    let mut out = vec![
        (reason, 'w'),
        (format!("Planet: {}   Round: {}   Pay: {}", r.planet.name(), r.round, r.pay.cost_text()), 'B'),
        (format!("Lost pilots: {}", names(&r.lost)), if r.lost.is_empty() { 'w' } else { 'C' }),
    ];
    if !r.recruits.is_empty() {
        out.push((format!("New recruits: {}", names(&r.recruits)), 'w'));
    }
    out
}

/// The sprite of the apex of a planet.
fn apex_sprite(planet: Planet) -> &'static str {
    match planet {
        Planet::Rustmoor => "brassback",
        Planet::Fumefen => "sporemaw",
        Planet::Ironreach => "gearhorn",
    }
}

/// The text of the core after an action, without the ship commands of the text mode.
pub(crate) fn ui_message(text: &str) -> String {
    let text = text.replace("'play leap <q> <r>', ", "").replace(" It needs no 'fit'.", "");
    Upgrade::ALL.into_iter().fold(text, |text, u| {
        text.replace(&format!("'fit {u} <unit id>' works now."), "Click a mech to fit it.")
    })
}

/// The upgrades of a mech for a tooltip: `none`, or their names.
pub(crate) fn kept_upgrades(list: &[Upgrade]) -> String {
    if list.is_empty() { "It has no upgrades.".to_string() } else { format!("The upgrades stay: {}.", upgrade_keys(list)) }
}

/// The ship, the market or the result view with all places. `None` in an expedition.
pub fn build(session: &Session) -> Option<Hud> {
    let areas = areas_of(session)?;
    let mut p = Painter::new(session);
    let panel = match session.campaign.reports().last().filter(|_| session.screen() == Screen::Result) {
        Some(report) => {
            p.result(report);
            None
        }
        None => p.screen(&areas),
    };
    Some(Hud { parts: p.parts, widgets: p.widgets, panel, paints: p.canvas.paints })
}

/// The ship behind the result view.
pub fn background(session: &Session) -> Vec<Paint> {
    let Some(areas) = areas_of(session) else { return Vec::new() };
    let mut p = Painter::new(session);
    p.screen(&areas);
    p.canvas.fill(session.frame.rect(), 'k', 0.75);
    p.canvas.paints
}

#[cfg(test)]
#[path = "ship_tests.rs"]
mod tests;
