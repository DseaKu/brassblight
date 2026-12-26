//! What the renderer draws, read from the JSON state of `Game::snapshot` (the same state the text
//! mode shows) plus the events and the legal actions. No game rules here.

use brassblight_core::cards::ItemUses;
use brassblight_core::game::turned_glyph;
use brassblight_core::track::age_text;
use brassblight_core::vision::DIRECTION_NAMES;
use brassblight_core::{Action, ActionInfo, Bonus, Card, Game, HitChance, Hex, apex, spitter};
use serde::Deserialize;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize)]
pub struct CardsView {
    pub hand: Vec<Card>,
    pub draw_pile: usize,
    pub discard_pile: usize,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UnitView {
    pub id: u32,
    pub name: String,
    /// `squad` or `enemy`.
    pub faction: String,
    pub pos: Hex,
    pub terrain: String,
    pub hp: u32,
    pub max_hp: u32,
    pub ap: u32,
    pub max_ap: u32,
    pub speed: u32,
    #[serde(default)]
    pub damage: u32,
    pub range: u32,
    pub active: bool,
    pub cards: Option<CardsView>,
    pub statuses: Vec<String>,
    /// The personal mutation of a squad unit. `None` for enemies and in older JSON states without it.
    #[serde(default)]
    pub mutation: Option<u32>,
    /// The bonuses that a squad unit can choose from now. `None` for enemies.
    #[serde(default)]
    pub mutation_offer: Option<Vec<Bonus>>,
    /// The key of the mech model. `None` for enemies that were never a squad unit and in older JSON states.
    #[serde(default)]
    pub mech: Option<String>,
    /// The key of the trait of the pilot. `None` without one.
    #[serde(default, rename = "trait")]
    pub skill: Option<String>,
    /// The keys of the perks of this run. `None` for enemies that were never a squad unit and in older JSON
    /// states.
    #[serde(default)]
    pub perks: Option<Vec<String>>,
    /// The one-use items with the uses left. Empty for enemies and in older JSON states without it.
    #[serde(default)]
    pub items: Vec<ItemUses>,
    /// The rounds until a squad unit turns into an enemy without new kills (0 = in this round). `None` for
    /// enemies and in older JSON states without it.
    #[serde(default)]
    pub turns_in: Option<u32>,
}

impl UnitView {
    /// True when the unit has an open mutation offer, also when it is not active.
    pub fn has_offer(&self) -> bool {
        self.mutation_offer.as_ref().is_some_and(|o| !o.is_empty())
    }

    pub fn is_squad(&self) -> bool {
        self.faction == "squad"
    }

    /// True for a turned pilot: a former squad unit that is an enemy now.
    pub fn is_turned(&self) -> bool {
        self.statuses.iter().any(|s| s == "turned")
    }

    /// The map label, as in the text mode: the id for squad units, the letter for enemies
    /// (`Blightling a` -> `a`, `Spitter s` -> `s`), `A` for the apex and `X`, `Y`, `Z` for turned pilots.
    pub fn glyph(&self) -> String {
        if self.is_squad() {
            self.id.to_string()
        } else if let Some(glyph) = turned_glyph(self.id).filter(|_| self.is_turned()) {
            glyph.to_string()
        } else if self.id == apex::APEX_ID {
            apex::APEX_GLYPH.to_string()
        } else {
            self.name.rsplit(' ').next().unwrap_or(&self.name).to_string()
        }
    }

    /// `strider`, or `strider, gunner` for a pilot with a trait. Empty for an enemy without a mech.
    pub fn mech_text(&self) -> String {
        [&self.mech, &self.skill].into_iter().flatten().map(String::as_str).collect::<Vec<_>>().join(", ")
    }

    /// `boiler, barrel`: the perks of this run. Empty without one.
    pub fn perks_text(&self) -> String {
        self.perks.as_ref().map(|p| p.join(", ")).unwrap_or_default()
    }

    /// `2/3`, or `-/3` for a unit that is not active: its AP number has no use before its next turn.
    pub fn ap_text(&self) -> String {
        if self.active { format!("{}/{}", self.ap, self.max_ap) } else { format!("-/{}", self.max_ap) }
    }

