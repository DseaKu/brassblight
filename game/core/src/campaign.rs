//! The campaign: the ship between the expeditions (design 3.1). It has two phases. On the ship the
//! player pays analysis, research and mech upgrades with materials (`gear`). `launch` starts an
//! expedition (`Game`). The end of the expedition brings the campaign back to the ship.
//!
//! Expedition 1 uses the campaign seed. Each later seed comes from the campaign seed and the expedition
//! number, so the same seed and the same actions give the same campaign.

use crate::game::{Action, BatchWatch, Event, Game, Outcome};
use crate::gear::{Materials, SLOTS, SquadMember, Upgrade, upgrade_keys};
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

    /// The research that this analysis unlocks.
    pub fn unlocks(self) -> Vec<Upgrade> {
        Upgrade::ALL.into_iter().filter(|u| analysis_for(*u) == self).collect()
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
        Upgrade::Plating => Analysis::Minerals,
        Upgrade::Lens | Upgrade::Piston => Analysis::Bio,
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
    }
}

/// An action on the ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipAction {
    Analyse(Analysis),
    Research(Upgrade),
    /// Fit an upgrade on the mech of this unit (id 1 to 3).
    Fit(Upgrade, u32),
    Launch,
}

impl ShipAction {
    const HELP: &'static str = "Ship actions: 'analyse <minerals|bio|apex>', 'research <plating|lens|piston|piercer>', \
                                'fit <plating|lens|piston|piercer> <unit id>', 'launch'";

    /// True when the first word of `s` is the verb of a ship action.
    pub fn is_ship_verb(s: &str) -> bool {
        matches!(s.split_whitespace().next(), Some("analyse" | "analyze" | "research" | "fit" | "launch"))
    }

    /// Text form: `analyse <key>`, `research <key>`, `fit <key> <unit id>` or `launch`.
    pub fn parse(s: &str) -> Result<ShipAction, String> {
        let help = Self::HELP;
        let upgrade = |key: &str| {
            Upgrade::from_key(key)
                .ok_or_else(|| format!("unknown upgrade '{key}'. Valid keys: {}. {help}.", upgrade_keys(&Upgrade::ALL)))
        };
        match s.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["launch"] => Ok(ShipAction::Launch),
            ["analyse" | "analyze", key] => Analysis::from_key(key)
                .map(ShipAction::Analyse)
                .ok_or_else(|| format!("unknown material '{key}'. Valid keys: minerals, bio, apex. {help}.")),
            ["research", key] => Ok(ShipAction::Research(upgrade(key)?)),
            ["fit", key, id] => {
                let id = id.trim_matches(['[', ']']).parse().map_err(|_| format!("bad unit id: {id}. {help}."))?;
                Ok(ShipAction::Fit(upgrade(key)?, id))
            }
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
            ShipAction::Fit(..) => FIT_COST,
            ShipAction::Launch => Materials::default(),
        }
    }
}

impl fmt::Display for ShipAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ShipAction::Analyse(a) => write!(f, "analyse {a}"),
            ShipAction::Research(u) => write!(f, "research {u}"),
            ShipAction::Fit(u, id) => write!(f, "fit {u} {id}"),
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
    pub outcome: Outcome,
    /// The round in which it ended.
    pub round: u32,
    /// The materials that the squad collected. A defeat loses them.
    pub materials: Materials,
    /// Names of the pilots that came back.
    pub extracted: Vec<String>,
    /// Names of the dead and the turned pilots.
    pub lost: Vec<String>,
    /// Names of the recruits that fill the empty places.
    pub recruits: Vec<String>,
    /// The reason of the outcome as text.
    #[serde(skip)]
    reason: String,
}

impl ExpeditionReport {
    /// The reason of the outcome as text.
    pub fn reason(&self) -> &str {
        &self.reason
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
    /// The three places of the squad: unit i + 1 is at index i.
    roster: [SquadMember; 3],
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
            roster: Game::basic_squad(),
            expedition: None,
            launched: 0,
            reports: Vec::new(),
            recruited: 0,
            events: Vec::new(),
            copied: 0,
        };
        campaign.log(format!("The squad is on the ship. Stock: {START_STOCK}. 'launch' starts expedition 1."));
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
        self.events.push(Event { round: 0, text });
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
        if let Some(why) = self.problems(action) {
            return Err(format!("'{action}' is not a legal action now: {why}. Call the actions tool for the list."));
        }
        let paid = self.stock.pay(action.cost());
        debug_assert!(paid, "`problems` checks the cost");
        let msg = match action {
            ShipAction::Analyse(a) => {
                self.analysed.push(a);
                format!("The ship analyses {}. Unlocked research: {}.", analysis_name(a), upgrade_keys(&a.unlocks()))
            }
            ShipAction::Research(u) => {
                self.researched.push(u);
                format!("The ship completes the research {u} ({}). 'fit {u} <unit id>' works now.", u.effect())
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
            ShipAction::Launch => return Ok(self.launch()),
        };
        let msg = format!("{msg} Stock: {}.", self.stock);
        self.log(msg.clone());
        Ok(msg)
    }

