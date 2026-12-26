//! The campaign: the ship between the expeditions (design 3.1). It has two phases. On the ship the
//! player pays analysis, research, mech upgrades (`gear`) and the mechs and pilots of the black market
//! (`market`) with materials, and selects the planet (`mission`). `launch` starts an expedition (`Game`) on
//! this planet. The end of the expedition brings the campaign back to the ship.
//!
//! Expedition 1 uses the campaign seed. Each later seed comes from the campaign seed and the expedition
//! number, so the same seed and the same actions give the same campaign.

use crate::game::{Action, BatchWatch, Event, Game, Outcome};
use crate::gear::{self, Materials, SLOTS, ShipUpgrade, SquadMember, Upgrade, ship_upgrade_keys, upgrade_keys};
use crate::market::{Model, Pilot, deck_text, trait_key};
use crate::mission::{Level, Planet};
use crate::report::{Fate, UnitReport};
use crate::rng::Rng;
use serde::Serialize;
use serde_json::json;
use std::fmt;

/// The ship stock at the start of a campaign.
pub const START_STOCK: Materials = Materials::new(4, 2, 0);
/// The cost of `fit`.
pub const FIT_COST: Materials = Materials::new(1, 0, 0);

/// Mixed into the campaign seed for the seeds of expedition 2 and later (the text "campaign" in ASCII).
const EXPEDITION_SEED: u64 = 0x6361_6d70_6169_676e;

/// The names of the recruits, in the order in which they come. After the last one the list starts again
/// with a number (`Tilda-2`).
const RECRUIT_NAMES: [&str; 24] = [
    "Tilda", "Orrin", "Vesk", "Marlo", "Nettie", "Fenn", "Isolde", "Quill", "Harke", "Juno", "Dorrit", "Pell", "Saskia",
    "Wick", "Lunt", "Greta", "Tobin", "Mirel", "Hob", "Zinnia", "Rusk", "Odile", "Kester", "Bram",
];

/// The kinds of material that the ship can analyse.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Analysis {
    Minerals,
    Bio,
    Apex,
}

impl Analysis {
    pub const ALL: [Analysis; 3] = [Analysis::Minerals, Analysis::Bio, Analysis::Apex];

    pub fn key(self) -> &'static str {
        match self {
            Analysis::Minerals => "minerals",
            Analysis::Bio => "bio",
            Analysis::Apex => "apex",
        }
    }

    pub fn from_key(key: &str) -> Option<Analysis> {
        Self::ALL.into_iter().find(|a| a.key() == key)
    }

    pub fn cost(self) -> Materials {
        match self {
            Analysis::Minerals => Materials::new(1, 0, 0),
            Analysis::Bio => Materials::new(0, 1, 0),
            Analysis::Apex => Materials::new(0, 0, 1),
        }
    }

    /// The research of mech upgrades that this analysis unlocks.
    pub fn unlocks(self) -> Vec<Upgrade> {
        Upgrade::ALL.into_iter().filter(|u| analysis_for(*u) == self).collect()
    }

    /// The keys of all research that this analysis unlocks: mech upgrades, then ship upgrades.
    pub fn unlocked_keys(self) -> Vec<&'static str> {
        let ship = ShipUpgrade::ALL.into_iter().filter(|u| ship_analysis_for(*u) == self).map(ShipUpgrade::key);
        self.unlocks().into_iter().map(Upgrade::key).chain(ship).collect()
    }
}

impl fmt::Display for Analysis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// The analysis that the research of `upgrade` needs.
pub fn analysis_for(upgrade: Upgrade) -> Analysis {
    match upgrade {
        Upgrade::Plating | Upgrade::Escape => Analysis::Minerals,
        Upgrade::Lens | Upgrade::Piston | Upgrade::Springs => Analysis::Bio,
        Upgrade::Piercer => Analysis::Apex,
    }
}

/// The cost of the research of `upgrade`.
pub fn research_cost(upgrade: Upgrade) -> Materials {
    match upgrade {
        Upgrade::Plating => Materials::new(2, 0, 0),
        Upgrade::Lens => Materials::new(0, 1, 0),
        Upgrade::Piston => Materials::new(2, 2, 0),
        Upgrade::Piercer => Materials::new(2, 0, 1),
        Upgrade::Escape => Materials::new(1, 0, 0),
        Upgrade::Springs => Materials::new(0, 1, 0),
    }
}

/// The analysis that the research of the ship upgrade needs.
pub fn ship_analysis_for(upgrade: ShipUpgrade) -> Analysis {
    match upgrade {
        ShipUpgrade::Seismograph => Analysis::Minerals,
    }
}

/// The cost of the research of the ship upgrade.
pub fn ship_research_cost(upgrade: ShipUpgrade) -> Materials {
    match upgrade {
        ShipUpgrade::Seismograph => Materials::new(2, 0, 0),
    }
}

/// An action on the ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipAction {
    Analyse(Analysis),
    Research(Upgrade),
    /// `research <key>` of a ship upgrade.
    ResearchShip(ShipUpgrade),
    /// Fit an upgrade on the mech of this unit (id 1 to 3).
    Fit(Upgrade, u32),
    /// Change the mech of this place (id 1 to 3) to a new one of this model.
    Buy(Model, u32),
    /// Put this pilot in this place (id 1 to 3).
    Hire(Pilot, u32),
    /// Set the planet of the next launch.
    Select(Planet),
    Launch,
}

impl ShipAction {
    const HELP: &'static str = "Ship actions: 'analyse <minerals|bio|apex>', \
                                'research <plating|lens|piston|piercer|escape|springs|seismograph>', \
                                'fit <plating|lens|piston|piercer|escape|springs> <unit id>', \
                                'buy <strider|bulwark|tinker|rampart|ripper> <unit id>', \
                                'hire <agna|corvin|sabeth> <unit id>', 'select <rustmoor|fumefen|ironreach>', 'launch'";

