//! Mouse and keyboard mapping as plain functions. The renderer only turns input into the same
//! `Action`s that the text mode uses; `Game::act` checks and applies them.

use brassblight_core::cards::DISCARD_RANGE;
use brassblight_core::game::REPAIR_AP;
use brassblight_core::{Action, Card, Hex};

/// A key the render mode reacts to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// Number keys 1-9: the card in that hand slot.
    Slot(usize),
    /// `E`: end the turn.
    EndTurn,
    /// `X`: extract the active unit (on the landing zone).
    Extract,
    /// `S`: salvage the wreck under the active unit.
    Salvage,
    /// `F` (field repair): the active unit restores HP to itself.
    Repair,
    /// `R`: restart with the same seed.
    Restart,
    /// `Esc`: drop a card that waits for a target.
    Cancel,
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
/// - with a card waiting for a target (`pending`): play it on the unit on `hex`;
/// - else a move to `hex`;
/// - else an attack on the unit on `hex`;
/// - else a climb, mine or flank onto `hex`, but only when exactly one of them is legal there.
///
/// `None` when the click does nothing.
pub fn click_action(legal: &[Action], units: &UnitHexes, hex: Hex, pending: Option<Card>) -> Option<Action> {
    let target = unit_at(units, hex);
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

/// What a key press does, given the active unit's hand and the legal actions. Card keys use the
/// hand slot (key 1 = first card). A card without a target is played at once (`Game::act` gives
/// the reason when it is not legal); a card with a target waits for a click when some target is
/// legal. `X` extracts only when `extract` is legal, `S` salvages only when `salvage` is legal, `F`
/// repairs only when `repair` is legal.
pub fn key_command(key: Key, hand: &[Card], legal: &[Action]) -> KeyCommand {
    match key {
        Key::EndTurn => KeyCommand::Act(Action::EndTurn),
        Key::Extract if legal.contains(&Action::Extract) => KeyCommand::Act(Action::Extract),
        Key::Extract => KeyCommand::Nothing("Extract works only on a landing-zone hex (L), for a squad unit.".to_string()),
        Key::Salvage if legal.contains(&Action::Salvage) => KeyCommand::Act(Action::Salvage),
        Key::Salvage => {
            KeyCommand::Nothing("Salvage works only on a wreck (W) that is not salvaged, with 1 AP or more.".to_string())
        }
        Key::Repair if legal.contains(&Action::Repair) => KeyCommand::Act(Action::Repair),
        Key::Repair => KeyCommand::Nothing(format!(
            "Repair works only with {REPAIR_AP} AP or more, below max HP, and with no awake enemy in sight within \
             {DISCARD_RANGE} hexes."
        )),
        Key::Restart => KeyCommand::Restart,
        Key::Cancel => KeyCommand::Cancel,
        Key::Slot(n) => {
            let Some(card) = n.checked_sub(1).and_then(|i| hand.get(i)).copied() else {
                return KeyCommand::Nothing(format!("No card in hand slot {n}."));
            };
            if !card.needs_target() {
                return KeyCommand::Act(Action::Play { card, target: None });
            }
            let any_target = legal.iter().any(|a| matches!(a, Action::Play { card: c, target: Some(_) } if *c == card));
            if any_target {
                KeyCommand::AwaitTarget(card)
            } else {
                KeyCommand::Nothing(format!("{} has no legal target now.", card.name()))
            }
        }
    }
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
        Action::Salvage => Some("key S".to_string()),
        Action::Repair => Some("key F".to_string()),
        Action::Extract => Some("key X".to_string()),
        Action::EndTurn => Some("key E".to_string()),
        // Legal, but the renderer has no click or key for it yet: an actions file can do it.
        Action::Mutate { .. } => None,
        // Never in the legal list; the renderer has no click for it.
        Action::Go { .. } => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::{View, legal_actions};
    use brassblight_core::Game;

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
        let hand = view.active().unwrap().hand().to_vec();
        for a in &legal {
            match a {
                Action::Move { to } => assert_eq!(click_action(&legal, &units, *to, None).as_ref(), Some(a)),
                Action::Attack { target } => {
                    let hex = view.unit(*target).unwrap().pos;
                    assert_eq!(click_action(&legal, &units, hex, None).as_ref(), Some(a));
                }
                // A text-mode action: no click and no key.
                Action::Mutate { .. } => continue,
                _ => {}
            }
            assert!(input_hint(a, &legal, &units, &hand).is_some(), "{a}");
        }
        assert_eq!(key_command(Key::EndTurn, &hand, &legal), KeyCommand::Act(Action::EndTurn));
        assert!(legal.contains(&Action::EndTurn));
        // Away from the landing zone, X does nothing.
        assert!(!legal.contains(&Action::Extract));
        assert!(matches!(key_command(Key::Extract, &hand, &legal), KeyCommand::Nothing(_)));
    }
}