    fn launch(&mut self) -> String {
        self.launched += 1;
        let names: Vec<&str> = self.roster.iter().map(|m| m.name.as_str()).collect();
        let msg = format!("Expedition {} starts: {} leave the ship.", self.launched, names.join(", "));
        self.log(msg.clone());
        self.expedition = Some(Game::with_squad(self.expedition_seed(self.launched), &self.roster));
        self.copied = 0;
        self.copy_events();
        self.finish_expedition();
        msg
    }

    /// Brings the campaign back to the ship when the expedition is over: the materials go to the stock
    /// (not after a defeat), and a recruit fills each place without an extracted pilot.
    fn finish_expedition(&mut self) {
        let Some(outcome) = self.expedition.as_ref().and_then(Game::outcome) else {
            return;
        };
        let game = self.expedition.take().expect("a finished expedition");
        let materials = game.materials();
        if outcome == Outcome::Defeat {
            self.log(format!("The materials of the expedition are lost: {materials}. Ship stock: {}.", self.stock));
        } else {
            self.stock.add(materials);
            self.log(format!("The squad is back on the ship with {materials}. Ship stock: {}.", self.stock));
        }
        let home = game.extracted_ids();
        let (mut extracted, mut lost, mut recruits) = (Vec::new(), Vec::new(), Vec::new());
        for seat in 0..self.roster.len() {
            let id = seat as u32 + 1;
            let old = self.roster[seat].name.clone();
            if home.contains(&id) {
                extracted.push(old);
                continue;
            }
            let recruit = self.next_recruit();
            self.log(format!("{old} is lost with the mech and its upgrades. The recruit {recruit} [{id}] gets a basic mech."));
            self.roster[seat] = SquadMember { name: recruit.clone(), upgrades: Vec::new() };
            lost.push(old);
            recruits.push(recruit);
        }
        self.reports.push(ExpeditionReport {
            expedition: self.launched,
            outcome,
            round: game.round(),
            materials,
            extracted,
            lost,
            recruits,
            reason: game.outcome_reason(),
        });
    }

    fn next_recruit(&mut self) -> String {
        let (cycle, i) = (self.recruited / RECRUIT_NAMES.len(), self.recruited % RECRUIT_NAMES.len());
        self.recruited += 1;
        if cycle == 0 { RECRUIT_NAMES[i].to_string() } else { format!("{}-{}", RECRUIT_NAMES[i], cycle + 1) }
    }

    /// Why the ship action is not legal now: all missing requirements and a missing cost, joined with
    /// `; `. A repeat and an unknown unit return alone. `None` for a legal action.
    fn problems(&self, action: ShipAction) -> Option<String> {
        if self.expedition.is_some() {
            return Some("the squad is on an expedition".to_string());
        }
        let mut why: Vec<String> = Vec::new();
        match action {
            ShipAction::Analyse(a) => {
                if self.analysed.contains(&a) {
                    return Some(format!("the analysis of {} is done", analysis_name(a)));
                }
            }
            ShipAction::Research(u) => {
                if self.researched.contains(&u) {
                    return Some(format!("the research {u} is done"));
                }
                let needs = analysis_for(u);
                if !self.analysed.contains(&needs) {
                    why.push(format!("it needs 'analyse {needs}' first"));
                }
            }
            ShipAction::Fit(u, id) => {
                let Some(member) = (id as usize).checked_sub(1).and_then(|i| self.roster.get(i)) else {
                    return Some(format!("no unit on the ship has id {id} (the ids are 1, 2 and 3)"));
                };
                let who = format!("the mech of {} [{id}]", member.name);
                if member.upgrades.contains(&u) {
                    return Some(format!("{who} has {u} already"));
                }
                if !self.researched.contains(&u) {
                    why.push(format!("it needs 'research {u}' first"));
                }
                if member.upgrades.len() >= SLOTS {
                    why.push(format!("{who} has no free slot ({SLOTS}/{SLOTS} used: {})", upgrade_keys(&member.upgrades)));
                }
            }
            ShipAction::Launch => {}
        }
        let mut left = self.stock;
        if !left.pay(action.cost()) {
            why.push(format!("it costs {}, and the stock is {}", action.cost().cost_text(), self.stock));
        }
        (!why.is_empty()).then(|| why.join("; "))
    }