    /// True when the first word of `s` is the verb of a ship action.
    pub fn is_ship_verb(s: &str) -> bool {
        matches!(
            s.split_whitespace().next(),
            Some("analyse" | "analyze" | "research" | "fit" | "buy" | "hire" | "select" | "launch")
        )
    }

    /// Text form: `analyse <key>`, `research <key>`, `fit <key> <unit id>`, `buy <model key> <unit id>`,
    /// `hire <pilot key> <unit id>`, `select <planet key>` or `launch`.
    pub fn parse(s: &str) -> Result<ShipAction, String> {
        let help = Self::HELP;
        let upgrade = |key: &str| {
            Upgrade::from_key(key)
                .ok_or_else(|| format!("unknown upgrade '{key}'. Valid keys: {}. {help}.", upgrade_keys(&Upgrade::ALL)))
        };
        let unit_id =
            |id: &str| id.trim_matches(['[', ']']).parse::<u32>().map_err(|_| format!("bad unit id: {id}. {help}."));
        match s.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["launch"] => Ok(ShipAction::Launch),
            ["analyse" | "analyze", key] => Analysis::from_key(key)
                .map(ShipAction::Analyse)
                .ok_or_else(|| format!("unknown material '{key}'. Valid keys: minerals, bio, apex. {help}.")),
            ["research", key] => match (Upgrade::from_key(key), ShipUpgrade::from_key(key)) {
                (Some(u), _) => Ok(ShipAction::Research(u)),
                (None, Some(u)) => Ok(ShipAction::ResearchShip(u)),
                (None, None) => Err(format!(
                    "unknown upgrade '{key}'. Valid keys: {}, {}. {help}.",
                    upgrade_keys(&Upgrade::ALL),
                    ship_upgrade_keys(&ShipUpgrade::ALL)
                )),
            },
            ["fit", key, ..] if ShipUpgrade::from_key(key).is_some() => {
                Err(format!("{key} is a ship upgrade; it works without 'fit'"))
            }
            ["fit", key, id] => {
                let id = unit_id(id)?;
                Ok(ShipAction::Fit(upgrade(key)?, id))
            }
            ["buy", key, id] => {
                let model = Model::from_key(key)
                    .ok_or_else(|| format!("unknown mech '{key}'. Valid keys: {}. {help}.", Model::all_keys()))?;
                Ok(ShipAction::Buy(model, unit_id(id)?))
            }
            ["hire", key, id] => {
                let pilot = Pilot::from_key(key)
                    .ok_or_else(|| format!("unknown pilot '{key}'. Valid keys: {}. {help}.", Pilot::all_keys()))?;
                Ok(ShipAction::Hire(pilot, unit_id(id)?))
            }
            ["select", key] => Planet::from_key(key)
                .map(ShipAction::Select)
                .ok_or_else(|| format!("unknown planet '{key}'. Valid keys: {}. {help}.", Planet::all_keys())),
            _ if Self::is_ship_verb(s) => Err(format!("'{s}' has missing or extra words. {help}.")),
            _ if Action::parse(s).is_ok() => Err(format!(
                "'{s}' is an expedition action, and the squad is on the ship. Use 'launch' to start the expedition. {help}."
            )),
            _ => Err(format!("unknown ship action '{s}'. {help}.")),
        }
    }

    pub fn cost(self) -> Materials {
        match self {
            ShipAction::Analyse(a) => a.cost(),
            ShipAction::Research(u) => research_cost(u),
            ShipAction::ResearchShip(u) => ship_research_cost(u),
            ShipAction::Fit(..) => FIT_COST,
            ShipAction::Buy(m, _) => m.cost(),
            ShipAction::Hire(p, _) => p.cost(),
            ShipAction::Select(_) | ShipAction::Launch => Materials::default(),
        }
    }
}

impl fmt::Display for ShipAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShipAction::Analyse(a) => write!(f, "analyse {a}"),
            ShipAction::Research(u) => write!(f, "research {u}"),
            ShipAction::ResearchShip(u) => write!(f, "research {u}"),
            ShipAction::Fit(u, id) => write!(f, "fit {u} {id}"),
            ShipAction::Buy(m, id) => write!(f, "buy {m} {id}"),
            ShipAction::Hire(p, id) => write!(f, "hire {p} {id}"),
            ShipAction::Select(p) => write!(f, "select {p}"),
            ShipAction::Launch => write!(f, "launch"),
        }
    }
}

/// One ship action for the action list, legal or locked.
#[derive(Clone, Debug, Serialize)]
pub struct ShipActionInfo {
    pub action: String,
    /// `1 mineral`, or `nothing`.
    pub cost: String,
    pub description: String,
    /// Why the action is not legal now. `None` for a legal action.
    pub locked: Option<String>,
}

/// The result of one expedition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExpeditionReport {
    /// The number of the expedition, from 1 on.
    pub expedition: u32,
    pub planet: Planet,
    pub outcome: Outcome,
    /// The round in which it ended.
    pub round: u32,
    /// The materials that the squad collected. They are lost when no unit extracted (a DEFEAT, or a RETREAT with
    /// only escapes).
    pub materials: Materials,
    /// The pay of the planet for a VICTORY; nothing after a RETREAT or a DEFEAT. Not in `materials`.
    pub pay: Materials,
    pub apex_destroyed: bool,
    /// The number of hexes on which the squad found a track of the apex.
    pub tracks_found: u32,
    /// The first round with the apex in sight. `None` when the squad never saw it.
    pub apex_seen_round: Option<u32>,
    /// Names of the pilots that extracted at the landing zone.
    pub extracted: Vec<String>,
    /// Names of the pilots that came back with the escape device.
    pub escaped: Vec<String>,
    /// Names of the dead and the turned pilots.
    pub lost: Vec<String>,
    /// Names of the recruits that fill the empty places.
    pub recruits: Vec<String>,
    /// The results of the three squad units, by id.
    pub units: Vec<UnitReport>,
    /// The reason of the outcome as text.
    #[serde(skip)]
    reason: String,
}

