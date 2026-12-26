//! Mouse and keyboard mapping as plain functions. The renderer only turns input into the same
//! `Action`s that the text mode uses; `Game::act` checks and applies them.

use brassblight_core::cards::DISCARD_RANGE;
use brassblight_core::game::REPAIR_AP;
use brassblight_core::mutation::MUTATION_LEVELS;
use brassblight_core::{Action, Card, Hex};

/// A key the render mode reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Number keys 1-9: the card in that hand slot, or the one-use item after the hand (`UnitView::playable`).
    Slot(usize),
    /// `E`: end the turn.
    EndTurn,
    /// `X`: extract the active unit (on the landing zone).
    Extract,
    /// `V`: the active unit leaves the map with its escape device. (`Esc` is `Cancel`.)
    Escape,
    /// `S`: salvage the wreck under the active unit.
    Salvage,
    /// `C`: search the supply cache under the active unit.
    Search,
    /// `B`: absorb the blight pod under the active unit.
    Absorb,
    /// `F` (field repair): the active unit restores HP to itself.
    Repair,
    /// `Q`, `W` and `T` (`MUTATE_KEYS`): bonus 1, 2 and 3 of the first mutation offer that shows (`offers`).
    Mutate(usize),
    /// `L`: start the next expedition (on the ship).
    Launch,
    /// `M`: open or close the market view (on the ship).
    Market,
    /// `P`: select the next open planet (on the ship).
    Planet,
    /// `R`: restart the campaign with the same seed (`Session` asks for a second `R`).
    Restart,
    /// `H`: open or close the help screen.
    Help,
    /// `Esc`: close a radial menu, or drop a card that waits for a target. Without them it closes the log, then the
    /// market view.
    Cancel,
    /// Any key without a function. It closes the result screen and cancels a restart.
    Other,
}

/// The names of the keys for bonus 1, 2 and 3 of a mutation offer (`Key::Mutate`). The keys are an option: the UI
/// does not show them.
pub const MUTATE_KEYS: [&str; 3] = ["Q", "W", "T"];

/// What a key press asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KeyCommand {
    /// Do this action now.
    Act(Action),
    /// The card needs a target: wait for a click on one.
    AwaitTarget(Card),
    Restart,
    Cancel,
    /// Nothing to do, with the reason for the player.
    Nothing(String),
}

/// The unit ids and hexes of the living units.
pub type UnitHexes = [(u32, Hex)];

fn unit_at(units: &UnitHexes, hex: Hex) -> Option<u32> {
    units.iter().find(|(_, h)| *h == hex).map(|(id, _)| *id)
}

/// The action of a left click on `hex` while `card` waits for a target: place the trap on `hex`, leap to `hex`, or
/// play the card on the unit on `hex`. `None` when it is not in `legal`, the list of the legal actions.
pub fn target_action(legal: &[Action], units: &UnitHexes, hex: Hex, card: Card) -> Option<Action> {
    let action = match card {
        Card::Trap => Action::PlaceTrap { at: hex },
        Card::Leap => Action::Leap { to: hex },
        _ => Action::Play { card, target: Some(unit_at(units, hex)?) },
    };
    legal.contains(&action).then_some(action)
}

/// The hex that the player clicks for `action`: its target hex, the hex of its target unit, or the hex of the
/// active unit (`here`). `None` for a bonus of the mutation offer, which has its own button, and for an unknown
/// unit.
pub fn hex_of(action: &Action, units: &UnitHexes, here: Hex) -> Option<Hex> {
    let unit = |id: u32| units.iter().find(|(x, _)| *x == id).map(|(_, h)| *h);
    match action {
        Action::Move { to } | Action::Climb { to } | Action::Flank { to } | Action::Leap { to } => Some(*to),
        Action::Go { to } | Action::March { to } => Some(*to),
        Action::Mine { at } | Action::PlaceTrap { at } => Some(*at),
        Action::Attack { target } | Action::Play { target: Some(target), .. } => unit(*target),
        Action::Mutate { .. } => None,
        _ => Some(here),
    }
}