    /// `Name [id]`.
    pub fn label(&self) -> String {
        format!("{} [{}]", self.name, self.id)
    }

    /// The sprite id of this unit. Each apex has its own sprite; all Blightlings share one, both Spitters
    /// share one, and all turned pilots share one. A
    /// squad unit with a `rampart` or `ripper` mech has the sprite of the mech. For the other mechs the
    /// id decides, because a recruit has a new name but the same place in the squad.
    pub fn sprite_id(&self) -> &'static str {
        if self.is_turned() {
            return "turned_pilot";
        }
        if !self.is_squad() {
            return match self.name.as_str() {
                "Brassback" => "brassback",
                "Sporemaw" => "sporemaw",
                "Gearhorn" => "gearhorn",
                _ if spitter::glyph(self.id).is_some() => "spitter",
                _ => "blightling",
            };
        }
        squad_sprite(self.mech.as_deref(), self.id)
    }

    pub fn hand(&self) -> &[Card] {
        self.cards.as_ref().map(|c| c.hand.as_slice()).unwrap_or_default()
    }

    /// What the number keys 1-9 play: the cards in the hand, then one entry for each kind of one-use item.
    pub fn playable(&self) -> Vec<Card> {
        self.hand().iter().copied().chain(self.items.iter().map(|i| i.item)).collect()
    }
}

/// The sprite of the mech in this place of the squad (id 1 to 3): `rampart` and `ripper` have their own one, and for the
/// other mechs the place decides.
pub fn squad_sprite(mech: Option<&str>, id: u32) -> &'static str {
    match (mech, id) {
        (Some("rampart"), _) => "rampart",
        (Some("ripper"), _) => "ripper",
        (_, 2) => "brask",
        (_, 3) => "cog",
        _ => "ada",
    }
}

/// The parts of a hit chance, as in the JSON state.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct HitView {
    pub chance: u32,
    pub base: i32,
    pub cover: i32,
    pub flank: i32,
    pub height: i32,
    pub distance: i32,
    pub aim: i32,
    pub brace: i32,
    /// Lens Eye of the attacker. 0 in older JSON states without it.
    #[serde(default)]
    pub mutation: i32,
    /// The lens upgrade of the attacker (a turned pilot keeps it). 0 in older JSON states without it.
    #[serde(default)]
    pub lens: i32,
    /// The trait gunner of the attacker (a turned pilot keeps it). 0 in older JSON states without it.
    #[serde(default)]
    pub gunner: i32,
}

