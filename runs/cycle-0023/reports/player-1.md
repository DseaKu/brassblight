<!-- player 1 | seed 960368249 | ok true | agent turns 46 | 124 s -->
## Result

- The run ended in VICTORY in round 13.
- I destroyed 3 Blightlings: Ada killed two of them and Brask-and-Ada team-killed one.
- All 3 squad units extracted. No squad unit died.
- I used about 50 of the 80 tool calls.
- One action was rejected: `go 4 -2`, a ridge. The message was clear and gave the `climb` option.

## What I tried

- Scouted with `go` (multi-hex walks), single `move`, and `end_turn`.
- Attacked with Ada at range 2 and 3, and at range 1.
- Used `jab`, `aim`, and `brace` in different combinations, including `attack` followed by `jab`.
- Used `flank` to reach a hex next to an enemy.
- Chose every mutation key I could reach: hide, claw, plates, eye, and regrow. I did not choose heart.
- Extracted units while their mutation offer was still open.
- Sent a unit into a range of 4 of a dormant Blightling, to wake it.
- Tried an illegal climb through `go`.
- Ended a turn with unplayed cards, both with and without an awake enemy in sight.

## What worked

- The SIGNS and FAR SIGN lines found hidden enemies. The sign for SE 4-6 led me to the first Blightling.
- The hit chance line lists each modifier (flank, aim, distance, cover, mutation). This made each attack easy to check.
- `go` stopped at the right moments, for example when an enemy came into sight.
- The `[wakes Blightling ...]` tag in the actions list warned before a move woke a dormant enemy.
- The rejected `go` onto a ridge gave a clear reason and the next step.
- Extract works with an open mutation offer.
- Verified in play: hide added +4 max HP and +4 HP. Plates reduced a 4-damage hit to 3. Claw raised damage from 3 to 4.

## Problems

1. **Blight warning text is unclear.** At BLIGHT 2, round 5, the line read "Brask [2] 6 HP dies in round 20; no known go route to the landing zone." It later read "dies in round 24" at 10 HP. The text does not say how the round is calculated, or why the route is unknown when the unit was near the landing zone.
2. **Cards are often lost.** `jab` needs an adjacent enemy. In round 4 Ada used her AP on a ranged attack and discarded two `jab` cards. Brask and Cog discarded `aim` and `brace` several times. The HAND NOTE warns about this, but the player has no way to keep a card except by not spending AP.
3. **"play aim" with no target** says "aim ends with this turn." This is hard to read. It should say that the card is discarded.
4. **Mutation display above the limit.** Ada showed "mutation 15/12" and "16/12." The number is correct, but a reader can take it for a bug. The text "at the limit" is also unclear here.
5. **Level 1 offer timing.** Ada got her first offer at mutation 4, not 3. The rule says the offer comes at 3, 6, and 9. The offer is probably correct (she passed 3 through a kill), but the first line does not explain this.
6. **Wake warning is missing for `go`.** The `[wakes ...]` tag appears for `move` in the actions list. I did not see it for `go` routes.
7. **Steam Heart not tested.** No unit chose heart, so I could not check its effect.

## Balance

- **Too weak overall.** The Blightlings hit for 4 at 75%. They hit my units 6 times in the whole run. No unit ever came near 0 HP.
- **Blightling f (speed 2)** could not catch the squad. It fought only when a unit walked back into its reach.
- **Ada** was the strongest unit. Her range 4 let her attack safely from distance. She also got most of the kills, and that pushed her mutation to the limit by round 11.
- **Blight burn** was the only real pressure. Ada lost 1 HP per turn from round 11 to round 13 because of her kills.
- **Never used:** heart. It was offered to Ada and Cog but never chosen.

## Fun

- **Most fun:** the flank moves. Getting a second unit next to a target gave +10 to hit, and the plan felt like tactics.
- **Most fun:** the kill rewards. A kill gave +2 mutation at once, and the offer of bonuses felt like a real choice.
- **Tense moment:** Brask dropped to 6 HP in round 4 after a Blightling hit it twice in a row.
- **Boring:** long walks to find enemies. Rounds 1 to 3 were mostly walking and waiting for a sign.
- **Frustrating:** discarded cards. Good plans lost their second action because the hand emptied at the end of the turn.