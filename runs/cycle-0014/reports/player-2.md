<!-- player 2 | seed 743337211 | ok true | agent turns 37 | 46 s -->
## Result
- Played rounds 1 to 4 and stopped at about 45 of 50 tool calls. The session is not over.
- Blightling a is destroyed (round 3). Blightlings b (12/12) and c (9/12) are still alive.
- Squad: Ada 7/10, Brask 7/10, Cog 4/10. No squad unit is down.
- No tool errors. Every rejected or illegal input was avoided, so I did not test any illegal inputs.

## What I tried
- Ada: aim then attack, at range 3 on Blightling a. Result: a hit at 50%, then misses at 70% in rounds 2 and 3.
- Cog: moved 2 hexes, then jab (50%, hit). Round 2: attack plus jab on a (70%, both hit). Round 4: attack on c (hit), then jab (missed).
- Brask: moved 3 hexes to get next to a, which used all 3 AP. Round 2: attack and jab on a (both missed). Round 3: aim then attack on a (90%, killed it).
- Used `flank` as a legal option; it appeared in the action list and I did not use it.
- Ended turns with cards still in hand several times.
- Did not test `climb`, `mine`, or any illegal or out-of-range input.

## What worked
- Hit chance breakdown in the action list was accurate. Examples: "70% (base 75, cover -25, flank +20, aim +20)" and "90% (... flank +20, aim +20)".
- Flank was clearly shown: a flanked attack's text gained +20 once Brask stood next to the target.
- THREATS predicted enemy moves correctly: "will move to (-3, 1), then attack Brask" in round 2 happened exactly as shown.
- Dead enemies drop out of the turn order and the map.
- Round 1 turn order (Blightling a at speed 6 first) matched the listed order.

## Problems
- Cards are lost silently at turn end. Brask ended round 1 and round 2 with brace and jab unplayed, and Ada ended round 2 with jab unplayed. The end-turn prompt says "unplayed cards discarded", but it is easy to miss when you choose to end the turn early.
- Brask spent all 3 AP walking in round 1 and never attacked. The state gives no warning that walking costs your whole turn for a melee unit.
- The hit chance on the Ada attack line changed between prompts. In round 2 the attack line showed "50% ... flank +20" before aim was played, then "70%" after aim. The numbers are correct, but the difference is only visible if you compare the two lines.
- The flank prompt text is long and repeats the same sentence ("Squad attacks on a flanked enemy get flank +20") on every line.
- The THREATS line for Blightling a in round 2 listed Cog at 75% and Brask at 50%, but Brask was already adjacent to a with flank. That was not clear: the threat values don't show that flank also helps the enemy.

## Balance
- Enemies hit hard and often: every enemy attack at 75% hit, and Cog went from 10 to 4 HP in two turns.
- Blightlings have 12 HP and take 3 to 4 squad hits to kill, so fights last many rounds. Ada missed three attacks at 70% in a row.
- Cog's 4 HP after round 4 suggests the squad will struggle to keep anyone alive if the enemies keep focusing one unit.
- Aim (+20) was the most useful card. Brace was never played, because no one was in a position to use it.
- Mining and climbing were not tested, so I cannot judge them.

## Fun
- The best moments were the flank and aim turns: Cog's attack plus jab and Brask's aim-then-attack that killed Blightling a at 90%.
- The fight felt slow in rounds 2 to 4. Many turns were a single attack or a miss with no decision in between.
- Discarding unplayed cards at the end of a turn felt punishing rather than interesting.