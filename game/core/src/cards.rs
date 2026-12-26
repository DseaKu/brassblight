//! Cards: extra actions that cost AP (design §3.3). Each squad unit has its own deck with a
//! draw pile, a hand and a discard pile. Enemies have no deck.
//!
//! - **Aim:** the unit's next attack, jab or harpoon in this turn gets `AIM_BONUS` to hit. Legal only
//!   with an enemy in sight and enough AP for a hit after it (`Deck::aim_min_ap`).
//! - **Brace:** attacks on the unit get `BRACE_MODIFIER` to hit until its next turn starts.
//! - **Jab:** an attack on an adjacent enemy for `JAB_DAMAGE`, with the normal hit chance.
//! - **Harpoon** (only from a wreck): an attack on an enemy in sight within `HARPOON_RANGE` hexes for
//!   `HARPOON_DAMAGE`, with the normal hit chance. It ignores the carapace of the apex.
//! - **Patch** (only from a wreck): `PATCH_HP` HP for the unit itself or an adjacent squad unit.
//! - **Surge** (one-use item from a supply cache): `SURGE_AP` AP for the unit in this turn.
//! - **Trap** (one-use item from a supply cache): a steam trap on an adjacent hex. The first enemy that
//!   completes a move to the hex or next to it takes `TRAP_DAMAGE` and its turn ends (`Action::PlaceTrap`).
//! - **Leap** (only from the mech upgrade springs): the unit jumps to a free hex exactly `LEAP_DISTANCE` hexes
//!   away, also over a rock, a ridge or a unit (`Action::Leap`).
//!
//! At the start of its turn a squad unit draws until its hand holds `HAND_SIZE` cards. When the
//! draw pile is empty, the discard pile is shuffled into a new draw pile. A played card goes to
//! the discard pile. At the end of its turn the unit discards all unplayed cards when an awake
//! enemy in sight is within `DISCARD_RANGE` of it (a dormant enemy does not count); otherwise it
//! keeps them, and the next draw only tops the hand up to `HAND_SIZE` (walking and scouting turns do
//! not burn the deck). It also keeps them when an enemy came near or woke during its turn
//! and fewer AP than an attack costs are left.
//!
//! Surge and Trap are one-use items (`Card::is_item`). A unit plays them like cards, but they are in
//! `Deck::items` and never in a pile: no rule discards them, and they do not count for the hand limit.
//! Each play removes one use.

use crate::game::Action;
use crate::rng::Rng;
use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::fmt;

/// To-hit bonus of Aim, in percent.
pub const AIM_BONUS: i32 = 20;
/// To-hit modifier of attacks on a braced unit, in percent.
pub const BRACE_MODIFIER: i32 = -20;
/// Damage of a Jab.
pub const JAB_DAMAGE: u32 = 1;
/// Damage of a Harpoon hit, also on the apex.
pub const HARPOON_DAMAGE: u32 = 4;
/// The farthest hex distance of a Harpoon.
pub const HARPOON_RANGE: u32 = 3;
/// HP that a Patch gives, up to the max HP of the target.
pub const PATCH_HP: u32 = 4;
/// The AP a unit needs to play Aim: for the card and for an attack after it.
pub const AIM_ATTACK_AP: u32 = CARD_AP + Action::ATTACK_AP;
/// The AP a unit with a jab or harpoon in the hand needs to play Aim: for the card and for this second card.
pub const AIM_CARD_AP: u32 = 2 * CARD_AP;
/// AP that a Surge gives in this turn. The AP can be above the max AP of the unit.
pub const SURGE_AP: u32 = 2;
/// Damage of a steam trap, also on the apex: a trap ignores the carapace.
pub const TRAP_DAMAGE: u32 = 6;
/// The hex distance of a Leap.
pub const LEAP_DISTANCE: i32 = 2;
/// A unit draws up to this many cards at the start of its turn.
pub const HAND_SIZE: usize = 2;
/// An awake enemy in sight of the squad makes a unit discard its hand at the end of its turn only when
/// it is at most this many hexes from this unit.
pub const DISCARD_RANGE: i32 = 6;
/// AP cost of every card.
pub const CARD_AP: u32 = 1;
/// Where a Harpoon and a Patch come from, and where a unit can play them.
pub const WRECK_CARD_TEXT: &str = "You get this card only from a wreck. You can play it on any hex.";
/// What a Surge and a Trap are, where they come from, and where a unit can play them.
pub const ITEM_TEXT: &str = "This is a one-use item from a supply cache, not a card in the hand. You can play it from any hex.";
/// Which enemies are not awake (`Game::awake_enemies_in_sight`), for the rules about the hand and `repair`.
pub const AWAKE_RULE: &str = "A dormant enemy and a roaming apex are not awake.";
/// How the piles of a deck cycle. Players see it at the end of the `CARDS:` line.
pub const DECK_CYCLE_TEXT: &str = "At the end of its turn a unit discards all unplayed cards if an awake enemy in \
     sight is 6 hexes or less from it; otherwise it keeps them and next turn only \
     draws up to the hand size. A dormant enemy and a roaming apex are not awake. It also keeps them when an enemy came near or woke during its turn and too few AP \
     are left for an attack. \
     A played card goes to the discard pile. \
     When the draw pile is empty, the discard pile is shuffled into a new draw pile.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Card {
    Aim,
    Brace,
    Jab,
    Harpoon,
    Patch,
    Surge,
    Trap,
    Leap,
}