/// What a key press does, given the active unit's hand with its one-use items after it
/// (`UnitView::playable`) and the legal actions. Card keys use the slot (key 1 = first card). A card without a target is played at once (`Game::act` gives
/// the reason when it is not legal); a card with a target waits for a click when some target is
/// legal. `X` extracts only when `extract` is legal, `V` escapes only when `escape` is legal, `S` salvages only when `salvage` is legal, `C`
/// searches only when `search` is legal, `B` absorbs only when `absorb` is legal, `F`
/// repairs only when `repair` is legal. `Q`, `W` and `T` take a bonus of the first offer in `legal`
/// (`offered`).
pub fn key_command(key: Key, hand: &[Card], legal: &[Action]) -> KeyCommand {
    match key {
        Key::EndTurn => KeyCommand::Act(Action::EndTurn),
        Key::Extract if legal.contains(&Action::Extract) => KeyCommand::Act(Action::Extract),
        Key::Extract => KeyCommand::Nothing("Extract works only on a landing-zone hex (L), for a squad unit.".to_string()),
        Key::Escape if legal.contains(&Action::Escape) => KeyCommand::Act(Action::Escape),
        Key::Escape => KeyCommand::Nothing(format!(
            "Escape works only when the mech has the escape device (from the ship), with {} AP or more.",
            Action::ESCAPE_AP
        )),
        Key::Salvage if legal.contains(&Action::Salvage) => KeyCommand::Act(Action::Salvage),
        Key::Salvage => {
            KeyCommand::Nothing("Salvage works only on a wreck (W) that is not salvaged, with 1 AP or more.".to_string())
        }
        Key::Search if legal.contains(&Action::Search) => KeyCommand::Act(Action::Search),
        Key::Search => KeyCommand::Nothing(
            "Search works only on a supply cache (C) that is not searched, with 1 AP or more.".to_string(),
        ),
        Key::Absorb if legal.contains(&Action::Absorb) => KeyCommand::Act(Action::Absorb),
        Key::Absorb => KeyCommand::Nothing(format!(
            "Absorb works only on a full blight pod (*), with {} AP or more.",
            Action::ABSORB_AP
        )),
        Key::Repair if legal.contains(&Action::Repair) => KeyCommand::Act(Action::Repair),
        Key::Repair => KeyCommand::Nothing(format!(
            "Repair works only with {REPAIR_AP} AP or more, below max HP, and with no awake enemy in sight within \
             {DISCARD_RANGE} hexes."
        )),
        Key::Mutate(n) => match n.checked_sub(1).and_then(|i| offered(legal).nth(i)) {
            Some(action) => KeyCommand::Act(action.clone()),
            None => KeyCommand::Nothing(match offered(legal).count() {
                0 => format!(
                    "No squad unit has an open mutation offer. A unit gets one at mutation {}.",
                    MUTATION_LEVELS.map(|l| l.to_string()).join(", ")
                ),
                count => format!("The mutation offer has no bonus {n}, only {count}."),
            }),
        },
        Key::Launch => KeyCommand::Nothing("Launch works only on the ship. The squad is on an expedition.".to_string()),
        Key::Market => KeyCommand::Nothing("The market works only on the ship. The squad is on an expedition.".to_string()),
        Key::Planet => {
            KeyCommand::Nothing("The selection of a planet works only on the ship. The squad is on an expedition.".to_string())
        }
        // The session handles the help screen itself.
        Key::Other | Key::Help => KeyCommand::Nothing("This key has no function.".to_string()),
        Key::Restart => KeyCommand::Restart,
        Key::Cancel => KeyCommand::Cancel,
        Key::Slot(n) => {
            let Some(card) = n.checked_sub(1).and_then(|i| hand.get(i)).copied() else {
                return KeyCommand::Nothing(format!("No card in hand slot {n}."));
            };
            // The target of a trap or a leap is a hex, not a unit.
            if !card.needs_hex() && !card.needs_target() {
                return KeyCommand::Act(Action::Play { card, target: None });
            }
            let any_target = legal.iter().any(|a| match a {
                Action::PlaceTrap { .. } => card == Card::Trap,
                Action::Leap { .. } => card == Card::Leap,
                Action::Play { card: c, target: Some(_) } => *c == card,
                _ => false,
            });
            if any_target {
                KeyCommand::AwaitTarget(card)
            } else {
                KeyCommand::Nothing(format!("{} has no legal target now.", card.name()))
            }
        }
    }
}

