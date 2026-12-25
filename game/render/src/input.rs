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
    /// `Q`, `W` and `T` (`MUTATE_KEYS`): bonus 1, 2 and 3 of the open mutation offer of the active unit.
    Mutate(usize),
    /// `L`: start the next expedition (on the ship).
    Launch,
    /// `M`: open or close the market view (on the ship).
    Market,
    /// `P`: select the next open planet (on the ship).
    Planet,
    /// `R`: restart the campaign with the same seed (`Session` asks for a second `R`).
    Restart,
    /// `Esc`: drop a card that waits for a target, or a choice that waits for a mech. Without one it closes
    /// the market view.
    Cancel,
    /// Any key without a function. It closes the result screen and cancels a restart.
    Other,
}

/// The names of the keys for bonus 1, 2 and 3 of a mutation offer (`Key::Mutate`).
pub const MUTATE_KEYS: [&str; 3] = ["Q", "W", "T"];

/// The name of the key for bonus `n` (from 1 on). Empty when no key takes it.
pub fn mutate_key(n: usize) -> &'static str {
    n.checked_sub(1).and_then(|i| MUTATE_KEYS.get(i)).copied().unwrap_or_default()
}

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

/// The action of a left click on `hex`, if it is legal (`legal` is the list of legal actions):
/// - with a trap or a leap waiting for a target (`pending`): place the trap on `hex`, or leap to `hex`;
/// - with another card waiting for a target: play it on the unit on `hex`;
/// - else a move to `hex`;
/// - else an attack on the unit on `hex`;
/// - else a climb, mine or flank onto `hex`, but only when exactly one of them is legal there.
///
/// `None` when the click does nothing.
pub fn click_action(legal: &[Action], units: &UnitHexes, hex: Hex, pending: Option<Card>) -> Option<Action> {
    let target = unit_at(units, hex);
    if pending == Some(Card::Trap) {
        let place = Action::PlaceTrap { at: hex };
        return legal.contains(&place).then_some(place);
    }
    if pending == Some(Card::Leap) {
        let leap = Action::Leap { to: hex };
        return legal.contains(&leap).then_some(leap);
    }
    if let Some(card) = pending {
        let play = Action::Play { card, target: Some(target?) };
        return legal.contains(&play).then_some(play);
    }
    let mv = Action::Move { to: hex };
    if legal.contains(&mv) {
        return Some(mv);
    }
    if let Some(id) = target {
        let attack = Action::Attack { target: id };
        if legal.contains(&attack) {
            return Some(attack);
        }
    }
    let mut others = legal.iter().filter(|a| match a {
        Action::Climb { to } | Action::Flank { to } => *to == hex,
        Action::Mine { at } => *at == hex,
        _ => false,
    });
    match (others.next(), others.next()) {
        (Some(only), None) => Some(only.clone()),
        _ => None,
    }
}

/// The action of a left click on `hex` when `click_action` has none and no card waits for a target: `go` to a
/// hex that is 2 or more hexes away from the active unit. `Game::act` does it or gives the reason. `None` for
/// the hex of the active unit and the hexes next to it.
pub fn far_move(active: Option<Hex>, hex: Hex) -> Option<Action> {
    active.filter(|here| here.distance(hex) >= 2).map(|_| Action::Go { to: hex })
}

/// What a key press does, given the active unit's hand with its one-use items after it
/// (`UnitView::playable`) and the legal actions. Card keys use the slot (key 1 = first card). A card without a target is played at once (`Game::act` gives
/// the reason when it is not legal); a card with a target waits for a click when some target is
/// legal. `X` extracts only when `extract` is legal, `V` escapes only when `escape` is legal, `S` salvages only when `salvage` is legal, `C`
/// searches only when `search` is legal, `B` absorbs only when `absorb` is legal, `F`
/// repairs only when `repair` is legal. `Q`, `W` and `T` take a bonus of the open offer (`offered`).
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
                    "The active unit has no open mutation offer. A unit gets one at mutation {}.",
                    MUTATION_LEVELS.map(|l| l.to_string()).join(", ")
                ),
                count => format!("The mutation offer has no bonus {n}, only {count}."),
            }),
        },
        Key::Launch => KeyCommand::Nothing("L (launch) works only on the ship. The squad is on an expedition.".to_string()),
        Key::Market => KeyCommand::Nothing("M (market) works only on the ship. The squad is on an expedition.".to_string()),
        Key::Planet => KeyCommand::Nothing("P (planet) works only on the ship. The squad is on an expedition.".to_string()),
        Key::Other => KeyCommand::Nothing("This key has no function.".to_string()),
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

