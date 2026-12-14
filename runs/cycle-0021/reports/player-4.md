<!-- player 4 | seed 446469330 | ok true | agent turns 37 | 103 s -->
## Result

- Rounds played: 11 (the session did not end; I stopped to save tool calls).
- Kills: 1 of 3 needed. Blightling d (id 7) was destroyed in round 6.
- Enemies found: 1 of 6. Five enemies were never seen.
- Actions done: about 35 `go`, `move`, `flank`, `mine`, `attack`, `play` and `end_turn` calls.
- Errors: none from the game. Two of my calls were rejected correctly: `go` to an unseen hex, and `attack` with 1 AP left.
- No squad unit was lost. Brask ended at 7/10 HP. Ada and Cog stayed at 10/10.
- BLIGHT reached 8/12 at round 11.

## What I tried

- Scouting north-east and then south with `go`. Ada, Cog and Brask all moved in turn.
- Round 2: Ada `mine 1 -2`. This gave 1 mineral. Ada then played `aim` with no target. The card was lost at turn end.
- Round 3: Cog `move 1 3`. This woke Blightling d at distance 5 from its start. The game warned "[wakes Blightling d]" before the move.
- Round 3: Brask `go 3 4`. The Blightling moved next to Brask and attacked. The attack missed.
- Round 4: Cog `flank 2 4`, then `play jab 7` twice. Both jabs hit at 85%.
- Round 4: Brask `play aim`, then `attack 7`. The attack hit at 95%.
- Round 5: Ada `attack 7` from distance 4. It missed at 55%.
- Round 5: Cog `play aim`, then `attack 7`. Hit at 95%.
- Round 5: Brask `attack 7`, then `play jab 7`. One miss, one hit.
- Round 6: Ada `play aim`, then `attack 7` from distance 4. Hit at 75%. The Blightling was destroyed.
- Rounds 7 to 11: Searched south and west. Used `go`, `move`, `climb` (listed only), and `end_turn`. No enemies were found.
- Tested `play brace` on a squad unit, and `extract` appeared as a legal action on a landing zone hex. I did not extract.

## What worked

- The wake warning `[wakes ...]` in the action list. It gave me a clear choice before I woke an enemy.
- The hit chance line for each attack. It shows base, flank, distance, aim and cover. This made each decision easy to check.
- Flank and aim stacked well. Two units plus `aim` gave 95% hits.
- The batch rule. `go 2 1; end_turn` stopped correctly when the unit ran out of AP.
- Card reshuffle. The message "shuffles 5 discarded cards into a new draw pile" appeared when the draw pile was empty.
- The `go` command walked around rock and ridge. It reported the steps it took.
- The "Blightling d is destroyed" event and the kill counter updated at once.

## Problems

1. Round 2, Ada: `play aim` with no enemy in sight was accepted. The card was discarded at turn end. The action list does not warn about this. A hint such as "no enemy in sight: aim will be lost" would help.
2. Round 3, Cog `end_turn`: the event said "keeps the unplayed hand (an enemy came into sight during the turn): jab." The HAND NOTE just before said "these cards would be discarded: jab, brace." The rule is correct, but the two texts disagree. The note should use the same rule as the event.
3. The end-of-turn text for an awake enemy in sight is unclear. "unplayed cards discarded: jab" does not say why. The reason is that an enemy is in sight, or that too few AP are left.
4. Search cost. The 5 hidden enemies were not found in 10 rounds. SIGNS only show enemies within 6 hexes. Round 1 showed a sign "NW, 4-6 hexes" for Ada. It was gone by round 3. The state gives no trail or memory of old signs. The search is slow and blind.
5. No healing was seen. Brask stayed at 7/10 for the rest of the run. Minerals (1) had no use in the state. The state says "no use in this fight yet", which is clear.
6. The line "Ada: discard 1" and "draw pile 3" changed between turns in a way I could not track. It is hard to see how many cards are left in the draw pile.

## Balance

- Blightling: 12 HP and 3 damage. It took about 7 hits to kill. Its one attack on Brask hit once (3 damage). It missed the other attacks at 50%. This feels fair for a single enemy.
- Aim (+20) was strong. It turned 75% or 85% attacks into 95%. The cost is 1 AP.
- Jab (1 damage) was weak alone. It was useful as a second hit after a flank.
- Range 4 for Ada had a big cost. At distance 4 the hit chance fell to 55% (-30). Ada missed the first attack and hit the second with aim.
- Blight rose by 1 each round from round 4. At round 11 it was 8/12. Each lost round made the search harder.
- Never used: brace on Brask (cards drawn but discarded), mine (used once, gave 1 mineral with no use), climb (listed only, not tried).

## Fun

- Interesting: the first fight, rounds 3 to 6. The enemy came to us. Flank, aim and jabs made each turn a clear choice.
- Interesting: the wake warning before a move. It gave a real choice.
- Boring: rounds 7 to 11. Three units walked through fog with no sign and no enemy found. This was the least fun part.
- Boring: `end_turn` with 1 or 2 AP unused happened often. Most turns of scouting ended with AP lost.