/// What the player clicks for a card that waits for a target: a `hex` for trap and leap, a `unit` for the others.
fn target_word(card: Card) -> &'static str {
    if card.needs_hex() { "hex" } else { "unit" }
}

/// The text while `card` waits for a target, for example `Trap: click a highlighted hex (Esc cancels).`
pub fn target_prompt(card: Card) -> String {
    format!("{}: click a highlighted {} (Esc cancels).", card.name(), target_word(card))
}

/// The text after a click on a hex that is not a target of `card`.
pub fn wrong_target(card: Card, hex: Hex) -> String {
    format!("{} cannot target {hex}. Click a highlighted {}, or Esc to cancel.", card.name(), target_word(card))
}

/// The `mutate` actions of all open offers, in the order of the legal actions: the active unit first, then the other
/// squad units by id.
pub fn offered(legal: &[Action]) -> impl Iterator<Item = &Action> {
    legal.iter().filter(|a| matches!(a, Action::Mutate { .. }))
}

/// The open mutation offers in the order in which the UI shows them: the id of the unit and its `mutate` actions.
/// `active` is the active unit. The offer of the unit `selected` comes first, when it has one; the others keep the
/// order of the legal actions.
pub fn offers(legal: &[Action], active: u32, selected: Option<u32>) -> Vec<(u32, Vec<Action>)> {
    let mut out: Vec<(u32, Vec<Action>)> = Vec::new();
    for action in offered(legal) {
        let Action::Mutate { target, .. } = action else { continue };
        let unit = target.unwrap_or(active);
        match out.last_mut().filter(|(id, _)| *id == unit) {
            Some((_, actions)) => actions.push(action.clone()),
            None => out.push((unit, vec![action.clone()])),
        }
    }
    // A stable sort: only the selected unit moves.
    out.sort_by_key(|(id, _)| selected != Some(*id));
    out
}

/// The hand slot key (1-9) of the first card of this kind in the hand.
pub fn slot_of(hand: &[Card], card: Card) -> Option<usize> {
    hand.iter().position(|c| *c == card).map(|i| i + 1).filter(|n| *n <= 9)
}