/// Starting deck of Ada [1]: aim x3, jab x2, brace x1.
pub const ADA_DECK: [Card; 6] = [Card::Aim, Card::Aim, Card::Aim, Card::Jab, Card::Jab, Card::Brace];
/// Starting deck of Brask [2]: brace x3, jab x2, aim x1.
pub const BRASK_DECK: [Card; 6] = [Card::Brace, Card::Brace, Card::Brace, Card::Jab, Card::Jab, Card::Aim];
/// Starting deck of Cog [3]: aim x2, jab x2, brace x2.
pub const COG_DECK: [Card; 6] = [Card::Aim, Card::Aim, Card::Jab, Card::Jab, Card::Brace, Card::Brace];

impl Card {
    /// All card kinds, in enum order.
    pub const ALL: [Card; 8] =
        [Card::Aim, Card::Brace, Card::Jab, Card::Harpoon, Card::Patch, Card::Surge, Card::Trap, Card::Leap];

    /// The text key, as in `play aim`.
    pub fn key(self) -> &'static str {
        match self {
            Card::Aim => "aim",
            Card::Brace => "brace",
            Card::Jab => "jab",
            Card::Harpoon => "harpoon",
            Card::Patch => "patch",
            Card::Surge => "surge",
            Card::Trap => "trap",
            Card::Leap => "leap",
        }
    }

    /// The display name, as in `Ada plays Aim`.
    pub fn name(self) -> &'static str {
        match self {
            Card::Aim => "Aim",
            Card::Brace => "Brace",
            Card::Jab => "Jab",
            Card::Harpoon => "Harpoon",
            Card::Patch => "Patch",
            Card::Surge => "Surge",
            Card::Trap => "Trap",
            Card::Leap => "Leap",
        }
    }

    pub fn ap_cost(self) -> u32 {
        CARD_AP
    }

    /// True for a one-use item (Surge and Trap): it is in `Deck::items` and never in the hand.
    pub fn is_item(self) -> bool {
        matches!(self, Card::Surge | Card::Trap)
    }

    /// Jab, Harpoon and Patch need a target unit id. Trap and Leap need a target hex (`needs_hex`). The
    /// other cards take no target.
    pub fn needs_target(self) -> bool {
        matches!(self, Card::Jab | Card::Harpoon | Card::Patch)
    }

    /// Trap and Leap need a target hex. They have their own actions (`Action::PlaceTrap`, `Action::Leap`).
    pub fn needs_hex(self) -> bool {
        matches!(self, Card::Trap | Card::Leap)
    }

    /// True for a card whose effect needs a later attack of the unit in the same turn (Aim). The other cards
    /// do not.
    pub fn needs_later_attack(self) -> bool {
        self == Card::Aim
    }

    /// One line: key, AP cost and effect.
    pub fn rules_text(self) -> String {
        let cost = self.ap_cost();
        match self {
            Card::Aim => format!(
                "aim ({cost} AP): +{AIM_BONUS} to hit on the next attack, jab or harpoon of this unit in this turn; \
                 only with an enemy in sight and {AIM_ATTACK_AP} AP or more ({AIM_CARD_AP} AP or more with a jab or \
                 harpoon in the hand)."
            ),
            Card::Brace => {
                format!("brace ({cost} AP): attacks on this unit get {BRACE_MODIFIER} to hit until its next turn starts.")
            }
            Card::Jab => format!(
                "jab <unit id> ({cost} AP): attack an adjacent enemy for {JAB_DAMAGE} damage with the normal hit chance."
            ),
            Card::Harpoon => format!(
                "harpoon <unit id> ({cost} AP): attack an enemy in sight within {HARPOON_RANGE} hexes for \
                 {HARPOON_DAMAGE} damage with the normal hit chance; it ignores the carapace. {WRECK_CARD_TEXT}"
            ),
            Card::Patch => format!(
                "patch <unit id> ({cost} AP): {PATCH_HP:+} HP, up to max HP, for this unit or an adjacent squad unit \
                 with less than max HP. {WRECK_CARD_TEXT}"
            ),
            Card::Surge => format!(
                "surge ({cost} AP): {} in this turn (also above its max AP). {ITEM_TEXT}",
                surge_text()
            ),
            Card::Trap => format!(
                "trap <q> <r> ({cost} AP): place a steam trap on an adjacent passable hex without a unit and without a \
                 trap; the first enemy that completes a move to this hex or to a hex next to it takes {TRAP_DAMAGE} \
                 damage (a trap ignores the carapace), loses all its AP and ends its turn. {ITEM_TEXT}"
            ),
            Card::Leap => format!(
                "leap <q> <r> ({cost} AP): jump to a hex exactly {LEAP_DISTANCE} hexes away that the squad has seen; it must \
                 be passable, free and not a ridge; the hex between can be a rock, a ridge or a unit; you get this card \
                 only from the mech upgrade springs."
            ),
        }
    }

    pub fn from_key(key: &str) -> Option<Card> {
        Card::ALL.into_iter().find(|c| c.key() == key)
    }

    /// `aim, brace, jab, harpoon, patch, surge, trap, leap`
    pub fn all_keys() -> String {
        Card::ALL.map(Card::key).join(", ")
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.key())
    }
}

