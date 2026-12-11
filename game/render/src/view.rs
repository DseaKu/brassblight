//! What the renderer draws, read from the JSON state of `Game::snapshot` (the same state the text
//! mode shows) plus the events and the legal actions. No game rules here.

use brassblight_core::{Action, Card, Game, HitChance, Hex};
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
    pub range: u32,
    pub active: bool,
    pub cards: Option<CardsView>,
    pub statuses: Vec<String>,
}

impl UnitView {
    pub fn is_squad(&self) -> bool {
        self.faction == "squad"
    }

    /// The map label, as in the text mode: the id for squad units, the letter for enemies
    /// (`Blightling a` -> `a`).
    pub fn glyph(&self) -> String {
        if self.is_squad() {
            self.id.to_string()
        } else {
            self.name.rsplit(' ').next().unwrap_or(&self.name).to_string()
        }
    }

    /// `Name [id]`.
    pub fn label(&self) -> String {
        format!("{} [{}]", self.name, self.id)
    }

    /// The sprite id of this unit.
    pub fn sprite_id(&self) -> &'static str {
        if !self.is_squad() {
            return "blightling";
        }
        match self.name.to_lowercase().as_str() {
            "brask" => "brask",
            "cog" => "cog",
            _ => "ada",
        }
    }

    pub fn hand(&self) -> &[Card] {
        self.cards.as_ref().map(|c| c.hand.as_slice()).unwrap_or_default()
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
}

impl HitView {
    /// The same text as the text mode, e.g. `55% to hit (base 75, cover -25)`.
    pub fn describe(&self) -> String {
        HitChance::new(self.base, self.cover, self.flank, self.height, self.distance, self.aim, self.brace).describe()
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
    pub move_to: Option<Hex>,
    pub target: Option<u32>,
    pub in_range: Vec<InRangeView>,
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
    pub terrain: String,
}

/// The JSON state of `Game::snapshot`.
#[derive(Clone, Debug, Deserialize)]
pub struct View {
    pub seed: u64,
    pub round: u32,
    pub outcome: Option<String>,
    pub active_unit: Option<u32>,
    pub turn_order: Vec<u32>,
    pub minerals: u32,
    pub units: Vec<UnitView>,
    pub threats: Vec<ThreatView>,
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

    pub fn terrain(&self, h: Hex) -> Option<&str> {
        self.tiles.iter().find(|t| t.q == h.q && t.r == h.r).map(|t| t.terrain.as_str())
    }

    /// The hexes that are rock.
    pub fn rocks(&self) -> BTreeSet<Hex> {
        self.tiles.iter().filter(|t| t.terrain == "rock").map(|t| Hex::new(t.q, t.r)).collect()
    }

    /// The sprite id of the tile at `h`. Scrub on a hex that was rock at the start (`start_rocks`)
    /// is the rubble of a mined rock (the rules treat it as scrub).
    pub fn tile_sprite_id(&self, h: Hex, start_rocks: &BTreeSet<Hex>) -> &'static str {
        match self.terrain(h) {
            Some("scrub") if start_rocks.contains(&h) => "rubble",
            Some("scrub") => "scrub",
            Some("rock") => "rock",
            Some("ridge") => "ridge",
            _ => "plain",
        }
    }
}

/// The legal actions of the active unit, parsed back from their text.
pub fn legal_actions(game: &Game) -> Vec<Action> {
    game.legal_actions().iter().filter_map(|a| Action::parse(&a.action).ok()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_reads_the_snapshot() {
        let game = Game::new(4);
        let view = View::from_game(&game);
        assert_eq!(view.seed, 4);
        assert_eq!(view.map_radius, Game::MAP_RADIUS);
        assert_eq!(view.units.len(), 6);
        assert_eq!(view.tiles.len(), 127);
        let ada = view.unit(1).unwrap();
        assert_eq!((ada.name.as_str(), ada.glyph(), ada.sprite_id()), ("Ada", "1".to_string(), "ada"));
        assert!(ada.is_squad());
        assert_eq!(ada.hand().len(), 2);
        let a = view.unit(4).unwrap();
        assert_eq!((a.glyph(), a.sprite_id()), ("a".to_string(), "blightling"));
        assert!(a.hand().is_empty());
        assert_eq!(view.unit(2).unwrap().sprite_id(), "brask");
        assert_eq!(view.unit(3).unwrap().sprite_id(), "cog");
        // The active unit and the turn order match the game.
        assert_eq!(view.active().map(|u| u.label()), game.active_label());
        assert!(view.turn_order.contains(&1));
        // Every unit stands on a map hex.
        for u in &view.units {
            assert_eq!(view.unit_at(u.pos).map(|x| x.id), Some(u.id));
            assert_eq!(view.terrain(u.pos), Some(u.terrain.as_str()));
        }
        // One threat per living enemy; the hit text is the core text.
        assert_eq!(view.threats.len(), 3);
        for t in &view.threats {
            if let Some(hit) = t.target_hit() {
                assert!(hit.describe().starts_with(&format!("{}% to hit (base 75", hit.chance)));
            }
        }
    }

    #[test]
    fn rubble_is_mined_rock() {
        // Seed 8: Ada starts next to rock at (1, -1).
        let mut game = Game::new(8);
        let start_rocks = View::from_game(&game).rocks();
        let rock = Hex::new(1, -1);
        assert!(start_rocks.contains(&rock));
        assert_eq!(View::from_game(&game).tile_sprite_id(rock, &start_rocks), "rock");
        game.act(&Action::Mine { at: rock }).unwrap();
        let view = View::from_game(&game);
        assert_eq!(view.terrain(rock), Some("scrub"));
        assert_eq!(view.tile_sprite_id(rock, &start_rocks), "rubble");
        // Other scrub stays scrub.
        let scrub = view.tiles.iter().find(|t| t.terrain == "scrub" && !start_rocks.contains(&Hex::new(t.q, t.r)));
        let scrub = scrub.expect("seed 8 has scrub");
        assert_eq!(view.tile_sprite_id(Hex::new(scrub.q, scrub.r), &start_rocks), "scrub");
    }

    #[test]
    fn legal_actions_round_trip() {
        let game = Game::new(1);
        let parsed = legal_actions(&game);
        assert_eq!(parsed.len(), game.legal_actions().len());
        assert_eq!(parsed.last(), Some(&Action::EndTurn));
    }
}
