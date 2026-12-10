<!-- player 2 | seed 928271549 | ok true | agent turns 55 | 50 s -->
## Result
- Rounds played: 4 (session ended at the tool-call limit, mid-round 4, Cog's turn).
- Actions done: about 30 game actions (moves, attacks, end_turns) plus 2 illegal-input tests.
- Enemies destroyed: Blightling a (round 3) and Blightling b (round 3). Blightling c was left at 5/8 HP at (0,0).
- Squad: Ada 6/10, Brask 6/10, Cog 10/10. No squad unit died.
- Errors: none from the engine. The session ended with "SESSION OVER", so the game is not finished.

## What I tried
- Round 1: Ada moved 2 hexes toward a and ended with 1 AP unused. Cog moved 2 hexes and ended with 1 AP unused. Brask moved 2 hexes and ended with 1 AP unused.
- Round 2: Ada hit a for 3 (95%). Cog hit a for 3, leaving it at 2/8. Brask hit b for 3 (95%).
- Round 3: Ada killed a. Cog hit b for 3 (95%). Brask killed b. I tested `attack 6` from a non-adjacent hex and `move 5 5` off the map.
- Round 4: Ada moved to (-1,1) and hit c for 3 (95%). Cog tried to reposition, but the session ended.

## What worked
- Legal-action lists were accurate. Attacks only appeared when AP was at least 2 and the target was adjacent.
- The flank bonus was shown up front ("95% to hit (base 75, flank +20)"), which made attack choices easy.
- Dead enemies were removed from the turn order and the state immediately.
- Off-map and illegal inputs were rejected with a clear error.
- The enemy turn events showed attacker, target, hit chance, roll and damage, so every enemy action could be checked.

## Problems
- **Misleading error:** `attack 6` from a hex not adjacent to c returned "Cog has 1 AP, an attack needs 2." Cog was not adjacent at all. The error blames AP when range is the real problem.
- **Unexplained hit-chance changes:** Blightling b attacked Brask on scrub at (-1,0) for 50% in round 2 but for 70% in round 3. Blightling c also hit Brask for 70% in round 2. The cover and flank rules in the text don't explain the 50% value.
- **Dead-end moves:** Several times I ended with 1 AP and no legal attack. The action list shows only moves and end_turn, with no hint that a 2-AP attack would be needed. Positioning was guesswork.
- **Friendly hexes:** Cog's move path was blocked by Ada, and the actions list does not show whether units can pass through allies.
- **Turn order note:** The round 1 order listed Blightling a first and then Ada, but the round 1 event log printed "Ada's turn" right after a's turn. This is consistent, but the log does not make it clear that the ends of turns are forced by AP.
- **Map readability:** The ASCII map is hard to read when units overlap rows. The `"` scrub and `.` plain look similar at a glance, so cover is hard to see.

## Balance
- Blightlings (8 HP, 2 damage) were weak. Squad units at 3 damage with 95% flank hits killed each one in about 2 attacks.
- Enemy hit rate on the squad was 50–75%, while the squad hit 95%. The squad won the trade easily.
- Blightling c only got 1 attack in before the session ended. It was the most dangerous enemy in play only because it reached Brask.
- I never used cards, since none appeared in the prototype.

## Fun
- The flank bonus made attacks feel worth setting up. Moving a unit next to an enemy with a friend on the other side was satisfying.
- Focus-firing one Blightling per turn to finish it off was clear and quick.
- Turn-by-turn play was short and readable. The big drawback was that most moves were just walking up to enemies with no real choices.