    /// All ship actions, legal and locked, in a fixed order with `launch` last. A `fit` of an upgrade
    /// without research is one entry for all units. Empty during an expedition.
    pub fn ship_actions(&self) -> Vec<ShipActionInfo> {
        if self.expedition.is_some() {
            return Vec::new();
        }
        let info = |action: ShipAction, description: String| ShipActionInfo {
            action: action.to_string(),
            cost: action.cost().cost_text(),
            description,
            locked: self.problems(action),
        };
        let mut out: Vec<ShipActionInfo> = Vec::new();
        for a in Analysis::ALL {
            let text = format!("Analyse {}. Unlocks the research: {}.", analysis_name(a), upgrade_keys(&a.unlocks()));
            out.push(info(ShipAction::Analyse(a), text));
        }
        for u in Upgrade::ALL {
            out.push(info(ShipAction::Research(u), format!("Unlocks 'fit {u} <unit id>': {} for one mech.", u.effect())));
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
        let text = format!("Start expedition {} with the squad in the roster.", self.launched + 1);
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

    /// The ship as text: phase, last expedition, stock, analysis, research and roster. With `rules`, also
    /// the rules of the ship.
    pub fn ship_text(&self, rules: bool) -> String {
        let next = self.launched + 1;
        let mut out = format!(
            "SHIP | expeditions finished: {} | the squad is on the ship; 'launch' starts expedition {next}\n",
            self.reports.len()
        );
        out += &match self.reports.last() {
            None => "LAST EXPEDITION: none\n".to_string(),
            Some(r) => {
                let names = |list: &[String]| if list.is_empty() { "none".to_string() } else { list.join(", ") };
                format!(
                    "LAST EXPEDITION: number {}, {} in round {}: {} Back on the ship: {}. Lost: {}. New recruits: {}.\n",
                    r.expedition,
                    r.outcome.to_string().to_uppercase(),
                    r.round,
                    r.reason,
                    names(&r.extracted),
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
        let research: Vec<String> =
            Upgrade::ALL.iter().map(|u| format!("{u} {}", mark(self.researched.contains(u)))).collect();
        out += &format!("RESEARCH: {}\n", research.join(" | "));
        out += "ROSTER (the values at the start of the next expedition)\n";
        for (i, m) in self.roster.iter().enumerate() {
            let s = Game::squad_stats(i, &m.upgrades);
            out += &format!(
                "  [{}] {:<12} max HP {}  damage {}  range {}  speed {}  slots {}/{SLOTS}  upgrades: {}\n",
                i + 1,
                m.name,
                s.max_hp,
                s.damage,
                s.range,
                s.speed,
                m.upgrades.len(),
                upgrade_keys(&m.upgrades)
            );
        }
        if rules {
            let effects: Vec<String> = Upgrade::ALL.iter().map(|u| format!("{u} = {}", u.effect())).collect();
            out += &format!(
                "SHIP RULES: 'launch' starts an expedition with the squad in the roster. Its end (VICTORY, RETREAT or DEFEAT) \
                 brings the campaign back to the ship. VICTORY and RETREAT add the materials of the expedition to the stock; \
                 DEFEAT loses them, but the stock stays. Each analysis and each research works once per campaign. An \
                 analysis unlocks research, and a research unlocks 'fit' of its upgrade. 'fit <key> <unit id>' costs {} and \
                 puts the upgrade on one mech. Each mech has {SLOTS} slots, and each upgrade fits one time on a mech. An \
                 extracted pilot keeps the mech and its upgrades. A dead or turned pilot is lost with the mech and its \
                 upgrades, and a free recruit with a basic mech gets the place, with the same stats and deck. Mutation, \
                 bonuses, new cards and HP loss do not go to the next expedition.\n\
                 UPGRADES: {}.\n",
                FIT_COST.cost_text(),
                effects.join("; ")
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
            .map(|a| json!({ "key": a, "cost": a.cost(), "unlocks": a.unlocks(), "done": self.analysed.contains(a) }))
            .collect();
        let research: Vec<_> = Upgrade::ALL
            .iter()
            .map(|u| {
                json!({
                    "key": u, "cost": research_cost(*u), "effect": u.effect(), "needs_analysis": analysis_for(*u),
                    "done": self.researched.contains(u)
                })
            })
            .collect();
        let roster: Vec<_> = self
            .roster
            .iter()
            .enumerate()
            .map(|(i, m)| {
                let s = Game::squad_stats(i, &m.upgrades);
                json!({
                    "id": i + 1, "name": m.name, "max_hp": s.max_hp, "damage": s.damage, "range": s.range,
                    "speed": s.speed, "max_ap": s.max_ap, "deck": Game::squad_deck(i), "slots": SLOTS,
                    "upgrades": m.upgrades
                })
            })
            .collect();
        json!({
            "phase": "ship",
            "seed": self.seed,
            "expeditions_finished": self.reports.len(),
            "next_expedition": self.launched + 1,
            "stock": self.stock,
            "analysis": analysis,
            "research": research,
            "roster": roster,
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
