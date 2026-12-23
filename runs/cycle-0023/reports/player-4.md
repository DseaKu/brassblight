<!-- player 4 | seed 923675500 | ok true | agent turns 58 | 158 s -->
## Result

- The run ended in VICTORY at round 15.
- 3 Blightlings were destroyed. All 3 squad units were extracted: Ada, Brask, and Cog.
- The squad carried 2 minerals home.
- I used about 60 tool calls. I played 15 rounds.
- No tool errors came from the game engine. Several of my own inputs were rejected, and each rejection gave a clear reason.

## What I tried

- Moved all three units with `go`, including multi-step batches. I also tested `move` and `climb` onto ridges.
- Mined rocks with `mine` by Cog (round 2), Ada (round 9), and Ada again.
- Attacked with `attack` at range, and used `play jab` for adjacent targets.
- Played `aim` before attacks and checked the hit chance change (50% to 70%).
- Played `brace` on every unit at least once.
- Used `flank` as a legal option (it was offered, but I did not execute it).
- Tested the wake rule: walking within 4 hexes woke Blightlings b, c, and f.
- Chose mutation bonuses at levels 1, 2, and 3.
- Tested illegal inputs: `go` onto a rock, `go` onto a ridge, `go` onto an occupied hex. All were rejected with a clear reason.
- Extracted all three units at the landing zone.

## What worked

- The hit chance text lists each modifier (cover, distance, flank, height, aim, mutation). This made tactical choices easy.
- The `FAR SIGN` and `SIGNS` lines helped me find hidden Blightlings.
- Turn-end card rules were shown in the action list (HAND NOTE). The warnings were correct in every case I checked.
- Mutation offers removed bonuses that a unit already had. Ada's level 2 offer showed only eye, plates, and regrow after claw.
- Plates worked. Blightling c hit Brask for 3, and its base damage is 4.
- The `[wakes …]` tag on moves was accurate.
- Piles reshuffled correctly when a draw pile was empty.
- The `RETURN` hint helped plan the extraction.

## Problems

1. **Card rule wording at turn end is unclear.** At round 8, Cog ended with `aim, aim` kept while Blightling f was awake and in sight. The reason was only "an enemy came into sight during the turn." The rule text says cards are discarded when an awake enemy is in sight. The real exception is "fewer than 2 AP left." The end-of-turn message should state the actual reason.
2. **`go` picks a long route with no warning.** At round 9, `go 4 3` from Brask at (2,4) took an 8-step route. Brask moved to (2,5), away from the target. The result said "Route: 8 steps (straight distance 2)" but did not explain the detour.
3. **Batch stops are hard to read.** At round 2, the batch stopped with "enemy now in sight" for the first action. The second action in the same call still ran. A later batch said "BATCH STOPPED after 2 of 3" when the rest was only an `end_turn` that the engine had already applied. The stop cause should be clearer.
4. **Mutation display goes above the limit.** After Ada reached mutation 12, the UNITS line showed 13/12, 14/12, and 15/12. The limit text says the unit "loses 1 HP per turn," so the display is not wrong. It still looks like a bug.
5. **No BLIGHT WARNING appeared.** Ada, Brask, and Cog lost HP from blight damage in rounds 11 to 15. The `blight_warnings` field stayed empty. This may be correct, because no unit died. I could not confirm the warning works.
6. **Heart was not tested.** No unit chose Steam Heart. I cannot say if its +1 AP and -2 speed text is clear.

## Balance

- **Blightlings missed often.** Blightling b (12 HP, 4 damage) took 9 squad attacks to kill over rounds 3 to 7. Most attacks hit on 50% (cover on scrub). Blightling b hit only once, for 3 damage.
- **Blightling f was easy once the squad had height.** Cog climbed to a ridge and got 90% to hit. f died in two rounds.
- **Blight damage did most of the harm.** Ada lost 4 HP to blight damage. Brask lost 4 to blight damage and 3 to a Blightling. Cog lost 1 to blight damage.
- **The killer burns first.** Ada got +2 mutation per kill. She reached mutation 12 in round 11 and lost 1 HP per turn for the rest of the run. Brask did the same after his kill at round 12.
- **Blight limit pressure is strong.** The blight reached 12 in round 15. The squad had to be near the landing zone by then. The timing was tight but fair.
- **Mutation offers felt useful.** Claw and eye changed hit numbers a lot. Hide gave a clear HP gain.

## Fun

- **Interesting:** The height bonus. Cog on a ridge hit f at 90%. Blightlings on the high ground were hard to reach.
- **Interesting:** The chase for the last kill. Blightling c woke late and came toward the squad. Brask and Ada finished it at round 12 with a planned claw and jab.
- **Interesting:** The burn timer. Each kill gave a unit more mutation, and the blight then drained it. Players must choose between fighting and fleeing.
- **Boring:** Long walks with no enemy in sight. Rounds 2 to 5 mostly moved units and waited for Blightling b to come close.
- **Boring:** Many turns where a unit spent AP on a move and then ended with unused AP. The game lost AP at each `end_turn`.