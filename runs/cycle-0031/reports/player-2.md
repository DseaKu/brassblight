<!-- player 2 | seed 691481474 | ok true | agent turns 43 | 131 s -->
## Result

- Expedition 1 (Rustmoor) ended in RETREAT in round 12. Ada extracted in round 11 with 5/17 HP. Cog died in round 7 and Brask died in round 12. The Brassback stayed alive at 15/26 HP.
- Expedition 2 (Fume Fen) started. I stopped in round 5 because of my tool budget. The expedition is still open.
- No engine errors. Several rejected inputs returned clear messages.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`, `analyse bio; research lens`, `fit lens 1`, `select fumefen`, `launch`.
- Movement: `go` to a far hex and to a wreck, `move` to an adjacent hex, `move` off the map (rejected), `mine` a rock (+1 mineral).
- Combat: `attack`, `play aim`, `play jab`, `play brace`, `flank`, `play harpoon` (rejected, out of range).
- Cards: `end_turn` in batches, `play brace` before the enemy turn.
- Mutation: chose `claw`, `hide`, and `eye` from the offers.
- Extraction: Ada reached an L hex with 0 AP and used `extract`.
- Salvage: Ada reached wreck (3,-8) on Fume Fen and used `salvage` (+2 minerals, new harpoon cards).
- Repair: not tested. No unit was damaged when it was legal.

## What worked

- The threat line gave hit chance, damage, and "(lethal)" for each enemy. It helped me decide.
- `attack` showed the hit chance and the damage after carapace before I committed.
- The rejected inputs gave the reason. Examples: "Ada has 1 AP, an attack needs 2", "(9,9) is off the map", "distance 5, harpoon range 3".
- Batch stops worked. "Brassback came into sight", "Cog lost HP", and "wakes Blightling" stopped the batch at the right time.
- Extract on an L hex with 0 AP kept the turn open and worked as written.
- Mutation bonuses were clear. Thick Hide (+4 max HP and +4 HP at once) was the most useful pick.
- Salvage and mine both gave the stated minerals.

## Problems

1. **Carapace value changes without a message.** The Brassback carapace was 2 at the start. Ada's attack text showed "carapace -2" in round 7, "carapace -1" in round 8 (HP 21/26), and "carapace -0" in round 11 (HP 15/26). The state does not say that carapace falls with damage. The rules text does not say it either.
2. **Jab damage is unclear.** Jab always showed "1 damage (carapace -0)". Basic attack showed "carapace -2" at the same time. The text does not say jab ignores carapace in full, or that its damage is fixed at 1.
3. **Deck reshuffle is not shown in the state.** Ada had "draw pile 0, discard 6" in round 7. The reshuffle message appeared only at the next draw in round 8. The state should say that the discard pile returns at the next draw.
4. **Batch `end_turn` can end a unit with AP left.** I sent `end_turn; end_turn` to end only Brask. Ada's round 3 turn also ended with 3 AP unused. The output is correct, but it is easy to lose AP this way.
5. **Apex stayed still for one round.** The Brassback was hunting at (-6,0) in round 5 and did not move until it attacked from (-5,0). The text said it "walks toward the nearest squad unit". The reason for the wait is not shown.
6. **Hand discard warnings are helpful but terse.** Cards that could not be played were listed as "discarded" at end of turn. The warning did not say how many cards a unit would keep.
7. **Repeated "go" uses all AP.** A `go` that consumes the last AP ends the turn. Any batched actions after it do not run. This is shown, but a player can miss it.

## Balance

- **Brassback too strong.** It hit at 75% for 6 damage. It killed Cog (10 HP) in one hit after two hits, and it nearly killed Ada (13 HP). It needed 3 hits on the same unit to die.
- **Squad damage too weak against carapace 2.** The basic attack on the Brassback did 1 damage for most of the fight. A kill would take about 20 attacks at that rate. Piston, claw, and piercer were needed. Piston and piercer were never researched (no bio or apex parts).
- **Harpoon never used.** Ada held two harpoon cards from the salvage in round 3. No enemy was in range 3 during the rounds I played.
- **Never used:** agna, corvin, sabeth (no minerals), rampart, ripper, Iron Reach, and the Fume Fen apex fight.
- **Mech choice:** I could not compare bulwark, tinker, and strider in a fight. Only Ada had the plating upgrade. Speed 3 on Brask made it slow to reach the apex.

## Fun

- **Boring:** rounds 1 to 4 had no contact. The squad walked toward a hunting apex. Each round needed one `go` per unit.
- **Boring:** the attack loop. Each turn was "aim, attack for 1 damage". This got tiresome in rounds 6 to 10.
- **Interesting:** the flank rule. Ada flanked from (-4,0) next to Brask. The attack went from 60% to a clear hit chance without a card. This gave a real choice of position.
- **Interesting:** the mutation choice at mutation level 1 and 2. Brask's Thick Hide gave it 14 max HP in the middle of a fight. This changed the outcome.
- **Interesting:** the extraction choice. Pulling Ada out at 1 HP kept her alive. It also made the fight harder for the rest of the squad.