/// How the player triggers a legal action with the mouse, for the details panel: `click (1, 0)`, or `button End turn`.
/// The click opens the radial menu of this hex. `here` is the hex of the active unit.
pub fn input_hint(action: &Action, units: &UnitHexes, here: Hex) -> String {
    match (action, hex_of(action, units, here)) {
        (Action::EndTurn, _) => "button End turn".to_string(),
        (_, Some(hex)) => format!("click {hex}"),
        (_, None) => "button of the offer".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::legal_actions;
    use brassblight_core::{Bonus, Game, Upgrade};

    fn h(q: i32, r: i32) -> Hex {
        Hex::new(q, r)
    }

    const UNITS: [(u32, Hex); 4] =
        [(1, Hex::new(0, 0)), (2, Hex::new(1, 0)), (4, Hex::new(2, -1)), (5, Hex::new(-3, 0))];

    #[test]
    fn a_click_on_a_target_plays_the_card() {
        let jab4 = Action::Play { card: Card::Jab, target: Some(4) };
        let patch = |id| Action::Play { card: Card::Patch, target: Some(id) };
        let (place, leap) = (Action::PlaceTrap { at: h(0, -1) }, Action::Leap { to: h(0, -2) });
        let legal = vec![
            Action::Move { to: h(0, -1) },
            Action::Attack { target: 4 },
            jab4.clone(),
            patch(1),
            patch(2),
            place.clone(),
            leap.clone(),
            Action::EndTurn,
        ];
        let click = |hex, card| target_action(&legal, &UNITS, hex, card);
        assert_eq!(click(h(2, -1), Card::Jab), Some(jab4));
        // Patch: the unit itself or the adjacent squad unit, not an enemy.
        assert_eq!(click(h(0, 0), Card::Patch), Some(patch(1)));
        assert_eq!(click(h(1, 0), Card::Patch), Some(patch(2)));
        assert_eq!(click(h(2, -1), Card::Patch), None);
        assert_eq!(click(h(0, -1), Card::Trap), Some(place));
        assert_eq!(click(h(0, -2), Card::Leap), Some(leap));
        // A hex that is not a target, also the hex of a legal move or of a unit. The click never moves or attacks.
        for (hex, card) in [(h(-3, 0), Card::Jab), (h(5, 5), Card::Jab), (h(0, -1), Card::Jab), (h(1, 0), Card::Trap)] {
            assert_eq!(click(hex, card), None);
        }
        assert_eq!(click(h(0, -1), Card::Leap), None);
        assert_eq!(target_prompt(Card::Trap), "Trap: click a highlighted hex (Esc cancels).");
        assert_eq!(target_prompt(Card::Jab), "Jab: click a highlighted unit (Esc cancels).");
    }

    #[test]
    fn card_keys() {
        let hand = [Card::Aim, Card::Jab, Card::Trap, Card::Leap];
        let legal = vec![Action::Play { card: Card::Aim, target: None }, Action::EndTurn];
        assert_eq!(key_command(Key::EndTurn, &hand, &legal), KeyCommand::Act(Action::EndTurn));
        assert_eq!(key_command(Key::Restart, &hand, &legal), KeyCommand::Restart);
        assert_eq!(key_command(Key::Cancel, &hand, &legal), KeyCommand::Cancel);
        assert_eq!(key_command(Key::Slot(1), &hand, &legal), KeyCommand::Act(Action::Play { card: Card::Aim, target: None }));
        for (slot, text) in [
            (2, "Jab has no legal target now."),
            (3, "Trap has no legal target now."),
            (4, "Leap has no legal target now."),
            (5, "No card in hand slot 5."),
            (0, "No card in hand slot 0."),
        ] {
            assert_eq!(key_command(Key::Slot(slot), &hand, &legal), KeyCommand::Nothing(text.into()));
        }
        let targets = [
            Action::Play { card: Card::Jab, target: Some(4) },
            Action::PlaceTrap { at: h(0, -1) },
            Action::Leap { to: h(0, -2) },
        ];
        for (slot, target) in (2..).zip(targets) {
            let legal = [target, Action::EndTurn];
            assert_eq!(key_command(Key::Slot(slot), &hand, &legal), KeyCommand::AwaitTarget(hand[slot - 1]));
        }
    }

    #[test]
    fn a_key_of_the_active_unit_works_only_when_its_action_is_legal() {
        for (key, action, reason) in [
            (Key::Salvage, Action::Salvage, "Salvage works only on a wreck (W)"),
            (Key::Search, Action::Search, "Search works only on a supply cache (C)"),
            (Key::Absorb, Action::Absorb, "Absorb works only on a full blight pod (*), with 1 AP or more."),
            (Key::Extract, Action::Extract, "Extract works only on a landing-zone hex (L), for a squad unit."),
            (
                Key::Repair,
                Action::Repair,
                "Repair works only with 2 AP or more, below max HP, and with no awake enemy in sight within 6 hexes.",
            ),
            (
                Key::Escape,
                Action::Escape,
                "Escape works only when the mech has the escape device (from the ship), with 1 AP or more.",
            ),
        ] {
            assert_eq!(key_command(key, &[], &[action.clone(), Action::EndTurn]), KeyCommand::Act(action));
            let KeyCommand::Nothing(why) = key_command(key, &[], &[Action::EndTurn]) else { panic!("a reason: {key:?}") };
            assert!(why.starts_with(reason), "{why}");
        }
        // On real games: Ada starts on the landing zone with full HP. Only the device makes the escape legal.
        let mut squad = Game::basic_squad();
        let legal = legal_actions(&Game::with_squad(1, &squad));
        assert_eq!(key_command(Key::Extract, &[], &legal), KeyCommand::Act(Action::Extract));
        for key in [Key::Repair, Key::Escape] {
            assert!(matches!(key_command(key, &[], &legal), KeyCommand::Nothing(_)), "{key:?}");
        }
        squad[0].upgrades = vec![Upgrade::Escape];
        let legal = legal_actions(&Game::with_squad(1, &squad));
        assert_eq!(key_command(Key::Escape, &[], &legal), KeyCommand::Act(Action::Escape));
    }

    #[test]
    fn hints_name_the_hex_or_the_button() {
        let hint = |a: Action| input_hint(&a, &UNITS, h(0, 0));
        assert_eq!(hint(Action::Move { to: h(0, -1) }), "click (0, -1)");
        assert_eq!(hint(Action::Attack { target: 4 }), "click (2, -1)");
        assert_eq!(hint(Action::Play { card: Card::Jab, target: Some(4) }), "click (2, -1)");
        assert_eq!(hint(Action::Play { card: Card::Brace, target: None }), "click (0, 0)");
        assert_eq!(hint(Action::Salvage), "click (0, 0)");
        assert_eq!(hint(Action::EndTurn), "button End turn");
        assert_eq!(hint(Action::Mutate { bonus: Bonus::Claw, target: Some(2) }), "button of the offer");
        assert_eq!(hex_of(&Action::Attack { target: 99 }, &UNITS, h(0, 0)), None);
    }

    #[test]
    fn the_offers_have_one_entry_for_each_unit_and_the_selected_unit_is_first() {
        let a = |bonus, target| Action::Mutate { bonus, target };
        let legal = [
            a(Bonus::Claw, None),
            a(Bonus::Eye, None),
            a(Bonus::Claw, Some(1)),
            a(Bonus::Hide, Some(3)),
            a(Bonus::Eye, Some(3)),
            Action::EndTurn,
        ];
        let ids = |selected| offers(&legal, 2, selected).iter().map(|(id, _)| *id).collect::<Vec<_>>();
        assert_eq!(ids(None), [2, 1, 3]);
        assert_eq!(ids(Some(3)), [3, 2, 1]);
        // A unit without an offer changes nothing.
        assert_eq!(ids(Some(7)), [2, 1, 3]);
        assert_eq!(offers(&legal, 2, Some(3))[0].1, legal[3..5]);
        assert!(offers(&legal[5..], 2, Some(3)).is_empty());
    }

    #[test]
    fn mutation_keys_follow_the_order_of_the_offer() {
        let bonus = |bonus| Action::Mutate { bonus, target: None };
        let legal = vec![bonus(Bonus::Claw), bonus(Bonus::Eye), bonus(Bonus::Regrow), Action::EndTurn];
        for (i, a) in legal[..3].iter().enumerate() {
            assert_eq!(key_command(Key::Mutate(i + 1), &[], &legal), KeyCommand::Act(a.clone()));
        }
        // The number keys stay for the cards.
        assert_eq!(key_command(Key::Slot(1), &[], &legal), KeyCommand::Nothing("No card in hand slot 1.".into()));
        assert_eq!(
            key_command(Key::Mutate(1), &[], &[Action::EndTurn]),
            KeyCommand::Nothing("No squad unit has an open mutation offer. A unit gets one at mutation 3, 6, 9.".into())
        );
    }
}
