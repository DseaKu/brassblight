<!-- player 4 | seed 536599378 | ok true | agent turns 55 | 135 s -->
## Result

- One expedition on Rustmoor. Result: VICTORY in round 15.
- Kills: 3 (two Blightlings and the Brassback). The Brassback died in round 13.
- Ada and Cog extracted. Brask died in round 11 to the Brassback.
- Ship stock after the win: minerals 7, bio 4, apex parts 2.
- No fatal tool error. The game stayed in a consistent state.
- I used about 70 of 80 tool calls. I did not test the ship research after the first step, the market, hires, or the other planets.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`. Then an illegal `buy rampart 2` with 0 minerals, which was rejected.
- Moves: `go` to far hexes, a move to an off-map hex (`move 9 9`), and a move onto a dormant enemy that woke it.
- Salvage a wreck, mine rocks, and `repair` on Cog while no enemy was in range.
- Cards: `play aim`, `play brace`, `play jab`, `play patch` (listed but not used), and attacks at range 2 and 4.
- Mutation choices: eye, plates, hide, claw, and the offers for heart and regrow (not taken).
- Flank: `flank -6 2` on the Brassback, then two jabs.
- Extract: Ada and Cog, both on landing-zone hexes.

## What worked

- The action list shows the exact cost and the hit chance for each action. This made the choices easy.
- `go` stops at the right time. It also stops when an enemy comes into sight.
- `repair` works as described. Cog went from 2 to 6 HP, then from 6 to 10 HP.
- Salvage and mine both gave the stated materials.
- The threat line gave useful warnings, for example "lethal" on Brask.
- The mutation offer and the kill warnings ("a kill gives Cog mutation 12") were clear.
- VICTORY, pay, and the unlock of Iron Reach were reported correctly.

## Problems

1. **Ship output shows an ERROR tag on success.** The first batch returned its successful lines inside an `<error>` block. A player cannot tell success from failure at a glance.
2. **AP shown as 0/3 for units that have not acted.** In round 1, Brask and Cog showed "AP 0/3" while it was Ada's turn. This looks like spent AP, but they had not moved yet.
3. **Carapace text is unclear.** The Brassback has carapace 1 in the ship state. In combat the text said "carapace -0, mutation level ignores 1", and every hit did its full damage. The rule for the carapace is not clear in the state.
4. **Mutation rises without kills.** Cog went from 12 to 13 to 14 in rounds 13 to 15 with no kill. The rules do not say that the blight or time raises mutation. The BLIGHT warning appeared only in round 15.
5. **Hand discard rule is hard to find.** Ada and Brask lost unplayed cards at the end of turns with an enemy in sight. The text says cards are kept only when no enemy was within 6 hexes at the start of the turn. This is correct, but it is easy to miss.
6. **Salvage discards the whole hand.** In round 2, Brask salvaged the wreck. It lost aim and jab and drew two patch cards. The cost is shown only after the action.
7. **Dormant enemies wake from a short move.** `move -5 0` woke Blightling a. The warning "[wakes ...]" appeared on the move, which helped.
8. **Batch stop message.** In one batch, `go 5 -2; salvage` stopped with an error for the salvage. The message was correct, but the wording "not on a wreck" appeared after a move that succeeded. This is easy to misread.
9. **Iron Reach note.** The state says Iron Reach is open after the win. It does not say that the next expedition still starts on Rustmoor. The selection stays on Rustmoor.

## Balance

- **Brassback (apex) is strong.** It hit for 5 to 6 damage each turn. It killed Brask (10 HP) in two hits. Plates reduced the damage by 1 (6 became 5).
- **Ranged attacks are weak at distance.** The distance penalty was -30 at range 4 and -10 at range 2. Strider hits at range 4 were 45 to 55%. Melee and flank hits were 70 to 95%.
- **Aim is very strong.** +20 to hit turned 60% into 80% and 75% into 95%. Almost every kill used it.
- **Brace is useful for the squad.** It cut the Brassback's hit chance from 75% to 55%.
- **Blightlings are slow to kill.** One Blightling (12 HP, 4 damage) took about 4 turns with 2 or 3 units.
- **Lens, piston, and the other upgrades were not tested.** The bio analysis was not done.

## Fun

- **Interesting:** the Brassback fight. It was close at the end. The apex had 1 HP left after 3 units attacked. Cog got the final hit.
- **Interesting:** Cog's rescue. It was alone at 2 HP. A `repair` in the field and a last hit saved it.
- **Interesting:** the extract turn. Ada and Cog were both on the landing zone with AP left in round 15.
- **Boring:** long walks. Units with speed 3 and 4 needed 3 to 4 turns to cross the map. Many turns were only moves.
- **Boring:** units that waited with AP left. Several turns ended with 1 to 2 AP unused and lost.