/// `this unit gets 2 AP (net +1 AP after the cost)`: what a Surge does.
pub fn surge_text() -> String {
    let net = SURGE_AP as i32 - Card::Surge.ap_cost() as i32;
    format!("this unit gets {SURGE_AP} AP (net {net:+} AP after the cost)")
}

/// `aim, jab` for a list of cards, `empty` for no cards.
pub fn card_keys(cards: &[Card]) -> String {
    if cards.is_empty() {
        return "empty".to_string();
    }
    cards.iter().map(|c| c.key()).collect::<Vec<_>>().join(", ")
}

/// The uses that a unit has of one kind of item, as in the JSON state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemUses {
    pub item: Card,
    pub uses: usize,
}

/// `surge x2, trap x1` for a list of items, `none` for no items.
pub fn item_text(items: &[ItemUses]) -> String {
    if items.is_empty() {
        return "none".to_string();
    }
    items.iter().map(|i| format!("{} x{}", i.item, i.uses)).collect::<Vec<_>>().join(", ")
}

/// The cards, items and card statuses of one squad unit.
#[derive(Component, Clone, Debug, Default, PartialEq, Eq)]
pub struct Deck {
    /// The next card to draw is `draw[0]`. The order is hidden from players.
    pub draw: Vec<Card>,
    pub hand: Vec<Card>,
    pub discard: Vec<Card>,
    /// The one-use items, one entry for each use. They are in no pile (`Card::is_item`).
    pub items: Vec<Card>,
    /// Aim was played: the next attack, jab or harpoon of this unit gets `AIM_BONUS`. Ends with the
    /// turn.
    pub aimed: bool,
    /// Brace was played: attacks on this unit get `BRACE_MODIFIER`. Ends when its next turn starts.
    pub braced: bool,
}