impl ExpeditionReport {
    /// The reason of the outcome as text.
    pub fn reason(&self) -> &str {
        &self.reason
    }

    /// Names of all pilots that came back to the ship (extracted or escaped), by unit id.
    pub fn back(&self) -> Vec<String> {
        self.units.iter().filter(|u| u.fate.is_back()).map(|u| u.name.clone()).collect()
    }
}

/// What a batch of actions looks at before an action (`Campaign::batch_stop_reason`).
pub struct CampaignWatch {
    /// `None` on the ship.
    expedition: Option<BatchWatch>,
}

pub struct Campaign {
    seed: u64,
    stock: Materials,
    analysed: Vec<Analysis>,
    researched: Vec<Upgrade>,
    /// The upgrades of the ship, from their research on. Nothing removes them.
    ship_upgrades: Vec<ShipUpgrade>,
    /// The three places of the squad: unit i + 1 is at index i.
    roster: [SquadMember; 3],
    /// The market pilots that the player hired in this campaign, also the dead ones.
    hired: Vec<Pilot>,
    /// The planet of the next launch. It is always open. It stays after an expedition.
    planet: Planet,
    /// The running expedition. `None` on the ship. It is never a finished game.
    expedition: Option<Game>,
    /// Expeditions started so far.
    launched: u32,
    /// The results of all finished expeditions.
    reports: Vec<ExpeditionReport>,
    /// Recruits so far (index into `RECRUIT_NAMES`).
    recruited: usize,
    /// All events of the campaign: the ship (round 0) and every expedition.
    events: Vec<Event>,
    /// The events of the running expedition that are already in `events`.
    copied: usize,
}

