<!-- player 1 | seed 273835794 | ok true | agent turns 53 | 45 s -->
## Result
- Reached round 4 and the session ended at the tool-call limit. Blightling b was destroyed; Blightling a (5/8 HP) and Blightling c (5/8 HP) were still alive, and no squad unit was lost.
- Squad at end: Ada 6/10, Brask 10/10, Cog 6/10.
- About 45 tool calls. Actions: 13 moves, 1 end_turn per unit, and 9 attacks (1 kill, 8 hits/misses across the 3 enemies). One illegal input tested (`attack 5` with 1 AP).
- No crashes or rule errors. One rejected action gave a clear message.

## What I tried
- Moved Ada, Cog and Brask toward the enemies in round 1. Ada and Cog could not attack on their first turn because the enemy was 2+ hexes away.
- Attacked each enemy with each unit when adjacent and within AP.
- Ended turns with leftover AP to see what happened.
- Tried `attack 5` with Ada at 1 AP, which is an illegal action.

## What worked
- Turn order matched the status line and the enemies acted in order: Blightling a, then b, then c, with the squad interleaved.
- The hit chance breakdown was clear, e.g. `50% to hit (base 75, cover -25)` and `95% to hit (base 75, flank +20)`. Hit rolls were shown with the result.
- The illegal-action error was clear: `'attack 5' is not a legal action now: Ada has 1 AP, an attack needs 2.`
- Flanking worked: Brask hit Blightling b for 3 at 95% after it stepped next to the squad.

## Problems
- **Enemies never moved to attack in some rounds.** In round 3 Blightling c attacked Ada while standing at (2,-2), adjacent to her. Blightling a attacked Cog from (3,0) for 4 rounds straight without moving. Fine as behavior, but the AI seems to just stand and trade hits.
- **Dead-end move on a corner.** Brask's move from (1,-1) with 0 AP was fine, but the game gives no preview of the total damage each side can deal next turn. It makes planning hard.
- **Ambiguous AP rule text.** The rules line says "unused AP is lost at the end of a turn." It does not say whether a unit can be ended early, which is what `end_turn` does.
- **Unclear first-turn state.** At round 1 the actions list for Ada showed no attack option, and nothing in the state explained that enemies were out of reach. A "distance to nearest enemy" would help.
- **Cover is hard to read.** The map shows scrub as `"` but the state does not say which squad unit or enemy is on cover until you look at the hit chance.
- **Hit-chance text includes both cover and flank**: `70% to hit (base 75, cover -25, flank +20)`. Clear, but the squad had no reason to fear the enemy's 75% when on plain (their attack said 75% against Cog on scrub, which is inconsistent with the cover rule that should lower hits on scrub units). Blightling a hit Cog on (2,0), which is plain, at 75%, so that matches. The rule is fine; only the unclear part is which hex is "cover."

## Balance
- **Enemies too weak to matter.** Blightling deals 2 damage and hit at 75–95%, so they took 2 HP per turn at most. The squad lost only 4 HP total by round 4.
- **Squad too strong vs. these three.** Brask's 95% flank hits killed Blightling b in one turn of setup. Enemy attacks 50–75% of the time, so the first 4 rounds were low-risk.
- **Never used:** cards, enemy retreat or any special ability. No squad ability other than the basic attack was offered.
- **Attack 2 AP is expensive.** Each unit could only attack once per turn with 3 AP, and with 1 AP left over every unit wasted AP almost every turn.

## Fun
- Flank kills were satisfying: Brask's 95% hit on Blightling b when it stepped into the squad's reach.
- The fight was tense only at the very end (Blightling a at 5 HP, 50% hits on cover). Early rounds were mostly walking.
- Hitting Blightling c again and again at 50–70% gave a little bit of tension, but the fight dragged. Round 4 had three attacks in a row that either missed or did just 3 damage to a unit that had 5 HP left.