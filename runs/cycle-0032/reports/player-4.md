<!-- player 4 | seed 15603371 | ok true | agent turns 46 | 112 s -->
## Result

- Expedition 1 on Rustmoor. I played 13 rounds and stopped at about 60 tool calls, so the session is still open.
- Actions done: ship setup (analyse, research, fit, launch), 2 kills (Blightling e and a), 1 bio material and 2 minerals from a wreck, 5 minerals from mining and wrecks, 4 mutations, several moves, flanks, attacks, jabs, cards, repair, and climb.
- No engine crash. Several rejected inputs gave clear error text.
- Not reached: the Brassback, extraction, and the end of the expedition.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch` in one call.
- Illegal moves: `move 9 9` (off the map), `attack 8` (out of range), `move 2 -4` (rock).
- Movement: `go` to wrecks, multi-step `go` batches, `climb` onto a ridge.
- Combat: `attack`, `play jab`, `flank`, `play aim`, `play brace`, `play patch` not tested.
- Economy: `mine` (3 times), `salvage` (1 wreck), `repair` (Cog, 6 to 10 HP).
- Mutation: `mutate hide`, `plates`, `claw`, `regrow`.
- Turn order: watched the order change as enemies woke and moved.
- Batches: `end_turn; attack 8`, `mutate hide; attack 4; play brace; end_turn`, and others.

## What worked

- Hit chance text shows each modifier. Example, round 2: Cog jab at 60% = 75 base, -25 cover, +10 flank. The numbers matched the rolls.
- Round 8: Ada `play aim; attack 4` at 75% (flank +10, distance -30, aim +20). Hit for 3.
- Round 12: `play aim; attack 7` at 95% against a ridge enemy at distance 1 after aim. Hit for 4.
- Batch stops were clear. Examples: "Cog lost HP (10 -> 6)", "enemy woke", "awake enemy came into sight".
- Flank text warned when the flank hex was already used by another unit.
- Salvage of a patch wreck gave 2 patch cards and +2 minerals, as the text said.
- The "[wakes Brassback]" and "[wakes Blightling a]" tags on moves gave useful warnings.
- Dormant enemies stayed still until a unit came within 4 hexes.

## Problems

1. **Aim card wasted without a legal attack.** Round 2, Ada: `play aim; attack 8` ran `play aim` first. Then `attack 8` failed (distance 5, range 4). Ada lost 1 AP and the aim card was used for nothing.
2. **Wrong range check in my own plan.** `attack 8` was rejected at distance 5. The state showed the range only after the error. Showing the distance before the card is played would help.
3. **Mutation level text is unclear.** Round 9 and later: "level 3, all 3 bonus levels reached, 1 bonus to choose" and then "level 3, all 3 bonus levels reached" with no "next at". It is not clear whether more bonuses exist.
4. **Enemy climb rule differs from the threat text.** The rules say an enemy never climbs when it moves toward you. Round 10: "Blightling d climbs onto the ridge at (1, -7)" as a normal enemy move.
5. **Rule text on hand reshuffle.** Ada had 0 cards in hand, draw pile 0, discard 6, from round 7 to round 8. The shuffle only happened at the next draw. The state does not say that the hand is empty by design.
6. **Missing information.** The APEX SIGN gives only a band (4-6, 7-9, 10-12 hexes). Over 13 rounds the Brassback never came in sight. A clearer hint on how far away it is would help.
7. **Batch and turn-end messages.** `end_turn; end_turn` stopped after the first action because a unit lost HP. The stop reason is clear, but a second `end_turn` in one call is easy to misread.
8. **Map text.** The `r=` rows are hard to read with the 2-character hex columns and mixed glyphs (for example `"`, `s`, `p` all used). A legend that matches the fog symbols would help.

## Balance

- **Blightlings (12 HP, damage 4):** easy in this seed. Two Blightlings died to focus fire from two or three squad units. Enemy hits landed on Cog (10 to 6) and Ada (13 to 10) only twice.
- **Brassback:** not tested. It roamed and stayed out of range for 13 rounds.
- **Upgrades:** the plating (+3 HP) was never tested against damage. Lens and piston were not used. Piercer was not available.
- **Blight:** it rose from round 6 and was at 8 by round 13. It did not force any unit to turn yet.
- **Mining:** mining rocks next to the landing zone gave 1 mineral per AP. This was a good use of spare AP when no enemy was near.

## Fun

- Interesting: the flank and aim combos. A two-unit flank on a Blightling felt like a real tactic.
- Interesting: Blightlings waking one at a time. Brask woke one by walking near it, and the squad had to react.
- Boring: many turns where a unit had nothing to do. Ada walked 3 hexes a turn toward a wreck for 4 rounds.
- Boring: `go` batches that stop after 3 steps every time. Long walks need several calls.
- Tense: Cog at 6 HP next to a Blightling. The squad had to choose between healing and attacking.