/// What happened while a hand was refilled.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Refill {
    /// For each reshuffle: the number of discarded cards that became the new draw pile.
    pub reshuffled: Vec<usize>,
    /// The cards drawn, in order.
    pub drawn: Vec<Card>,
}

impl Deck {
    /// A deck with all `cards` in the draw pile, in the given order (not shuffled).
    pub fn new(cards: &[Card]) -> Self {
        Self { draw: cards.to_vec(), ..Self::default() }
    }

    /// Draws until the hand holds `HAND_SIZE` cards. When the draw pile is empty, the discard
    /// pile is shuffled with `rng` into a new draw pile. Stops when both piles are empty.
    pub fn refill(&mut self, rng: &mut Rng) -> Refill {
        let mut out = Refill::default();
        while self.hand.len() < HAND_SIZE {
            if self.draw.is_empty() {
                if self.discard.is_empty() {
                    break;
                }
                out.reshuffled.push(self.discard.len());
                self.draw.append(&mut self.discard);
                rng.shuffle(&mut self.draw);
            }
            let card = self.draw.remove(0);
            self.hand.push(card);
            out.drawn.push(card);
        }
        out
    }

    /// Moves one `card` from the hand to the discard pile. Returns false if it is not in the hand.
    pub fn discard_from_hand(&mut self, card: Card) -> bool {
        let Some(i) = self.hand.iter().position(|c| *c == card) else {
            return false;
        };
        self.hand.remove(i);
        self.discard.push(card);
        true
    }

    /// Moves the cards beyond `HAND_SIZE` (the last ones) from the hand to the discard pile and
    /// returns them, so the hand never holds more than `HAND_SIZE` cards.
    pub fn discard_over_limit(&mut self) -> Vec<Card> {
        let extra = self.hand.split_off(self.hand.len().min(HAND_SIZE));
        self.discard.extend_from_slice(&extra);
        extra
    }

    /// Moves every card from the hand to the discard pile, in hand order, and returns the moved
    /// cards. An empty hand returns an empty `Vec`.
    pub fn discard_hand(&mut self) -> Vec<Card> {
        let cards = std::mem::take(&mut self.hand);
        self.discard.extend_from_slice(&cards);
        cards
    }

    /// The items with their uses, one entry for each kind, in enum order.
    pub fn item_uses(&self) -> Vec<ItemUses> {
        let uses = |item: Card| self.items.iter().filter(|c| **c == item).count();
        Card::ALL.into_iter().map(|item| ItemUses { item, uses: uses(item) }).filter(|i| i.uses > 0).collect()
    }

    /// True when the unit can play `card`: an item with a use left, or a card in the hand.
    pub fn holds(&self, card: Card) -> bool {
        if card.is_item() { self.items.contains(&card) } else { self.hand.contains(&card) }
    }

    /// The card in the hand that can use an Aim for `CARD_AP` AP: a jab, else a harpoon.
    pub fn aim_card(&self) -> Option<Card> {
        [Card::Jab, Card::Harpoon].into_iter().find(|c| self.hand.contains(c))
    }

    /// The AP the unit needs to play Aim, so that it can pay for a hit after it. The one rule for the legal actions,
    /// the reasons and the notes.
    pub fn aim_min_ap(&self) -> u32 {
        if self.aim_card().is_some() { AIM_CARD_AP } else { AIM_ATTACK_AP }
    }

    /// Takes a played `card` away: one use of an item, or a card of the hand (to the discard pile).
    /// Returns false if the unit does not have it.
    pub fn use_up(&mut self, card: Card) -> bool {
        if !card.is_item() {
            return self.discard_from_hand(card);
        }
        let Some(i) = self.items.iter().position(|c| *c == card) else {
            return false;
        };
        self.items.remove(i);
        true
    }

    /// Active statuses: `aimed`, `braced`.
    pub fn statuses(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.aimed {
            out.push("aimed");
        }
        if self.braced {
            out.push("braced");
        }
        out
    }