/// The `mutate` actions of the open offer, in the order of the legal actions: `Q` is the first one.
pub fn offered(legal: &[Action]) -> impl Iterator<Item = &Action> {
    legal.iter().filter(|a| matches!(a, Action::Mutate { .. }))
}

/// The hand slot key (1-9) of the first card of this kind in the hand.
pub fn slot_of(hand: &[Card], card: Card) -> Option<usize> {
    hand.iter().position(|c| *c == card).map(|i| i + 1).filter(|n| *n <= 9)
}

/// How the player triggers a legal action, for the panel: `click (1, 0)`, `key 2`,
/// `key 2, click (0, 1)` or `key E`. `None` when no click or key does it (for example two
/// different actions on one hex).
pub fn input_hint(action: &Action, legal: &[Action], units: &UnitHexes, hand: &[Card]) -> Option<String> {
    let clicked = |hex: Hex, pending: Option<Card>| click_action(legal, units, hex, pending).as_ref() == Some(action);
    match action {
        Action::Move { to } | Action::Climb { to } | Action::Flank { to } | Action::Mine { at: to } => {
            clicked(*to, None).then(|| format!("click {to}"))
        }
        Action::Attack { target } => {
            let (_, hex) = units.iter().find(|(id, _)| id == target)?;
            clicked(*hex, None).then(|| format!("click {hex}"))
        }
        Action::Play { card, target: None } => slot_of(hand, *card).map(|n| format!("key {n}")),
        Action::Play { card, target: Some(t) } => {
            let n = slot_of(hand, *card)?;
            let (_, hex) = units.iter().find(|(id, _)| id == t)?;
            clicked(*hex, Some(*card)).then(|| format!("key {n}, click {hex}"))
        }
        Action::PlaceTrap { at } => {
            let n = slot_of(hand, Card::Trap)?;
            clicked(*at, Some(Card::Trap)).then(|| format!("key {n}, click {at}"))
        }
        Action::Leap { to } => {
            let n = slot_of(hand, Card::Leap)?;
            clicked(*to, Some(Card::Leap)).then(|| format!("key {n}, click {to}"))
        }
        Action::Salvage => Some("key S".to_string()),
        Action::Search => Some("key C".to_string()),
        Action::Absorb => Some("key B".to_string()),
        Action::Repair => Some("key F".to_string()),
        Action::Extract => Some("key X".to_string()),
        Action::Escape => Some("key V".to_string()),
        Action::EndTurn => Some("key E".to_string()),
        // The panel line of the bonus also takes a click.
        Action::Mutate { .. } => offered(legal).position(|a| a == action).map(|i| format!("key {}", mutate_key(i + 1))),
        // Never in the legal list. A click on a far hex does it (`far_move`).
        Action::Go { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{View, legal_actions};
    use brassblight_core::{Bonus, Game, Upgrade};

    fn h(q: i32, r: i32) -> Hex {
        Hex::new(q, r)
    }

    const UNITS: [(u32, Hex); 4] =
        [(1, Hex::new(0, 0)), (2, Hex::new(1, 0)), (4, Hex::new(2, -1)), (5, Hex::new(-3, 0))];

    #[test]
    fn click_moves() {
        let legal = vec![Action::Move { to: h(0, -1) }, Action::Move { to: h(-1, 1) }, Action::EndTurn];
        assert_eq!(click_action(&legal, &UNITS, h(0, -1), None), Some(Action::Move { to: h(0, -1) }));
        assert_eq!(click_action(&legal, &UNITS, h(-1, 1), None), Some(Action::Move { to: h(-1, 1) }));
        // Not a legal move: nothing.
        assert_eq!(click_action(&legal, &UNITS, h(3, 3), None), None);
        // A click on the active unit itself does nothing.
        assert_eq!(click_action(&legal, &UNITS, h(0, 0), None), None);
    }

    #[test]
    fn click_attacks() {
        let legal = vec![Action::Move { to: h(0, -1) }, Action::Attack { target: 4 }, Action::EndTurn];
        assert_eq!(click_action(&legal, &UNITS, h(2, -1), None), Some(Action::Attack { target: 4 }));
        // Enemy 5 is not in range: no attack.
        assert_eq!(click_action(&legal, &UNITS, h(-3, 0), None), None);
        // A squad unit is never attacked by a click.
        assert_eq!(click_action(&legal, &UNITS, h(1, 0), None), None);
    }

    #[test]
    fn click_climb_mine_flank_only_when_alone() {
        let legal = vec![
            Action::Climb { to: h(0, -1) },
            Action::Mine { at: h(-1, 0) },
            Action::Flank { to: h(1, -2) },
            Action::EndTurn,
        ];
        assert_eq!(click_action(&legal, &UNITS, h(0, -1), None), Some(Action::Climb { to: h(0, -1) }));
        assert_eq!(click_action(&legal, &UNITS, h(-1, 0), None), Some(Action::Mine { at: h(-1, 0) }));
        assert_eq!(click_action(&legal, &UNITS, h(1, -2), None), Some(Action::Flank { to: h(1, -2) }));
        // Two different actions on one hex: the click is ambiguous and does nothing.
        let two = vec![Action::Climb { to: h(0, -1) }, Action::Flank { to: h(0, -1) }];
        assert_eq!(click_action(&two, &UNITS, h(0, -1), None), None);
        // A move wins over the others.
        let with_move = vec![Action::Flank { to: h(0, -1) }, Action::Move { to: h(0, -1) }];
        assert_eq!(click_action(&with_move, &UNITS, h(0, -1), None), Some(Action::Move { to: h(0, -1) }));
    }

    #[test]
    fn click_targets_a_pending_card() {
        let jab4 = Action::Play { card: Card::Jab, target: Some(4) };
        let legal = vec![Action::Attack { target: 4 }, jab4.clone(), Action::EndTurn];
        assert_eq!(click_action(&legal, &UNITS, h(2, -1), Some(Card::Jab)), Some(jab4));
        // With a pending jab, the click never attacks or moves; an empty hex does nothing.
        assert_eq!(click_action(&legal, &UNITS, h(-3, 0), Some(Card::Jab)), None);
        assert_eq!(click_action(&legal, &UNITS, h(5, 5), Some(Card::Jab)), None);
    }

    #[test]
    fn keys() {
        let hand = [Card::Aim, Card::Jab];
        let legal = vec![Action::Play { card: Card::Aim, target: None }, Action::EndTurn];
        assert_eq!(key_command(Key::EndTurn, &hand, &legal), KeyCommand::Act(Action::EndTurn));
        assert_eq!(key_command(Key::Restart, &hand, &legal), KeyCommand::Restart);
        assert_eq!(key_command(Key::Cancel, &hand, &legal), KeyCommand::Cancel);
        assert_eq!(key_command(Key::Slot(1), &hand, &legal), KeyCommand::Act(Action::Play { card: Card::Aim, target: None }));
        // Jab has no legal target here.
        assert_eq!(key_command(Key::Slot(2), &hand, &legal), KeyCommand::Nothing("Jab has no legal target now.".into()));
        let legal = vec![Action::Play { card: Card::Jab, target: Some(4) }, Action::EndTurn];
        assert_eq!(key_command(Key::Slot(2), &hand, &legal), KeyCommand::AwaitTarget(Card::Jab));
        assert_eq!(key_command(Key::Slot(3), &hand, &legal), KeyCommand::Nothing("No card in hand slot 3.".into()));
        assert_eq!(key_command(Key::Slot(0), &hand, &legal), KeyCommand::Nothing("No card in hand slot 0.".into()));
    }

    #[test]
    fn salvage_harpoon_and_patch_have_keys_and_clicks() {
        let hand = [Card::Harpoon, Card::Patch];
        let harpoon = Action::Play { card: Card::Harpoon, target: Some(4) };
        let patch_self = Action::Play { card: Card::Patch, target: Some(1) };
        let patch_other = Action::Play { card: Card::Patch, target: Some(2) };
        let legal = vec![
            Action::Attack { target: 4 },
            harpoon.clone(),
            patch_self.clone(),
            patch_other.clone(),
            Action::Salvage,
            Action::EndTurn,
        ];
        assert_eq!(key_command(Key::Salvage, &hand, &legal), KeyCommand::Act(Action::Salvage));
        assert!(matches!(key_command(Key::Salvage, &hand, &[Action::EndTurn]), KeyCommand::Nothing(_)));
        assert_eq!(key_command(Key::Slot(1), &hand, &legal), KeyCommand::AwaitTarget(Card::Harpoon));
        assert_eq!(key_command(Key::Slot(2), &hand, &legal), KeyCommand::AwaitTarget(Card::Patch));
        assert_eq!(click_action(&legal, &UNITS, h(2, -1), Some(Card::Harpoon)), Some(harpoon.clone()));
        // Patch: a click on the unit itself or on the adjacent squad unit; not on an enemy.
        assert_eq!(click_action(&legal, &UNITS, h(0, 0), Some(Card::Patch)), Some(patch_self.clone()));
        assert_eq!(click_action(&legal, &UNITS, h(1, 0), Some(Card::Patch)), Some(patch_other));
        assert_eq!(click_action(&legal, &UNITS, h(2, -1), Some(Card::Patch)), None);
        let hint = |a: &Action| input_hint(a, &legal, &UNITS, &hand);
        assert_eq!(hint(&Action::Salvage).as_deref(), Some("key S"));
        assert_eq!(hint(&harpoon).as_deref(), Some("key 1, click (2, -1)"));
        assert_eq!(hint(&patch_self).as_deref(), Some("key 2, click (0, 0)"));
    }

    #[test]
    fn a_trap_has_a_key_and_a_click_on_a_hex() {
        let hand = [Card::Aim, Card::Trap];
        let place = Action::PlaceTrap { at: h(0, -1) };
        let legal = vec![Action::Move { to: h(0, -1) }, Action::Move { to: h(-1, 0) }, place.clone(), Action::EndTurn];
        assert_eq!(key_command(Key::Slot(2), &hand, &legal), KeyCommand::AwaitTarget(Card::Trap));
        assert_eq!(click_action(&legal, &UNITS, h(0, -1), Some(Card::Trap)), Some(place.clone()));
        // A hex that is not a target, also the hex of a legal move or of a unit.
        for hex in [h(-1, 0), h(1, 0), h(5, 5)] {
            assert_eq!(click_action(&legal, &UNITS, hex, Some(Card::Trap)), None);
        }
        assert_eq!(click_action(&legal, &UNITS, h(0, -1), None), Some(legal[0].clone()));
        assert_eq!(input_hint(&place, &legal, &UNITS, &hand).as_deref(), Some("key 2, click (0, -1)"));
        assert_eq!(
            key_command(Key::Slot(2), &hand, &[Action::EndTurn]),
            KeyCommand::Nothing("Trap has no legal target now.".into())
        );
        assert_eq!(target_prompt(Card::Trap), "Trap: click a highlighted hex (Esc cancels).");
        assert_eq!(target_prompt(Card::Jab), "Jab: click a highlighted unit (Esc cancels).");
    }

    #[test]
    fn a_leap_has_a_key_and_a_click_on_a_hex() {
        let hand = [Card::Aim, Card::Leap];
        let leap = Action::Leap { to: h(0, -2) };
        let legal = vec![Action::Move { to: h(0, -1) }, leap.clone(), Action::EndTurn];
        assert_eq!(key_command(Key::Slot(2), &hand, &legal), KeyCommand::AwaitTarget(Card::Leap));
        assert_eq!(click_action(&legal, &UNITS, h(0, -2), Some(Card::Leap)), Some(leap.clone()));
        // A hex that is not a target, also the hex of a legal move or of a unit. Without the card: no leap.
        for hex in [h(0, -1), h(1, 0), h(5, 5)] {
            assert_eq!(click_action(&legal, &UNITS, hex, Some(Card::Leap)), None);
        }
        assert_eq!(click_action(&legal, &UNITS, h(0, -2), None), None);
        assert_eq!(input_hint(&leap, &legal, &UNITS, &hand).as_deref(), Some("key 2, click (0, -2)"));
        assert_eq!(
            key_command(Key::Slot(2), &hand, &[Action::EndTurn]),
            KeyCommand::Nothing("Leap has no legal target now.".into())
        );
        assert_eq!(target_prompt(Card::Leap), "Leap: click a highlighted hex (Esc cancels).");
        // On a real game with springs, every action of the list has its own input.
        let mut squad = Game::basic_squad();
        squad.iter_mut().for_each(|m| m.upgrades = vec![Upgrade::Springs]);
        let leaps = |g: &Game| legal_actions(g).iter().any(|a| matches!(a, Action::Leap { .. }));
        let game = (1..=20).map(|seed| Game::with_squad(seed, &squad)).find(leaps).expect("a leap in the first hand");
        assert_all_reachable(&game);
    }

    #[test]
    fn key_c_searches_only_when_legal() {
        let legal = vec![Action::Move { to: h(0, -1) }, Action::Search, Action::EndTurn];
        assert_eq!(key_command(Key::Search, &[], &legal), KeyCommand::Act(Action::Search));
        assert_eq!(input_hint(&Action::Search, &legal, &UNITS, &[]).as_deref(), Some("key C"));
        let KeyCommand::Nothing(why) = key_command(Key::Search, &[], &[Action::EndTurn]) else { panic!("a reason") };
        assert!(why.starts_with("Search works only on a supply cache (C)"), "{why}");
    }

    #[test]
    fn key_b_absorbs_only_when_legal() {
        let legal = vec![Action::Move { to: h(0, -1) }, Action::Absorb, Action::EndTurn];
        assert_eq!(key_command(Key::Absorb, &[], &legal), KeyCommand::Act(Action::Absorb));
        assert_eq!(input_hint(&Action::Absorb, &legal, &UNITS, &[]).as_deref(), Some("key B"));
        assert_eq!(
            key_command(Key::Absorb, &[], &[Action::EndTurn]),
            KeyCommand::Nothing("Absorb works only on a full blight pod (*), with 1 AP or more.".into())
        );
    }

    #[test]
    fn a_far_hex_gives_go() {
        let here = Some(h(0, 0));
        for hex in [h(2, 0), h(1, 1), h(-7, 3)] {
            assert_eq!(far_move(here, hex), Some(Action::Go { to: hex }));
        }
        for hex in [h(0, 0), h(1, 0), h(0, -1)] {
            assert_eq!(far_move(here, hex), None);
        }
        assert_eq!(far_move(None, h(5, 0)), None);
    }

    #[test]
    fn key_f_repairs_only_when_legal() {
        let legal = vec![Action::Move { to: h(0, -1) }, Action::Repair, Action::EndTurn];
        assert_eq!(key_command(Key::Repair, &[], &legal), KeyCommand::Act(Action::Repair));
        assert_eq!(input_hint(&Action::Repair, &legal, &UNITS, &[]).as_deref(), Some("key F"));
        assert_eq!(
            key_command(Key::Repair, &[], &[Action::EndTurn]),
            KeyCommand::Nothing(
                "Repair works only with 2 AP or more, below max HP, and with no awake enemy in sight within 6 hexes.".into()
            )
        );
        // On a real game: Ada starts with full HP, so F does nothing.
        let legal = legal_actions(&Game::new(1));
        assert!(!legal.contains(&Action::Repair));
        assert!(matches!(key_command(Key::Repair, &[], &legal), KeyCommand::Nothing(_)));
    }

    #[test]
    fn hints() {
        let hand = [Card::Brace, Card::Jab];
        let legal = vec![
            Action::Move { to: h(0, -1) },
            Action::Attack { target: 4 },
            Action::Play { card: Card::Brace, target: None },
            Action::Play { card: Card::Jab, target: Some(4) },
            Action::EndTurn,
        ];
        let hint = |a: &Action| input_hint(a, &legal, &UNITS, &hand);
        assert_eq!(hint(&legal[0]).as_deref(), Some("click (0, -1)"));
        assert_eq!(hint(&legal[1]).as_deref(), Some("click (2, -1)"));
        assert_eq!(hint(&legal[2]).as_deref(), Some("key 1"));
        assert_eq!(hint(&legal[3]).as_deref(), Some("key 2, click (2, -1)"));
        assert_eq!(hint(&legal[4]).as_deref(), Some("key E"));
        let two = vec![Action::Climb { to: h(0, -1) }, Action::Flank { to: h(0, -1) }];
        assert_eq!(input_hint(&two[0], &two, &UNITS, &hand), None);
    }

    #[test]
    fn key_x_extracts_only_when_legal() {
        let hand = [Card::Aim];
        let on_landing = vec![Action::Move { to: h(0, -1) }, Action::Extract, Action::EndTurn];
        assert_eq!(key_command(Key::Extract, &hand, &on_landing), KeyCommand::Act(Action::Extract));
        let elsewhere = vec![Action::Move { to: h(0, -1) }, Action::EndTurn];
        assert_eq!(
            key_command(Key::Extract, &hand, &elsewhere),
            KeyCommand::Nothing("Extract works only on a landing-zone hex (L), for a squad unit.".into())
        );
        assert_eq!(input_hint(&Action::Extract, &on_landing, &UNITS, &hand).as_deref(), Some("key X"));
        // A click never extracts.
        assert_eq!(click_action(&on_landing, &UNITS, h(0, 0), None), None);

        // On a real game: Ada starts on the landing zone, so X extracts her.
        let game = Game::new(1);
        let legal = legal_actions(&game);
        assert!(legal.contains(&Action::Extract));
        assert_eq!(key_command(Key::Extract, &[], &legal), KeyCommand::Act(Action::Extract));
    }

    #[test]
    fn key_v_escapes_only_with_the_device() {
        let mut squad = Game::basic_squad();
        let nothing = KeyCommand::Nothing(
            "Escape works only when the mech has the escape device (from the ship), with 1 AP or more.".into(),
        );
        // Without the device.
        let legal = legal_actions(&Game::with_squad(1, &squad));
        assert_eq!(key_command(Key::Escape, &[], &legal), nothing);
        // With the device: the key, and every action of the list still has its own input.
        squad[0].upgrades = vec![Upgrade::Escape];
        let game = Game::with_squad(1, &squad);
        let legal = legal_actions(&game);
        assert_eq!(key_command(Key::Escape, &[], &legal), KeyCommand::Act(Action::Escape));
        assert_eq!(input_hint(&Action::Escape, &legal, &UNITS, &[]).as_deref(), Some("key V"));
        assert_all_reachable(&game);
    }

    /// Every legal action has a hint, and the input of the hint gives exactly this action.
    fn assert_all_reachable(game: &Game) {
        let view = View::from_game(game);
        let units: Vec<(u32, Hex)> = view.units.iter().map(|u| (u.id, u.pos)).collect();
        let legal = legal_actions(game);
        assert_eq!(legal.len(), game.legal_actions().len());
        let hand = view.active().unwrap().playable();
        for a in &legal {
            let hint = input_hint(a, &legal, &units, &hand).unwrap_or_else(|| panic!("no input for {a}"));
            let (mut pending, mut done) = (None, None);
            // `key 2`, `click (0, 1)` or `key 2, click (0, 1)`.
            let (key, hex) = match hint.split_once("click ") {
                Some((key, hex)) => (key.trim_end_matches(", "), Some(hex)),
                None => (hint.as_str(), None),
            };
            if let Some(key) = key.strip_prefix("key ") {
                let key = match key {
                    "S" => Key::Salvage,
                    "C" => Key::Search,
                    "B" => Key::Absorb,
                    "F" => Key::Repair,
                    "X" => Key::Extract,
                    "V" => Key::Escape,
                    "E" => Key::EndTurn,
                    k => match MUTATE_KEYS.iter().position(|m| *m == k) {
                        Some(i) => Key::Mutate(i + 1),
                        None => Key::Slot(k.parse().unwrap()),
                    },
                };
                match key_command(key, &hand, &legal) {
                    KeyCommand::Act(action) => done = Some(action),
                    KeyCommand::AwaitTarget(card) => pending = Some(card),
                    other => panic!("{a}: {hint}: {other:?}"),
                }
            }
            if let Some(hex) = hex {
                let (q, r) = hex.trim_matches(['(', ')']).split_once(", ").unwrap();
                done = click_action(&legal, &units, h(q.parse().unwrap(), r.parse().unwrap()), pending);
            }
            assert_eq!(done.as_ref(), Some(a), "{hint}");
        }
    }

    /// Random legal actions on some seeds: each legal action on the way has a click or a key.
    #[test]
    fn every_legal_action_has_a_key_or_a_click() {
        let mut offers = 0;
        for seed in 1..=4 {
            let mut game = Game::new(seed);
            let mut rng = brassblight_core::Rng::new(seed);
            for _ in 0..120 {
                if game.outcome().is_some() {
                    break;
                }
                assert_all_reachable(&game);
                // The squad does not leave the map, so that it meets enemies.
                let legal: Vec<Action> = legal_actions(&game).into_iter().filter(|a| *a != Action::Extract).collect();
                offers += offered(&legal).count();
                let pick = legal[(rng.next_u64() % legal.len() as u64) as usize].clone();
                game.act(&pick).unwrap();
            }
        }
        assert!(offers > 0, "the walks reach a mutation offer");
    }

    #[test]
    fn mutation_keys_follow_the_order_of_the_offer() {
        let bonus = |bonus| Action::Mutate { bonus };
        let legal = vec![bonus(Bonus::Claw), bonus(Bonus::Eye), bonus(Bonus::Regrow), Action::EndTurn];
        for (i, (a, name)) in legal[..3].iter().zip(["Q", "W", "T"]).enumerate() {
            assert_eq!(key_command(Key::Mutate(i + 1), &[], &legal), KeyCommand::Act(a.clone()));
            assert_eq!(input_hint(a, &legal, &UNITS, &[]), Some(format!("key {name}")));
        }
        // The number keys stay for the cards.
        assert_eq!(key_command(Key::Slot(1), &[], &legal), KeyCommand::Nothing("No card in hand slot 1.".into()));
        assert_eq!(
            key_command(Key::Mutate(1), &[], &[Action::EndTurn]),
            KeyCommand::Nothing("The active unit has no open mutation offer. A unit gets one at mutation 3, 6, 9.".into())
        );
    }

    /// The same mapping on real game states: every legal move, attack, extract and end_turn of
    /// the active unit can be done with a click or a key.
    #[test]
    fn real_game_click_and_key() {
        // The first seed in which the squad walks out until an enemy is in range of the active
        // unit (moves only, ends of turn between), so an attack is among the legal actions.
        let walk = |seed: u64| {
            let mut game = Game::new(seed);
            for _ in 0..300 {
                if game.outcome().is_some() {
                    return None;
                }
                let legal = legal_actions(&game);
                if legal.iter().any(|a| matches!(a, Action::Attack { .. })) {
                    return Some(game);
                }
                let view = View::from_game(&game);
                let here = view.active().unwrap().pos;
                let action = legal
                    .into_iter()
                    .find(|a| matches!(a, Action::Move { to } if to.distance(Hex::new(0, 0)) > here.distance(Hex::new(0, 0))))
                    .unwrap_or(Action::EndTurn);
                game.act(&action).unwrap();
            }
            None
        };
        let game = (1..=20).find_map(walk).expect("a seed with an enemy in range");
        assert!(legal_actions(&game).iter().any(|a| matches!(a, Action::Attack { .. })), "an enemy in range");
        let view = View::from_game(&game);
        let units: Vec<(u32, Hex)> = view.units.iter().map(|u| (u.id, u.pos)).collect();
        let legal = legal_actions(&game);
        let hand = view.active().unwrap().playable();
        for a in &legal {
            match a {
                Action::Move { to } => assert_eq!(click_action(&legal, &units, *to, None).as_ref(), Some(a)),
                Action::Attack { target } => {
                    let hex = view.unit(*target).unwrap().pos;
                    assert_eq!(click_action(&legal, &units, hex, None).as_ref(), Some(a));
                }
                _ => {}
            }
        }
        assert_all_reachable(&game);
        assert_eq!(key_command(Key::EndTurn, &hand, &legal), KeyCommand::Act(Action::EndTurn));
        assert!(legal.contains(&Action::EndTurn));
        // Away from the landing zone, X does nothing.
        assert!(!legal.contains(&Action::Extract));
        assert!(matches!(key_command(Key::Extract, &hand, &legal), KeyCommand::Nothing(_)));
    }
}
