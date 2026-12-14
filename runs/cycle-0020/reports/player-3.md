<!-- player 3 | seed 966114832 | ok true | agent turns 39 | 103 s -->
## Result

- Rounds played: 11 (ended at round 11, Ada's turn, with no extraction).
- Actions: about 49 tool calls, including 3 kills. The session did not end with SESSION OVER. I stopped because the tool-call budget was almost used up.
- Kills: 3 of 3 needed. Blightling c (round 5), b (round 6) and d (round 9) were destroyed.
- Squad state at the end: Ada 7/10 at (1,2), Brask 10/10 at (1,1), Cog 4/10 at (0,3). All three were on or next to the landing zone, but none extracted.
- No tool errors except my own rejected inputs. Each rejection gave a clear reason.

## What I tried

- Scouting with `go` in round 1. Ada, Cog and Brask moved outward. Cog found Blightling c at distance 5.
- Illegal inputs: `move 5 5` (not adjacent, rock). It was rejected with a clear reason.
- Cards: `play brace`, `play aim`, `play jab`, and `aim` before an attack.
- Flank: `flank -1 6` with Brask, then `play jab 6`. Hit chance rose to 85%.
- Batch calls with `;`, including `attack 6; play jab 6` and `play aim; attack 5`.
- Focus fire on one Blightling per round. Each kill took 2 to 4 attacks from different units.
- Waking a dormant Blightling on purpose (Brask, round 2).
- Ending turns with cards in hand, to test discard rules.

## What worked

- Hit chance breakdown in the action text (base, flank, aim, distance, brace). It made each attack easy to check.
- `go` moved units along a path and stopped when an enemy came into sight.
- Batch stops on HP loss and on an enemy waking. These stops were useful.
- The "keeps / discards the unplayed hand" messages match the rules.
- The `extract` error text names the nearest landing-zone hex.
- Aim plus attack gave 95% on a 3-damage hit. The enemy turn text showed the enemy's hit chance in advance.
- The THREATS section helped me see which unit each enemy would attack.

## Problems

1. **Batch `end_turn` ended the wrong unit's turn (my input, but easy to repeat).** In round 6 I sent `play brace; end_turn` while Brask was active. Brask ended, and the second `end_turn` ended Ada's turn with 3 AP unused. The batch did not warn that the next unit was now active.
2. **Ada's round 7 turn also ended with 3 AP unused.** The round 7 log shows "Ada ends the turn (3 AP unused, lost)". I sent no action for Ada in round 7. The cause is unclear. The state did not say why Ada's turn ended.
3. **SIGNS text mentions an enemy already in sight.** In round 1, Cog saw Blightling c (in sight). The SIGNS line still said "Cog senses movement to the SW, 4-6 hexes away".
4. **Blightling c did not move while "hunting".** In rounds 2 and 3 it stayed at (-1,8). The THREATS text said "walks toward the nearest squad unit", but no move was logged until it attacked in round 3.
5. **Aim can be spent when the attack is not affordable.** In round 3, Ada played aim and moved. Only 1 AP was left, so `attack 6` was rejected. The aim card was lost. The action list did not warn about this before I played the card.
6. **Path length for `go` was longer than expected.** Brask went from (2,3) to (1,1) in 3 steps. The state did not show why the route was longer. Ada was on (1,2) and may have blocked the shorter route.
7. **Many cards were discarded.** Ada, Cog and Brask lost jab and aim cards many times when an enemy was in sight at end of turn. The draw pile also emptied quickly.
8. **No use for minerals.** Minerals stayed at 0. Mining was never tested. The state says "no use in this fight yet".

## Balance

- **Blightlings are strong.** Each has 12 HP, deals 3 damage, and hits at 75%. Cog went from 10 to 4 HP through two enemy hits and no misses.
- **Squad damage is low without aim or flank.** A 3-damage attack and a 1-damage jab need about 4 attacks for a kill. This is slow.
- **Jab is weak.** It deals 1 damage and needs an adjacent enemy. It was often discarded unused.
- **Aim is the best card.** It gives +20% to hit. I played it most often.
- **Brace was used but never clearly useful.** The enemy hit chance dropped to 55% in one case. Most enemy attacks still hit.
- **Ridge (climb) was never used.** It did not come up in this run.
- **Mining was never used.** The mineral value had no effect in this run.
- **Blight rate.** Blight reached 8/12 in round 11. Four more rounds remain before the blight damages each unit every turn.

## Fun

- Interesting: killing Blightling c with three units in one round. Flank and aim combined well.
- Interesting: a dormant enemy woke when Brask moved close. The move ended with a clear "wakes" warning.
- Boring: many turns where a unit moved 3 hexes with no enemy in range. Cards were lost at end of turn.
- Frustrating: a turn lost to the batch `end_turn` mistake, and an aim card lost to an unaffordable attack.