impl Campaign {
    pub fn new(seed: u64) -> Self {
        let mut campaign = Self {
            seed,
            stock: START_STOCK,
            analysed: Vec::new(),
            researched: Vec::new(),
            ship_upgrades: Vec::new(),
            roster: Game::basic_squad(),
            hired: Vec::new(),
            planet: Planet::default(),
            expedition: None,
            launched: 0,
            reports: Vec::new(),
            recruited: 0,
            events: Vec::new(),
            copied: 0,
        };
        campaign.log(format!(
            "The squad is on the ship. Stock: {START_STOCK}. 'launch' starts expedition 1 on {}; 'select <planet key>' \
             changes the planet.",
            campaign.planet.name()
        ));
        campaign
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    /// The running expedition. `None` on the ship.
    pub fn expedition(&self) -> Option<&Game> {
        self.expedition.as_ref()
    }

    pub fn stock(&self) -> Materials {
        self.stock
    }

    pub fn roster(&self) -> &[SquadMember; 3] {
        &self.roster
    }

    /// The upgrades of the ship, in the order of their research.
    pub fn ship_upgrades(&self) -> &[ShipUpgrade] {
        &self.ship_upgrades
    }

    /// True when the player hired this pilot in this campaign.
    pub fn is_hired(&self, pilot: Pilot) -> bool {
        self.hired.contains(&pilot)
    }

    /// The planet of the next launch (in an expedition: also the planet of this expedition).
    pub fn planet(&self) -> Planet {
        self.planet
    }

    /// The number of VICTORIES on `planet`.
    pub fn victories(&self, planet: Planet) -> usize {
        self.reports.iter().filter(|r| r.planet == planet && r.outcome == Outcome::Victory).count()
    }

    /// Why `planet` is locked. `None` for an open planet: an easy one, or a hard one after a VICTORY on an
    /// easy one.
    pub fn planet_lock(&self, planet: Planet) -> Option<String> {
        let won = Planet::ALL.into_iter().any(|p| p.level() == Level::Easy && self.victories(p) > 0);
        (planet.level() == Level::Hard && !won)
            .then(|| format!("{} is locked: it opens after 1 VICTORY on {}", planet.name(), Planet::easy_names()))
    }

    /// The open planet after the selected one, in the order of `Planet::ALL`; after the last one the first.
    pub fn next_open_planet(&self) -> Planet {
        let after = Planet::ALL.into_iter().skip_while(|p| *p != self.planet).skip(1);
        after.chain(Planet::ALL).find(|p| self.planet_lock(*p).is_none()).unwrap_or(self.planet)
    }

    /// The results of the finished expeditions, in order.
    pub fn reports(&self) -> &[ExpeditionReport] {
        &self.reports
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    /// The round of the running expedition; 0 on the ship.
    pub fn round(&self) -> u32 {
        self.expedition.as_ref().map_or(0, Game::round)
    }

    /// The seed of expedition `n` (from 1 on): the campaign seed for expedition 1, then value n - 1 of a
    /// separate rng. 32 bits, so it is easy to read and to use again.
    pub fn expedition_seed(&self, n: u32) -> u64 {
        if n <= 1 {
            return self.seed;
        }
        let mut rng = Rng::new(self.seed ^ EXPEDITION_SEED);
        for _ in 2..n {
            rng.next_u64();
        }
        rng.next_u64() >> 32
    }

    fn log(&mut self, text: String) {
        self.events.push(Event { round: 0, text, ship: true });
    }

    /// Copies the new events of the expedition into the events of the campaign.
    fn copy_events(&mut self) {
        if let Some(game) = &self.expedition {
            self.events.extend_from_slice(&game.events()[self.copied..]);
            self.copied = game.events().len();
        }
    }

    /// Does one action text: a ship action on the ship, else an action of the expedition. Returns the
    /// result, or the reason of the rejection.
    pub fn act_text(&mut self, raw: &str) -> Result<String, String> {
        let Some(game) = self.expedition.as_mut() else {
            return self.ship_act(ShipAction::parse(raw)?);
        };
        if ShipAction::is_ship_verb(raw) {
            return Err(format!("'{raw}' is a ship action, and the squad is on an expedition. It works after the return."));
        }
        let action = Action::parse(raw).map_err(|e| {
            // A 'mutate' with a wrong or missing key: the parser does not know the offer, so it is added.
            let wrong_key = raw.split_whitespace().next() == Some("mutate");
            let offer = game.mutation_offer_text().filter(|_| wrong_key).map(|o| format!(" {o}.")).unwrap_or_default();
            e + &offer
        })?;
        self.expedition_act(&action)
    }

    /// Does one action of the running expedition. When it ends the expedition, the campaign is on the ship
    /// again.
    pub fn expedition_act(&mut self, action: &Action) -> Result<String, String> {
        let Some(game) = self.expedition.as_mut() else {
            return Err(format!("'{action}' is an expedition action, and the squad is on the ship. Use 'launch' first."));
        };
        let result = game.act(action)?;
        let open_turn = game.open_turn_note();
        self.copy_events();
        self.finish_expedition();
        Ok(match open_turn {
            Some(note) => format!("{result} {note}"),
            None => result,
        })
    }

    /// Does one ship action. Returns the result, or every reason why it is not legal.
    pub fn ship_act(&mut self, action: ShipAction) -> Result<String, String> {
        if let Some(why) = self.ship_action_problem(action) {
            return Err(format!("'{action}' is not a legal action now: {why}. Call the actions tool for the list."));
        }
        let paid = self.stock.pay(action.cost());
        debug_assert!(paid, "`ship_action_problem` checks the cost");
        let msg = match action {
            ShipAction::Analyse(a) => {
                self.analysed.push(a);
                format!("The ship analyses {}. Unlocked research: {}.", analysis_name(a), a.unlocked_keys().join(", "))
            }
            ShipAction::Research(u) => {
                self.researched.push(u);
                format!("The ship completes the research {u} ({}). 'fit {u} <unit id>' works now.", u.effect())
            }
            ShipAction::ResearchShip(u) => {
                self.ship_upgrades.push(u);
                format!("The ship completes the research {u} and has this ship upgrade now: {}. It needs no 'fit'.", u.effect())
            }
            ShipAction::Fit(u, id) => {
                let member = &mut self.roster[id as usize - 1];
                member.upgrades.push(u);
                format!(
                    "The mech of {} [{id}] gets {u} ({}). Slots used: {}/{SLOTS}.",
                    member.name,
                    u.effect(),
                    member.upgrades.len()
                )
            }
            ShipAction::Buy(model, id) => {
                let member = &mut self.roster[id as usize - 1];
                let old = std::mem::replace(&mut member.model, model);
                format!(
                    "{} [{id}] gets the mech {model} ({}). Upgrades that move to it: {}. The old mech {old} is gone.",
                    member.name,
                    model.describe(),
                    upgrade_keys(&member.upgrades)
                )
            }
            ShipAction::Hire(pilot, id) => {
                self.hired.push(pilot);
                let member = &mut self.roster[id as usize - 1];
                let old = std::mem::replace(&mut member.name, pilot.name().to_string());
                member.skill = Some(pilot.skill());
                format!(
                    "{} [{id}] joins the squad with the trait {} ({}) and keeps the mech {}. {old} leaves the crew.",
                    member.name,
                    pilot.skill(),
                    pilot.skill().effect(),
                    member.model
                )
            }
            ShipAction::Select(planet) => {
                self.planet = planet;
                format!(
                    "The next expedition goes to {} ({}). Apex: {} ({}). A VICTORY gives {}.",
                    planet.name(),
                    planet.level().name(),
                    planet.apex().name,
                    planet.apex().describe(),
                    planet.rewards_text()
                )
            }
            ShipAction::Launch => return Ok(self.launch()),
        };
        let msg = format!("{msg} Stock: {}.", self.stock);
        self.log(msg.clone());
        Ok(msg)
    }

    fn launch(&mut self) -> String {
        self.launched += 1;
        let names: Vec<&str> = self.roster.iter().map(|m| m.name.as_str()).collect();
        let msg = format!(
            "Expedition {} starts: {} leave the ship. Planet: {}. Apex: {}.",
            self.launched,
            names.join(", "),
            self.planet.name(),
            self.planet.apex().name
        );
        self.log(msg.clone());
        let game = Game::on_planet(self.expedition_seed(self.launched), self.planet, &self.roster);
        self.expedition = Some(game.with_ship_upgrades(&self.ship_upgrades));
        self.copied = 0;
        self.copy_events();
        self.finish_expedition();
        msg
    }

    /// Brings the campaign back to the ship when the expedition is over: the materials go to the stock
    /// (only when a unit extracted), a victory adds the pay of the planet, the mech of an escaped unit loses its
    /// escape device, and a recruit fills the place of each dead or turned pilot.
    fn finish_expedition(&mut self) {
        let Some(outcome) = self.expedition.as_ref().and_then(Game::outcome) else {
            return;
        };
        let game = self.expedition.take().expect("a finished expedition");
        let (planet, materials) = (game.planet(), game.materials());
        let pay = if outcome == Outcome::Victory { planet.pay() } else { Materials::default() };
        if !game.carries_materials() {
            self.log(format!("The materials of the expedition are lost: {materials}. Ship stock: {}.", self.stock));
        } else {
            self.stock.add(materials);
            self.log(format!("The squad is back on the ship with {materials}. Ship stock: {}.", self.stock));
        }
        let was_locked = Planet::ALL.map(|p| self.planet_lock(p).is_some());
        if outcome == Outcome::Victory {
            self.stock.add(pay);
            self.log(format!(
                "The alliance pays {} for the VICTORY on {}. Ship stock: {}.",
                pay.cost_text(),
                planet.name(),
                self.stock
            ));
        }
        let units = game.unit_reports();
        let (mut extracted, mut escaped) = (Vec::new(), Vec::new());
        let (mut lost, mut recruits) = (Vec::new(), Vec::new());
        for seat in 0..self.roster.len() {
            let id = seat as u32 + 1;
            let old = self.roster[seat].name.clone();
            match units.iter().find(|u| u.id == id).map(|u| u.fate) {
                Some(Fate::Extracted) => {
                    extracted.push(old);
                    continue;
                }
                Some(Fate::Escaped) => {
                    let upgrades = &mut self.roster[seat].upgrades;
                    upgrades.retain(|u| *u != Upgrade::Escape);
                    let left = upgrade_keys(upgrades);
                    self.log(format!("{old} [{id}] is back. The escape device is used up. Upgrades of the mech: {left}."));
                    escaped.push(old);
                    continue;
                }
                Some(Fate::Dead | Fate::Turned) | None => {}
            }
            let recruit = self.next_recruit();
            self.roster[seat] = Game::basic_member(seat, &recruit);
            self.log(format!(
                "{old} is lost with the mech and its upgrades. The recruit {recruit} [{id}] gets the start mech {} without \
                 upgrades.",
                self.roster[seat].model
            ));
            lost.push(old);
            recruits.push(recruit);
        }
        self.reports.push(ExpeditionReport {
            expedition: self.launched,
            planet,
            outcome,
            round: game.round(),
            materials,
            pay,
            apex_destroyed: game.apex_destroyed(),
            tracks_found: game.tracks_found(),
            apex_seen_round: game.apex_seen_round(),
            extracted,
            escaped,
            lost,
            recruits,
            units,
            reason: game.outcome_reason(),
        });
        // The report counts for the locks.
        for (p, was_locked) in Planet::ALL.into_iter().zip(was_locked) {
            if was_locked && self.planet_lock(p).is_none() {
                self.log(format!("{} is open now: 'select {p}'.", p.name()));
            }
        }
    }

    fn next_recruit(&mut self) -> String {
        let (cycle, i) = (self.recruited / RECRUIT_NAMES.len(), self.recruited % RECRUIT_NAMES.len());
        self.recruited += 1;
        if cycle == 0 { RECRUIT_NAMES[i].to_string() } else { format!("{}-{}", RECRUIT_NAMES[i], cycle + 1) }
    }

    /// The place of this unit id, or the reason why it does not exist.
    fn place(&self, id: u32) -> Result<&SquadMember, String> {
        (id as usize)
            .checked_sub(1)
            .and_then(|i| self.roster.get(i))
            .ok_or_else(|| format!("no unit on the ship has id {id} (the ids are 1, 2 and 3)"))
    }

    /// The legality of one ship action: `None` for a legal action, else all reasons why it is not legal now,
    /// joined with `; `.
    pub fn ship_action_problem(&self, action: ShipAction) -> Option<String> {
        let why = self.problems(action);
        (!why.is_empty()).then(|| why.join("; "))
    }

    /// Why the ship action is not legal now: all missing requirements and a missing cost. For analysis,
    /// research and `fit`, a repeat and an unknown unit return alone. Empty for a legal action.
    fn problems(&self, action: ShipAction) -> Vec<String> {
        if self.expedition.is_some() {
            return vec!["the squad is on an expedition".to_string()];
        }
        let mut why: Vec<String> = Vec::new();
        match action {
            ShipAction::Buy(model, id) => match self.place(id) {
                Err(unknown) => why.push(unknown),
                Ok(m) if m.model == model => why.push(format!("the mech of {} [{id}] is a {model} already", m.name)),
                Ok(_) => {}
            },
            ShipAction::Hire(pilot, id) => {
                if self.is_hired(pilot) {
                    why.push(format!("{} is hired already (one time in a campaign)", pilot.name()));
                }
                why.extend(self.place(id).err());
            }
            ShipAction::Analyse(a) => {
                if self.analysed.contains(&a) {
                    return vec![format!("the analysis of {} is done", analysis_name(a))];
                }
            }
            ShipAction::Research(u) => {
                if self.researched.contains(&u) {
                    return vec![format!("the research {u} is done")];
                }
                let needs = analysis_for(u);
                if !self.analysed.contains(&needs) {
                    why.push(format!("it needs 'analyse {needs}' first"));
                }
            }
            ShipAction::ResearchShip(u) => {
                if self.ship_upgrades.contains(&u) {
                    return vec![format!("the research {u} is done")];
                }
                let needs = ship_analysis_for(u);
                if !self.analysed.contains(&needs) {
                    why.push(format!("it needs 'analyse {needs}' first"));
                }
            }
            ShipAction::Fit(u, id) => {
                let member = match self.place(id) {
                    Ok(member) => member,
                    Err(unknown) => return vec![unknown],
                };
                let who = format!("the mech of {} [{id}]", member.name);
                if member.upgrades.contains(&u) {
                    return vec![format!("{who} has {u} already")];
                }
                if !self.researched.contains(&u) {
                    why.push(format!("it needs 'research {u}' first"));
                }
                if member.upgrades.len() >= SLOTS {
                    why.push(format!("{who} has no free slot ({SLOTS}/{SLOTS} used: {})", upgrade_keys(&member.upgrades)));
                }
            }
            ShipAction::Select(planet) => {
                if planet == self.planet {
                    why.push(format!("{} is selected already", planet.name()));
                }
                why.extend(self.planet_lock(planet));
            }
            ShipAction::Launch => {}
        }
        let mut left = self.stock;
        if !left.pay(action.cost()) {
            why.push(format!("it costs {}, and the stock is {}", action.cost().cost_text(), self.stock));
        }
        why
    }

    /// One entry of the action list for a market action, with `<unit id>` for the id. It is legal when one
    /// unit or more can take it, and the description then names these ids. Else it has the reasons of all
    /// units.
    fn market_action(&self, action: impl Fn(u32) -> ShipAction, name: &str, description: &str) -> ShipActionInfo {
        let (mut ids, mut why) = (Vec::new(), Vec::new());
        for id in 1..=self.roster.len() as u32 {
            let problems = self.problems(action(id));
            if problems.is_empty() {
                ids.push(id.to_string());
            }
            // The same reason shows once.
            for reason in problems {
                if !why.contains(&reason) {
                    why.push(reason);
                }
            }
        }
        let locked = ids.is_empty().then(|| why.join("; "));
        let takers = if ids.is_empty() { String::new() } else { format!(" Legal unit ids: {}.", ids.join(", ")) };
        ShipActionInfo {
            action: format!("{name} <unit id>"),
            cost: action(1).cost().cost_text(),
            description: format!("{description}{takers}"),
            locked,
        }
    }

    /// All ship actions, legal and locked, in a fixed order with `launch` last. A `fit` of an upgrade
    /// without research is one entry for all units, and so is each `buy` and each `hire`
    /// (`market_action`). Empty during an expedition.
    pub fn ship_actions(&self) -> Vec<ShipActionInfo> {
        if self.expedition.is_some() {
            return Vec::new();
        }
        let info = |action: ShipAction, description: String| ShipActionInfo {
            action: action.to_string(),
            cost: action.cost().cost_text(),
            description,
            locked: self.ship_action_problem(action),
        };
        let mut out: Vec<ShipActionInfo> = Vec::new();
        for a in Analysis::ALL {
            let text = format!("Analyse {}. Unlocks the research: {}.", analysis_name(a), a.unlocked_keys().join(", "));
            out.push(info(ShipAction::Analyse(a), text));
        }
        for u in Upgrade::ALL {
            out.push(info(ShipAction::Research(u), format!("Unlocks 'fit {u} <unit id>': {} for one mech.", u.effect())));
        }
        for u in ShipUpgrade::ALL {
            out.push(info(ShipAction::ResearchShip(u), format!("Ship upgrade: {}. It needs no 'fit'.", u.effect())));
        }
        for u in Upgrade::ALL {
            if !self.researched.contains(&u) {
                out.push(ShipActionInfo {
                    action: format!("fit {u} <unit id>"),
                    cost: FIT_COST.cost_text(),
                    description: format!("One mech gets {}.", u.effect()),
                    locked: Some(format!("it needs 'research {u}' first")),
                });
                continue;
            }
            for (i, member) in self.roster.iter().enumerate() {
                let id = i as u32 + 1;
                let text = format!(
                    "The mech of {} [{id}] gets {} (slots used: {}/{SLOTS}).",
                    member.name,
                    u.effect(),
                    member.upgrades.len()
                );
                out.push(info(ShipAction::Fit(u, id), text));
            }
        }
        for m in Model::ALL {
            let text = format!("Changes the mech of one unit: {}. The upgrades stay.", m.describe());
            out.push(self.market_action(|id| ShipAction::Buy(m, id), &format!("buy {m}"), &text));
        }
        for p in Pilot::ALL {
            let (name, skill) = (p.name(), p.skill());
            let text = format!("{name} ({skill}: {}) replaces the pilot of one unit. The mech stays.", skill.effect());
            out.push(self.market_action(|id| ShipAction::Hire(p, id), &format!("hire {p}"), &text));
        }
        for p in Planet::ALL {
            let text = format!(
                "The next expedition goes to {} ({}). Apex: {} ({}).",
                p.name(),
                p.level().name(),
                p.apex().name,
                p.apex().describe()
            );
            out.push(info(ShipAction::Select(p), text));
        }
        let text = format!(
            "Start expedition {} on {} (apex: {}) with the squad in the roster.",
            self.launched + 1,
            self.planet.name(),
            self.planet.apex().name
        );
        out.push(info(ShipAction::Launch, text));
        out
    }

    /// `SHIP ACTIONS ...`: the legal ship actions with costs, then the locked ones with the reasons.
    pub fn ship_actions_text(&self) -> String {
        let mut text = format!("SHIP ACTIONS (pass the 'action' text to the act tool) | STOCK: {}\n", self.stock);
        let (locked, legal): (Vec<_>, Vec<_>) = self.ship_actions().into_iter().partition(|a| a.locked.is_some());
        for a in legal {
            text += &format!("  {:<18} cost: {}. {}\n", a.action, a.cost, a.description);
        }
        text += "LOCKED (not legal now)\n";
        for a in locked {
            let why = a.locked.unwrap_or_default();
            text += &format!("  {:<18} cost: {}. {} Locked: {why}.\n", a.action, a.cost, a.description);
        }
        text
    }

    /// `MARKET ...`: the mech models and the pilots with their values and costs.
    fn market_text(&self) -> String {
        let mut out = "MARKET ('buy <key> <unit id>' changes a mech, 'hire <key> <unit id>' changes a pilot)\n".to_string();
        for m in Model::ALL {
            out += &format!("  mech {:<8} cost: {:<28} {}\n", m.key(), m.cost().cost_text(), m.describe());
        }
        for p in Pilot::ALL {
            let hired = if self.is_hired(p) { "hired already" } else { "not hired" };
            out += &format!(
                "  pilot {:<7} cost: {:<28} trait {}: {} | {hired}\n",
                p.key(),
                p.cost().cost_text(),
                p.skill(),
                p.skill().effect()
            );
        }
        out
    }

    /// `PLANETS ...`: level, lock state, terrain, apex, rewards and victories of each planet.
    fn planets_text(&self) -> String {
        let mut out = format!(
            "PLANETS ('select <key>' sets the planet of the next launch, cost: nothing; selected: {})\n",
            self.planet
        );
        for p in Planet::ALL {
            let state = match self.planet_lock(p) {
                _ if p == self.planet => "SELECTED".to_string(),
                None => "open".to_string(),
                Some(why) => format!("LOCKED ({why})"),
            };
            out += &format!(
                "  {:<10} {:<10} {} | {state} | terrain: {} | apex {}: {} | VICTORY gives {} | victories: {}\n",
                p.key(),
                p.name(),
                p.level().name(),
                p.terrain(),
                p.apex().name,
                p.apex().describe(),
                p.rewards_text(),
                self.victories(p)
            );
        }
        out
    }

    /// The ship as text: phase, last expedition, stock, analysis, research, roster, planets and market. With
    /// `rules`, also the rules of the ship.
    pub fn ship_text(&self, rules: bool) -> String {
        let next = self.launched + 1;
        let mut out = format!(
            "SHIP | expeditions finished: {} | the squad is on the ship; 'launch' starts expedition {next} on {}\n",
            self.reports.len(),
            self.planet.name()
        );
        out += &match self.reports.last() {
            None => "LAST EXPEDITION: none\n".to_string(),
            Some(r) => {
                let names = |list: &[String]| if list.is_empty() { "none".to_string() } else { list.join(", ") };
                let units: String = r.units.iter().map(|u| format!("  {u}\n")).collect();
                format!(
                    "LAST EXPEDITION: number {}, {} in round {}: {} Planet: {}. Pay: {}. Back on the ship: {}. Lost: {}. \
                     New recruits: {}.\n{units}",
                    r.expedition,
                    r.outcome.to_string().to_uppercase(),
                    r.round,
                    r.reason,
                    r.planet.name(),
                    r.pay.cost_text(),
                    names(&r.back()),
                    names(&r.lost),
                    names(&r.recruits)
                )
            }
        };
        out += &format!("STOCK: {}\n", self.stock);
        let mark = |done: bool| if done { "done" } else { "not done" };
        let analyses: Vec<String> =
            Analysis::ALL.iter().map(|a| format!("{a} {}", mark(self.analysed.contains(a)))).collect();
        out += &format!("ANALYSIS: {}\n", analyses.join(" | "));
        let mech = Upgrade::ALL.iter().map(|u| format!("{u} {}", mark(self.researched.contains(u))));
        let ship = ShipUpgrade::ALL.iter().map(|u| format!("{u} {}", mark(self.ship_upgrades.contains(u))));
        out += &format!("RESEARCH: {}\n", mech.chain(ship).collect::<Vec<_>>().join(" | "));
        out += &format!("SHIP UPGRADES: {}\n", ship_upgrade_keys(&self.ship_upgrades));
        out += "ROSTER (the values at the start of the next expedition)\n";
        for (i, m) in self.roster.iter().enumerate() {
            let s = Game::squad_stats(m);
            out += &format!(
                "  [{}] {:<12} max HP {}  damage {}  range {}  speed {}  slots {}/{SLOTS}  upgrades: {}\n      \
                 mech: {} | trait: {} | deck: {}\n",
                i + 1,
                m.name,
                s.max_hp,
                s.damage,
                s.range,
                s.speed,
                m.upgrades.len(),
                upgrade_keys(&m.upgrades),
                m.model,
                trait_key(m.skill),
                deck_text(&Game::squad_deck(m))
            );
        }
        out += &self.planets_text();
        out += &self.market_text();
        if rules {
            let parts: Vec<String> =
                Planet::ALL.iter().map(|p| format!("{} {:+}", p.apex().name, p.apex().parts)).collect();
            let effects: Vec<String> = Upgrade::ALL.iter().map(|u| format!("{u} = {}", u.effect())).collect();
            let ship_effects: Vec<String> = ShipUpgrade::ALL.iter().map(|u| format!("{u} = {}", u.effect())).collect();
            out += &format!(
                "SHIP RULES: 'launch' starts an expedition with the squad in the roster on the selected planet. Its end \
                 (VICTORY, RETREAT or DEFEAT) \
                 brings the campaign back to the ship. The materials of the expedition go to the stock when at least \
                 1 unit extracted at the landing zone. A DEFEAT, or a RETREAT with only escapes, loses them, but the stock \
                 stays. A VICTORY also adds the pay of the planet; RETREAT and DEFEAT give \
                 no pay. 'select <planet key>' costs nothing, and the selection stays after an expedition. Each planet has \
                 its own terrain and its own apex monster (see PLANETS). A hard planet opens after 1 VICTORY on {}. Each analysis and each research works once per campaign. An \
                 analysis unlocks research, and a research unlocks 'fit' of its upgrade. The research of a ship upgrade ({}) is \
                 different: the upgrade works at once and in each later expedition, needs no 'fit' and no slot, and stays \
                 after a DEFEAT. 'fit <key> <unit id>' costs {} and \
                 puts the upgrade on one mech. Each mech has {SLOTS} slots, and each upgrade fits one time on a mech. \
                 'buy <key> <unit id>' changes the mech of one unit: the mech model sets max HP, damage, range, speed and \
                 deck, the upgrades move to the new mech, and the old mech is gone. 'hire <key> <unit id>' puts a pilot \
                 with a trait in the place of one unit: the old pilot leaves the crew, and the mech and its upgrades stay. \
                 You can hire each pilot one time in a campaign. A trait adds to upgrades and mutation bonuses. An \
                 extracted pilot keeps the trait, the mech and its upgrades. An escaped pilot keeps them too, but the used \
                 escape device is gone: pay 'fit escape <unit id>' again for a new one. A dead or turned pilot is lost with the mech \
                 and its upgrades, and a free recruit gets the place, with the start mech of the place (1 strider, 2 \
                 bulwark, 3 tinker), no upgrades and no trait. Mutation, bonuses, new cards, perks and HP loss do not go to the \
                 next expedition.\n\
                 MATERIAL SOURCES: minerals = mine a rock ({:+}) or salvage a wreck ({:+}); bio material = destroy a \
                 Blightling or Spitter ({:+}); apex parts = from each destroyed apex ({}); the pay of a VICTORY gives minerals, and \
                 on some planets bio material.\n\
                 UPGRADES: {}.\n\
                 EFFECTS OF SHIP UPGRADES: {}.\n",
                Planet::easy_names(),
                ship_upgrade_keys(&ShipUpgrade::ALL),
                FIT_COST.cost_text(),
                gear::MINE_MINERALS,
                gear::SALVAGE_MINERALS,
                gear::BLIGHTLING_BIO,
                parts.join(", "),
                effects.join("; "),
                ship_effects.join("; ")
            );
        }
        out
    }

    /// The state as JSON. On the ship: `phase` is `ship`. In an expedition: the snapshot of the game with
    /// `phase` = `expedition`, the expedition number and the ship stock.
    pub fn snapshot(&self) -> serde_json::Value {
        if let Some(game) = &self.expedition {
            let mut state = game.snapshot();
            state["phase"] = json!("expedition");
            state["expedition"] = json!(self.launched);
            state["ship_stock"] = json!(self.stock);
            return state;
        }
        let analysis: Vec<_> = Analysis::ALL
            .iter()
            .map(|a| json!({ "key": a, "cost": a.cost(), "unlocks": a.unlocked_keys(), "done": self.analysed.contains(a) }))
            .collect();
        let ship_research = ShipUpgrade::ALL.iter().map(|u| {
            json!({
                "key": u, "cost": ship_research_cost(*u), "effect": u.effect(), "needs_analysis": ship_analysis_for(*u),
                "done": self.ship_upgrades.contains(u)
            })
        });
        let research: Vec<_> = Upgrade::ALL
            .iter()
            .map(|u| {
                json!({
                    "key": u, "cost": research_cost(*u), "effect": u.effect(), "needs_analysis": analysis_for(*u),
                    "done": self.researched.contains(u)
                })
            })
            .chain(ship_research)
            .collect();
        let roster: Vec<_> = self
            .roster
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let s = Game::squad_stats(m);
                json!({
                    "id": i + 1, "name": m.name, "mech": m.model, "trait": m.skill, "max_hp": s.max_hp, "damage": s.damage,
                    "range": s.range, "speed": s.speed, "max_ap": s.max_ap, "deck": Game::squad_deck(m), "slots": SLOTS,
                    "upgrades": m.upgrades
                })
            })
            .collect();
        let planets = Planet::ALL.map(|p| {
            json!({
                "key": p, "name": p.name(), "level": p.level(), "terrain": p.terrain(), "apex": p.apex(), "pay": p.pay(),
                "selected": p == self.planet, "locked": self.planet_lock(p), "victories": self.victories(p)
            })
        });
        let mechs = Model::ALL.map(|m| {
            let s = m.stats();
            json!({
                "key": m, "max_hp": s.max_hp, "damage": s.damage, "range": s.range, "speed": s.speed, "max_ap": s.max_ap,
                "deck": m.deck(), "cost": m.cost()
            })
        });
        let pilots = Pilot::ALL.map(|p| {
            json!({
                "key": p, "name": p.name(), "trait": p.skill(), "effect": p.skill().effect(), "cost": p.cost(),
                "hired": self.is_hired(p)
            })
        });
        json!({
            "phase": "ship",
            "seed": self.seed,
            "expeditions_finished": self.reports.len(),
            "next_expedition": self.launched + 1,
            "stock": self.stock,
            "analysis": analysis,
            "research": research,
            "ship_upgrades": self.ship_upgrades,
            "roster": roster,
            "planet": self.planet,
            "planets": planets,
            "market": { "mechs": mechs, "pilots": pilots },
            "actions": self.ship_actions(),
            "last_expedition": self.reports.last(),
        })
    }