impl HitView {
    /// The same text as the text mode, e.g. `55% to hit (base 75, cover -25)`.
    pub fn describe(&self) -> String {
        HitChance::new(self.base, self.cover, self.flank, self.height, self.distance, self.aim, self.brace)
            .with_mutation(self.mutation)
            .with_lens(self.lens)
            .with_gunner(self.gunner)
            .describe()
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct InRangeView {
    pub unit: u32,
    pub hit_chance: HitView,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ThreatView {
    pub enemy: u32,
    /// A dormant enemy does nothing on its next turn.
    #[serde(default)]
    pub dormant: bool,
    /// The roaming apex does not attack on its next turn.
    #[serde(default)]
    pub roaming: bool,
    pub move_to: Option<Hex>,
    pub target: Option<u32>,
    /// One hit takes all HP of the target. False in older JSON states without it.
    #[serde(default)]
    pub lethal: bool,
    pub in_range: Vec<InRangeView>,
    /// The hex of the steam trap that stops this enemy before it attacks. `None` in older JSON states without it.
    #[serde(default)]
    pub trap: Option<Hex>,
}

impl ThreatView {
    /// The hit chance on the planned target.
    pub fn target_hit(&self) -> Option<HitView> {
        let target = self.target?;
        self.in_range.iter().find(|i| i.unit == target).map(|i| i.hit_chance)
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct TileView {
    pub q: i32,
    pub r: i32,
    /// `None` on unseen tiles; on remembered tiles the terrain the squad last saw.
    #[serde(default)]
    pub terrain: Option<String>,
    /// `unseen`, `remembered` or `visible`.
    pub visibility: String,
    /// A landing-zone hex (always known).
    #[serde(default)]
    pub landing: bool,
}

/// A sign of hidden enemies: the squad unit that senses them, a direction, a distance band and
/// the number of hidden enemies behind the sign.
#[derive(Clone, Debug, Deserialize)]
pub struct SignView {
    pub unit: u32,
    pub direction: String,
    pub band: String,
    /// 0 when the JSON has no `count` (older states); read it as 1.
    #[serde(default)]
    pub count: u32,
    /// Only in the sign of the apex, and only with the ship upgrade seismograph: the exact hex.
    #[serde(default)]
    pub pos: Option<Hex>,
    /// Only in the sign of the apex: it is within the vision range of `unit`, but the terrain hides it.
    #[serde(default)]
    pub blocked: bool,
}

/// The squad-wide blight (mutation clock).
#[derive(Clone, Copy, Debug, Default, Deserialize)]
pub struct BlightView {
    pub level: u32,
    pub limit: u32,
    /// Rounds until the limit (0 at the limit). 0 in older JSON states without it.
    #[serde(default)]
    pub rounds_left: u32,
}

/// The apex monster of the planet: its name, what it does, and its sign while it is alive and out of
/// sight (no position).
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ApexView {
    /// `Brassback`, `Sporemaw` or `Gearhorn`.
    #[serde(default)]
    pub name: String,
    /// `roaming`, `hunting` or `dead`.
    pub state: String,
    #[serde(default)]
    pub sign: Option<SignView>,
}

/// The sprite id of each hex of `View::wreck_marks`.
pub const WRECK_SPRITE: &str = "wreck";

/// A crashed mech. The squad knows its hex and content from the start, also on an unseen hex.
#[derive(Clone, Debug, Deserialize)]
pub struct WreckView {
    pub pos: Hex,
    /// The card that `salvage` gives.
    pub content: Card,
    pub salvaged: bool,
}

/// The sprite id of each hex of `View::pod_marks`.
pub const POD_SPRITE: &str = "blight_pod";

/// A blight pod. The squad knows its hex and its state from the start, also on an unseen hex.
#[derive(Clone, Debug, Deserialize)]
pub struct PodView {
    pub pos: Hex,
    pub absorbed: bool,
}

/// The sprite id of each hex of `View::cache_marks`.
pub const CACHE_SPRITE: &str = "cache";

/// A supply cache. The squad knows its hex and content from the start, also on an unseen hex.
#[derive(Clone, Debug, Deserialize)]
pub struct CacheView {
    pub pos: Hex,
    /// The key of the one-use item or of the perk that `search` gives.
    pub content: String,
    pub searched: bool,
}

/// The sprite id of each hex of `View::trap_marks`.
pub const TRAP_SPRITE: &str = "trap";

/// A steam trap of the squad.
#[derive(Clone, Debug, Deserialize)]
pub struct TrapView {
    pub pos: Hex,
    /// The id of the unit that placed it.
    pub owner: u32,
}

/// The sprite id of each hex of `View::track_marks`.
pub const TRACK_SPRITE: &str = "tracks";

/// A track of the apex as the squad knows it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct TrackView {
    pub pos: Hex,
    /// Where the apex went from this hex: `E`, `NE`, `NW`, `W`, `SW` or `SE`.
    pub direction: String,
    /// The round of the step. 0 means before the landing.
    pub round: u32,
}

impl TrackView {
    /// The angle of the direction on the screen: counter-clockwise in radians, 0 is right (`E`).
    pub fn angle(&self) -> f32 {
        let sector = DIRECTION_NAMES.iter().position(|d| *d == self.direction).unwrap_or(0);
        sector as f32 * std::f32::consts::FRAC_PI_3
    }
}

impl TileView {
    pub fn hex(&self) -> Hex {
        Hex::new(self.q, self.r)
    }
}

/// How a tile is drawn under the fog of war.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fog {
    /// Never seen: not drawn (background).
    Unseen,
    /// Seen before, not in sight now: drawn dimmed.
    Remembered,
    Visible,
}

/// The JSON state of `Game::snapshot`.
#[derive(Clone, Debug, Deserialize)]
pub struct View {
    pub seed: u64,
    pub round: u32,
    pub outcome: Option<String>,
    pub active_unit: Option<u32>,
    /// Unit ids in turn order; `None` for an enemy out of sight.
    pub turn_order: Vec<Option<u32>>,
    pub minerals: u32,
    /// Level 0, limit 0 when the JSON has no `blight` (older states).
    #[serde(default)]
    pub blight: BlightView,
    pub kills: u32,
    pub apex: ApexView,
    pub enemies_remaining: u32,
    pub hidden_enemies: u32,
    pub extracted: Vec<u32>,
    /// The units that left with the escape device. Empty when the JSON has no `escaped` (older states).
    #[serde(default)]
    pub escaped: Vec<u32>,
    /// Squad units and the enemies in sight.
    pub units: Vec<UnitView>,
    pub threats: Vec<ThreatView>,
    /// Signs of hidden enemies nearby (no positions).
    pub signs: Vec<SignView>,
    /// Empty when the JSON has no `wrecks` (older states).
    #[serde(default)]
    pub wrecks: Vec<WreckView>,
    /// Empty when the JSON has no `caches` (older states).
    #[serde(default)]
    pub caches: Vec<CacheView>,
    /// Empty when the JSON has no `pods` (older states).
    #[serde(default)]
    pub pods: Vec<PodView>,
    /// The steam traps on the map. Empty when the JSON has no `traps` (older states).
    #[serde(default)]
    pub traps: Vec<TrapView>,
    /// The known tracks of the apex, the newest first. Empty when the JSON has no `tracks` (older states).
    #[serde(default)]
    pub tracks: Vec<TrackView>,
    pub map_radius: i32,
    pub tiles: Vec<TileView>,
}

impl View {
    pub fn from_game(game: &Game) -> View {
        serde_json::from_value(game.snapshot()).expect("the snapshot has the fields of View")
    }

    pub fn unit(&self, id: u32) -> Option<&UnitView> {
        self.units.iter().find(|u| u.id == id)
    }

    pub fn unit_at(&self, h: Hex) -> Option<&UnitView> {
        self.units.iter().find(|u| u.pos == h)
    }

    pub fn active(&self) -> Option<&UnitView> {
        self.active_unit.and_then(|id| self.unit(id))
    }

    pub fn tile(&self, h: Hex) -> Option<&TileView> {
        self.tiles.iter().find(|t| t.q == h.q && t.r == h.r)
    }

    /// True for a hex of the map (seen or not).
    pub fn on_map(&self, h: Hex) -> bool {
        self.tile(h).is_some()
    }

    /// The terrain the squad knows at `h`: `None` off the map and on unseen hexes.
    pub fn terrain(&self, h: Hex) -> Option<&str> {
        self.tile(h).and_then(|t| t.terrain.as_deref())
    }

    /// How the tile at `h` is drawn under the fog (`Unseen` off the map too).
    pub fn fog(&self, h: Hex) -> Fog {
        match self.tile(h).map(|t| t.visibility.as_str()) {
            Some("visible") => Fog::Visible,
            Some("remembered") => Fog::Remembered,
            _ => Fog::Unseen,
        }
    }

    /// True on a landing-zone hex.
    pub fn is_landing(&self, h: Hex) -> bool {
        self.tile(h).is_some_and(|t| t.landing)
    }

    /// The hexes that show the sprite `WRECK_SPRITE` (the glyph `W` in the text mode): each wreck that is
    /// not salvaged, also on an unseen hex, without a unit in sight on it.
    pub fn wreck_marks(&self) -> Vec<Hex> {
        self.wrecks.iter().filter(|w| !w.salvaged && self.unit_at(w.pos).is_none()).map(|w| w.pos).collect()
    }

    /// The hexes that show the sprite `CACHE_SPRITE` (the glyph `C` in the text mode): each supply cache that
    /// is not searched, also on an unseen hex, without a unit in sight on it.
    pub fn cache_marks(&self) -> Vec<Hex> {
        self.caches.iter().filter(|c| !c.searched && self.unit_at(c.pos).is_none()).map(|c| c.pos).collect()
    }

    /// The hexes that show the sprite `POD_SPRITE` (the glyph `*` in the text mode): each full blight pod that
    /// has no visible unit on it.
    pub fn pod_marks(&self) -> Vec<Hex> {
        self.pods.iter().filter(|p| !p.absorbed && self.unit_at(p.pos).is_none()).map(|p| p.pos).collect()
    }

    /// The hexes that show the sprite `TRAP_SPRITE` (the glyph `T` in the text mode): each steam trap without a
    /// unit in sight on it.
    pub fn trap_marks(&self) -> Vec<Hex> {
        self.traps.iter().map(|t| t.pos).filter(|h| self.unit_at(*h).is_none()).collect()
    }

    /// The hexes that show the sprite `TRACK_SPRITE`, each with the angle of its direction (`TrackView::angle`): each
    /// known track of the apex. Units and other objects are above it.
    pub fn track_marks(&self) -> Vec<(Hex, f32)> {
        self.tracks.iter().map(|t| (t.pos, t.angle())).collect()
    }

    /// `Tracks: the Brassback went NE, 2 rounds ago` for a hex with a known track.
    pub fn track_text(&self, h: Hex) -> Option<String> {
        let t = self.tracks.iter().find(|t| t.pos == h)?;
        Some(format!("Tracks: the {} went {}, {}", self.apex.name, t.direction, age_text(t.round, self.round)))
    }

    /// The hexes known to be rock (seen or remembered).
    pub fn rocks(&self) -> BTreeSet<Hex> {
        self.tiles.iter().filter(|t| t.terrain.as_deref() == Some("rock")).map(TileView::hex).collect()
    }

    /// The sprite id of the tile at `h`. Scrub on a hex that the squad saw as rock (`known_rocks`)
    /// is a mined rock: it gets its own sprite, but the rules treat it as scrub.
    pub fn tile_sprite_id(&self, h: Hex, known_rocks: &BTreeSet<Hex>) -> &'static str {
        match self.terrain(h) {
            Some("scrub") if known_rocks.contains(&h) => "rubble",
            Some("scrub") => "scrub",
            Some("rock") => "rock",
            Some("ridge") => "ridge",
            _ => "plain",
        }
    }
}

/// The legal actions of the active unit, parsed back from their text.
pub fn legal_actions(game: &Game) -> Vec<Action> {
    actions_of(&game.legal_actions())
}

/// The actions of a list that `Game::legal_actions` gave, in the same order.
pub fn actions_of(infos: &[ActionInfo]) -> Vec<Action> {
    infos.iter().filter_map(|a| Action::parse(&a.action).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use brassblight_core::HexMap;

    #[test]
    fn view_reads_the_snapshot() {
        let game = Game::new(4);
        let view = View::from_game(&game);
        assert_eq!(view.seed, 4);
        assert_eq!(view.map_radius, Game::MAP_RADIUS);
        assert_eq!(view.tiles.len(), HexMap::hex_count(Game::MAP_RADIUS));
        // At the start every enemy is far away and out of sight: only the squad is listed.
        assert_eq!(view.units.len(), 3);
        // Six Blightlings, two Spitters and the Brassback.
        assert_eq!((view.enemies_remaining, view.hidden_enemies, view.kills), (9, 9, 0));
        assert_eq!(view.apex.state, "roaming");
        let sign = view.apex.sign.as_ref().expect("a sign of the hidden Brassback");
        assert!(view.unit(sign.unit).is_some_and(UnitView::is_squad), "{sign:?}");
        assert!(view.extracted.is_empty());
        let ada = view.unit(1).unwrap();
        assert_eq!((ada.name.as_str(), ada.glyph(), ada.sprite_id()), ("Ada", "1".to_string(), "ada"));
        assert!(ada.is_squad());
        assert_eq!(ada.hand().len(), 2);
        assert_eq!(view.unit(2).unwrap().sprite_id(), "brask");
        assert_eq!(view.unit(3).unwrap().sprite_id(), "cog");
        assert!(view.unit(4).is_none());
        // The active unit and the turn order match the game; hidden enemies are `None`.
        assert_eq!(view.active().map(|u| u.label()), game.active_label());
        assert_eq!(view.turn_order.len(), 12);
        assert!(view.turn_order.contains(&Some(1)));
        assert_eq!(view.turn_order.iter().filter(|x| x.is_none()).count(), 9);
        // Every unit stands on a visible map hex.
        for u in &view.units {
            assert_eq!(view.unit_at(u.pos).map(|x| x.id), Some(u.id));
            assert_eq!(view.terrain(u.pos), Some(u.terrain.as_str()));
            assert_eq!(view.fog(u.pos), Fog::Visible);
            assert!(view.is_landing(u.pos));
        }
        // Fog: unseen tiles have no terrain; the landing zone is marked.
        assert!(view.tiles.iter().any(|t| t.visibility == "unseen" && t.terrain.is_none()));
        assert_eq!(view.tiles.iter().filter(|t| t.landing).count(), 12);
        let far = Hex::new(Game::MAP_RADIUS, 0);
        assert!(view.on_map(far));
        assert_eq!((view.fog(far), view.terrain(far)), (Fog::Unseen, None));
        assert!(!view.on_map(Hex::new(40, 0)));
        // No enemy in sight: no threats.
        assert!(view.threats.is_empty());
    }

    #[test]
    fn view_shows_enemies_in_sight() {
        // Seed 1: walk Ada out until an enemy comes into sight (moves only, ends of turn between).
        let mut game = Game::new(1);
        let mut found = None;
        for _ in 0..200 {
            let view = View::from_game(&game);
            if let Some(e) = view.units.iter().find(|u| !u.is_squad()) {
                found = Some(e.clone());
                break;
            }
            // The first legal move that ends farther from (0, 0), else end the turn.
            let here = view.active().unwrap().pos;
            let action = legal_actions(&game)
                .into_iter()
                .find(|a| matches!(a, Action::Move { to } if to.distance(Hex::new(0, 0)) > here.distance(Hex::new(0, 0))))
                .unwrap_or(Action::EndTurn);
            game.act(&action).unwrap();
        }
        let e = found.expect("an enemy comes into sight");
        let view = View::from_game(&game);
        // A Blightling or a Spitter: the glyph and the sprite belong together.
        let glyphs = match e.sprite_id() {
            "blightling" => ["a", "b", "c", "d", "e", "f"].as_slice(),
            "spitter" => ["s", "t"].as_slice(),
            other => panic!("{other}"),
        };
        assert!(glyphs.contains(&e.glyph().as_str()), "{}", e.label());
        assert!(e.hand().is_empty());
        assert_eq!(view.fog(e.pos), Fog::Visible);
        assert!(view.turn_order.contains(&Some(e.id)));
        // One threat per enemy in sight; the hit text is the core text.
        assert!(view.threats.iter().any(|t| t.enemy == e.id));
        for t in &view.threats {
            if let Some(hit) = t.target_hit() {
                assert!(hit.describe().starts_with(&format!("{}% to hit (base 75", hit.chance)));
            }
        }
    }

    #[test]
    fn each_apex_has_the_glyph_of_the_text_mode_and_its_own_sprite() {
        // The squad unit Ada as a template for the enemy entry.
        let mut unit = Game::new(1).snapshot()["units"][0].clone();
        (unit["id"], unit["faction"]) = (10.into(), "enemy".into());
        let mut unit: UnitView = serde_json::from_value(unit).unwrap();
        for (planet, sprite) in brassblight_core::Planet::ALL.into_iter().zip(["brassback", "sporemaw", "gearhorn"]) {
            unit.name = planet.apex().name.to_string();
            let label = format!("{} [10]", unit.name);
            assert_eq!((unit.glyph(), unit.label(), unit.sprite_id()), ("A".into(), label, sprite));
            assert!(brassblight_sprites::sprite(sprite).is_some(), "{sprite}");
        }
        (unit.id, unit.name) = (4, "Blightling a".into());
        assert_eq!((unit.glyph().as_str(), unit.sprite_id()), ("a", "blightling"));
        // Both Spitters have one sprite, and the glyphs of the text mode.
        for (id, name, glyph, _) in brassblight_core::spitter::SPITTERS {
            (unit.id, unit.name) = (id, name.into());
            assert_eq!((unit.glyph(), unit.sprite_id()), (glyph.to_string(), "spitter"));
        }
        assert!(brassblight_sprites::sprite("spitter").is_some());
    }

    #[test]
    fn a_rampart_and_a_ripper_have_their_own_sprite() {
        // In each place of the squad; each other mech keeps the sprite of the place.
        for (id, place) in [(1, "ada"), (2, "brask"), (3, "cog")] {
            for model in brassblight_core::Model::ALL {
                let mut squad = Game::basic_squad();
                squad[id as usize - 1].model = model;
                let game = Game::on_planet(1, brassblight_core::Planet::Rustmoor, &squad);
                let key = model.key();
                let expected = if ["rampart", "ripper"].contains(&key) { key } else { place };
                let sprite = View::from_game(&game).unit(id).unwrap().sprite_id();
                assert_eq!(sprite, expected, "{id} {key}");
                assert!(brassblight_sprites::sprite(sprite).is_some(), "{sprite}");
            }
        }
    }

    #[test]
    fn a_turned_pilot_has_its_own_sprite_and_the_glyph_of_the_text_mode() {
        let snap = Game::new(1).snapshot();
        for (i, (name, glyph)) in [("Ada", "X"), ("Brask", "Y"), ("Cog", "Z")].into_iter().enumerate() {
            let mut unit = snap["units"].as_array().unwrap().iter().find(|u| u["name"] == name).unwrap().clone();
            assert_eq!(unit["id"], i + 1);
            (unit["name"], unit["faction"]) = (format!("Turned {name}").into(), "enemy".into());
            unit["statuses"] = serde_json::json!(["hunting", "turned"]);
            (unit["cards"], unit["mutation"]) = (serde_json::Value::Null, serde_json::Value::Null);
            let mut unit: UnitView = serde_json::from_value(unit).unwrap();
            assert!(unit.is_turned() && !unit.is_squad());
            assert_eq!((unit.glyph().as_str(), unit.sprite_id()), (glyph, "turned_pilot"));
            // The mech makes no difference.
            unit.mech = Some("ripper".to_string());
            assert_eq!(unit.sprite_id(), "turned_pilot");
            assert_eq!(unit.label(), format!("Turned {name} [{}]", i + 1));
        }
        assert!(!View::from_game(&Game::new(1)).unit(1).unwrap().is_turned());
    }

    #[test]
    fn a_recruit_has_the_sprite_of_the_place() {
        let mut brask = View::from_game(&Game::new(1)).unit(2).unwrap().clone();
        brask.name = "Tilda".to_string();
        assert_eq!(brask.sprite_id(), "brask");
    }

    #[test]
    fn the_hit_text_of_a_turned_pilot_has_the_lens_and_gunner_parts() {
        let hit = HitChance::new(75, 0, 0, 0, -30, 0, 0).with_mutation(10).with_lens(5).with_gunner(5);
        let view: HitView = serde_json::from_value(serde_json::to_value(hit).unwrap()).unwrap();
        assert_eq!(view.describe(), hit.describe());
        assert!(view.describe().contains("lens +5, gunner +5"));
    }

    #[test]
    fn wrecks_have_a_mark_until_salvaged() {
        let game = Game::new(1);
        let mut view = View::from_game(&game);
        let hexes: Vec<Hex> = game.wrecks().iter().map(|w| w.pos).collect();
        assert_eq!(hexes.len(), 3);
        assert_eq!(view.wreck_marks(), hexes, "also on unseen hexes");
        assert!(hexes.iter().any(|h| view.fog(*h) == Fog::Unseen));
        assert!(view.wrecks.iter().zip(game.wrecks()).all(|(v, w)| v.content == w.content));
        // A unit on the wreck hides the mark; a salvaged wreck has none.
        view.units[0].pos = hexes[0];
        view.wrecks[1].salvaged = true;
        assert_eq!(view.wreck_marks(), [hexes[2]]);
        // An older JSON state without `wrecks` still reads.
        let mut json = game.snapshot();
        json.as_object_mut().unwrap().remove("wrecks");
        let view: View = serde_json::from_value(json).unwrap();
        assert!(view.wreck_marks().is_empty());
    }

    #[test]
    fn pods_have_a_mark_until_absorbed() {
        let game = Game::new(1);
        let mut view = View::from_game(&game);
        let hexes: Vec<Hex> = game.pods().iter().map(|p| p.pos).collect();
        assert_eq!(view.pod_marks(), hexes, "also on unseen hexes");
        assert!(brassblight_sprites::sprite(POD_SPRITE).is_some());
        // A unit on the pod hides the mark; an empty pod has none.
        view.units[0].pos = hexes[0];
        view.pods[1].absorbed = true;
        assert_eq!(view.pod_marks(), hexes[2..]);
        // An older JSON state without `pods` still reads.
        let mut json = game.snapshot();
        json.as_object_mut().unwrap().remove("pods");
        let view: View = serde_json::from_value(json).unwrap();
        assert!(view.pod_marks().is_empty());
    }

    #[test]
    fn caches_have_a_mark_until_searched() {
        let game = Game::new(1);
        let mut view = View::from_game(&game);
        let hexes: Vec<Hex> = game.caches().iter().map(|c| c.pos).collect();
        assert_eq!(hexes.len(), 4);
        assert_eq!(view.cache_marks(), hexes, "also on unseen hexes");
        assert!(view.caches.iter().zip(game.caches()).all(|(v, c)| v.content == c.content.key()));
        assert!(brassblight_sprites::sprite(CACHE_SPRITE).is_some());
        // A unit on the cache hides the mark; a searched cache has none.
        view.units[0].pos = hexes[0];
        view.caches[1].searched = true;
        assert_eq!(view.cache_marks(), hexes[2..]);
        // An older JSON state without `caches` still reads.
        let mut json = game.snapshot();
        json.as_object_mut().unwrap().remove("caches");
        let view: View = serde_json::from_value(json).unwrap();
        assert!(view.cache_marks().is_empty());
    }

    #[test]
    fn traps_have_a_mark() {
        let mut json = Game::new(1).snapshot();
        assert_eq!(json["traps"], serde_json::json!([]));
        json["traps"] = serde_json::json!([
            { "pos": { "q": 5, "r": -2 }, "owner": 1 },
            { "pos": { "q": 4, "r": 0 }, "owner": 2 }
        ]);
        let mut view: View = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(view.trap_marks(), [Hex::new(5, -2), Hex::new(4, 0)]);
        assert_eq!(view.traps[1].owner, 2);
        assert!(brassblight_sprites::sprite(TRAP_SPRITE).is_some());
        // A unit on the trap hides the mark.
        view.units[0].pos = Hex::new(5, -2);
        assert_eq!(view.trap_marks(), [Hex::new(4, 0)]);
        // An older JSON state without `traps` still reads.
        json.as_object_mut().unwrap().remove("traps");
        let view: View = serde_json::from_value(json).unwrap();
        assert!(view.trap_marks().is_empty());
    }

    #[test]
    fn mined_rock_has_its_own_sprite() {
        // A map with a rock next to Ada after her first step; the known rocks come from the view.
        let (mut game, rock) = (1..=50)
            .find_map(|seed| {
                let mut game = Game::new(seed);
                let rocks = View::from_game(&game).rocks();
                let step = legal_actions(&game).into_iter().find_map(|a| match a {
                    Action::Move { to } => to.neighbors().into_iter().find(|n| rocks.contains(n)).map(|r| (to, r)),
                    _ => None,
                })?;
                game.act(&Action::Move { to: step.0 }).unwrap();
                Some((game, step.1))
            })
            .expect("a seed with a rock next to one of Ada's moves");
        let known_rocks = View::from_game(&game).rocks();
        assert!(known_rocks.contains(&rock));
        assert_eq!(View::from_game(&game).tile_sprite_id(rock, &known_rocks), "rock");
        game.act(&Action::Mine { at: rock }).unwrap();
        let view = View::from_game(&game);
        assert_eq!(view.terrain(rock), Some("scrub"));
        assert_eq!(view.tile_sprite_id(rock, &known_rocks), "rubble");
        // Other scrub stays scrub; unseen hexes are plain (never drawn).
        let scrub = view.tiles.iter().find(|t| t.terrain.as_deref() == Some("scrub") && !known_rocks.contains(&t.hex()));
        let scrub = scrub.expect("some scrub in sight");
        assert_eq!(view.tile_sprite_id(scrub.hex(), &known_rocks), "scrub");
    }

    #[test]
    fn legal_actions_round_trip() {
        let game = Game::new(1);
        let parsed = legal_actions(&game);
        assert_eq!(parsed.len(), game.legal_actions().len());
        assert_eq!(parsed.last(), Some(&Action::EndTurn));
    }
}