    /// All cards of the deck (draw pile, hand, discard pile), sorted.
    pub fn all_cards(&self) -> Vec<Card> {
        let mut all: Vec<Card> = self.draw.iter().chain(&self.hand).chain(&self.discard).copied().collect();
        all.sort();
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_roundtrip() {
        for c in Card::ALL {
            assert_eq!(Card::from_key(c.key()), Some(c));
            assert_eq!(c.ap_cost(), 1);
            assert!(c.rules_text().starts_with(c.key()), "{}", c.rules_text());
            assert!(!c.rules_text().contains('\n'));
        }
        assert_eq!(Card::from_key("fly"), None);
        assert_eq!(Card::all_keys(), "aim, brace, jab, harpoon, patch, surge, trap, leap");
        assert!(Card::Trap.rules_text().contains(&format!("takes {TRAP_DAMAGE} damage (a trap ignores the carapace)")));
        assert!(Card::Harpoon.rules_text().contains("within 3 hexes for 4 damage"));
        assert!(Card::Patch.rules_text().contains("+4 HP, up to max HP"));
        for card in Card::ALL {
            let from_wreck = matches!(card, Card::Harpoon | Card::Patch);
            let text = " You get this card only from a wreck. You can play it on any hex.";
            assert_eq!(card.rules_text().ends_with(text), from_wreck, "{}", card.rules_text());
            assert_eq!(card.rules_text().ends_with(ITEM_TEXT), card.is_item(), "{}", card.rules_text());
        }
        assert!(DECK_CYCLE_TEXT.contains(AWAKE_RULE));
        assert!(Card::Aim.rules_text().contains("+20 to hit"));
        assert!(Card::Brace.rules_text().contains("-20 to hit"));
        assert!(Card::Jab.rules_text().contains("1 damage"));
        assert!(DECK_CYCLE_TEXT.contains(&format!("in sight is {DISCARD_RANGE} hexes or less from it")));
        assert!(!DECK_CYCLE_TEXT.contains('\n'));
        assert!(!DECK_CYCLE_TEXT.contains("  "), "{DECK_CYCLE_TEXT}");
        assert!(DECK_CYCLE_TEXT.ends_with("the discard pile is shuffled into a new draw pile."));
        assert_eq!(
            DECK_CYCLE_TEXT,
            "At the end of its turn a unit discards all unplayed cards if an awake enemy in sight is 6 hexes or \
             less from it; otherwise it keeps them and next turn only draws up to the \
             hand size. A dormant enemy and a roaming apex are not awake. It also keeps them when an enemy came near or woke during its turn and too few AP \
             are left for an attack. A played card goes to the discard pile. When the draw pile is empty, the \
             discard pile is shuffled into a new draw pile."
        );
    }

    #[test]
    fn discard_hand_moves_all() {
        let mut deck = Deck { hand: vec![Card::Aim, Card::Brace], discard: vec![Card::Jab], ..Deck::default() };
        assert_eq!(deck.discard_hand(), [Card::Aim, Card::Brace]);
        assert!(deck.hand.is_empty());
        assert_eq!(deck.discard, [Card::Jab, Card::Aim, Card::Brace]);

        // An empty hand moves nothing.
        assert_eq!(deck.discard_hand(), Vec::<Card>::new());
        assert!(deck.hand.is_empty());
        assert_eq!(deck.discard, [Card::Jab, Card::Aim, Card::Brace]);
    }

    #[test]
    fn items_are_in_no_pile() {
        let mut deck = Deck { hand: vec![Card::Aim], items: vec![Card::Trap, Card::Surge, Card::Trap], ..Deck::default() };
        let uses = [ItemUses { item: Card::Surge, uses: 1 }, ItemUses { item: Card::Trap, uses: 2 }];
        assert_eq!(deck.item_uses(), uses);
        assert_eq!((item_text(&uses).as_str(), item_text(&[]).as_str()), ("surge x1, trap x2", "none"));
        assert_eq!(deck.all_cards(), [Card::Aim]);
        // Each play removes one use, and nothing goes to the discard pile.
        assert!(deck.use_up(Card::Surge) && !deck.holds(Card::Surge) && !deck.use_up(Card::Surge));
        assert!(deck.use_up(Card::Trap) && deck.holds(Card::Trap));
        assert!(deck.discard.is_empty());
        deck.discard_hand();
        assert_eq!((deck.items.as_slice(), deck.discard.as_slice()), (&[Card::Trap][..], &[Card::Aim][..]));
        // A card of the hand goes to the discard pile, as before.
        deck.hand.push(Card::Jab);
        assert!(deck.use_up(Card::Jab));
        assert_eq!(deck.discard, [Card::Aim, Card::Jab]);
    }

    #[test]
    fn starting_deck_mix() {
        let count = |deck: &[Card], c: Card| deck.iter().filter(|x| **x == c).count();
        assert_eq!([Card::Aim, Card::Jab, Card::Brace].map(|c| count(&ADA_DECK, c)), [3, 2, 1]);
        assert_eq!([Card::Brace, Card::Jab, Card::Aim].map(|c| count(&BRASK_DECK, c)), [3, 2, 1]);
        assert_eq!([Card::Aim, Card::Jab, Card::Brace].map(|c| count(&COG_DECK, c)), [2, 2, 2]);
    }

    #[test]
    fn refill_draws_reshuffles_and_stops() {
        let mut rng = Rng::new(5);
        let mut deck = Deck::new(&[Card::Aim, Card::Jab, Card::Brace]);
        let r = deck.refill(&mut rng);
        assert_eq!(r, Refill { reshuffled: vec![], drawn: vec![Card::Aim, Card::Jab] });
        assert_eq!(deck.draw, [Card::Brace]);

        // A full hand draws nothing.
        assert_eq!(deck.refill(&mut rng), Refill::default());

        // One card left in the draw pile, then a reshuffle of the discard pile.
        assert!(deck.discard_from_hand(Card::Aim));
        assert!(deck.discard_from_hand(Card::Jab));
        assert!(!deck.discard_from_hand(Card::Jab));
        let r = deck.refill(&mut rng);
        assert_eq!(r.reshuffled, [2]);
        assert_eq!(r.drawn.len(), 2);
        assert_eq!(r.drawn[0], Card::Brace);
        assert_eq!((deck.hand.len(), deck.draw.len(), deck.discard.len()), (2, 1, 0));

        // Both piles empty: the hand stays short.
        let mut deck = Deck { hand: vec![Card::Aim], ..Deck::default() };
        assert_eq!(deck.refill(&mut rng), Refill::default());
        assert_eq!(deck.hand, [Card::Aim]);
    }

    #[test]
    fn kept_hand_is_topped_up_never_over_the_limit() {
        let mut rng = Rng::new(5);
        // A kept hand of one card draws one more.
        let mut deck = Deck { hand: vec![Card::Brace], draw: vec![Card::Jab, Card::Aim], ..Deck::default() };
        assert_eq!(deck.refill(&mut rng).drawn, [Card::Jab]);
        assert_eq!(deck.hand, [Card::Brace, Card::Jab]);
        // A hand of 3 loses its last card to the discard pile and draws nothing.
        let mut deck = Deck { hand: vec![Card::Aim, Card::Jab, Card::Brace], ..Deck::default() };
        assert_eq!(deck.discard_over_limit(), [Card::Brace]);
        assert_eq!(deck.refill(&mut rng), Refill::default());
        assert_eq!((deck.hand.len(), deck.discard.as_slice()), (HAND_SIZE, [Card::Brace].as_slice()));
        assert!(deck.discard_over_limit().is_empty());
    }

    #[test]
    fn statuses_and_keys() {
        let mut deck = Deck::default();
        assert!(deck.statuses().is_empty());
        deck.aimed = true;
        deck.braced = true;
        assert_eq!(deck.statuses(), ["aimed", "braced"]);
        assert_eq!(card_keys(&[]), "empty");
        assert_eq!(card_keys(&[Card::Aim, Card::Jab]), "aim, jab");
    }
}