    /// The state now that decides whether a batch of actions goes on (`batch_stop_reason`).
    pub fn batch_watch(&self) -> CampaignWatch {
        CampaignWatch { expedition: self.expedition.as_ref().map(Game::batch_watch) }
    }

    /// Why a batch stops after the action since `before`: an expedition started or ended, or something
    /// important happened in the expedition (`Game::batch_stop_reason`). `None` when the batch goes on.
    pub fn batch_stop_reason(&self, before: &CampaignWatch) -> Option<String> {
        match (&before.expedition, &self.expedition) {
            (None, None) => None,
            (Some(watch), Some(game)) => game.batch_stop_reason(watch),
            (None, Some(_)) => Some(format!("expedition {} started", self.launched)),
            (Some(_), None) => {
                let outcome = self.reports.last().map(|r| r.outcome.to_string()).unwrap_or_default();
                Some(format!("expedition {} is over ({outcome}); the squad is on the ship", self.launched))
            }
        }
    }
}

/// `minerals`, `bio material` or `apex parts`.
fn analysis_name(a: Analysis) -> &'static str {
    match a {
        Analysis::Minerals => "minerals",
        Analysis::Bio => "bio material",
        Analysis::Apex => "apex parts",
    }
}

#[cfg(test)]
mod tests;
