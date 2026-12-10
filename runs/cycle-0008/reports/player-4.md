<!-- player 4 | seed 443436769 | ok true | agent turns 35 | 50 s -->
## Result
Won. All three Blightlings were destroyed in round 4, with all 3 squad units alive (Ada 10/10, Brask 6/10, Cog 8/10). About 29 tool calls used, with no crashes. I did not try mining, climbing, or the ridge mechanics; the game ended before I reached them.

## What I tried
- Ada: played aim, then attacked from range 2 (85% with aim); used a leftover AP on brace; attacked from range 2 twice more.
- Cog: moved onto scrub, jabbed a Blightling, moved in again, attacked with aim.
- Brask: moved next to enemies, jabbed, attacked with 2 AP, and tried an illegal `play jab 5` when it had no jab card.
- Ada: tried `attack 5` with 1 AP left, which was rejected correctly.
- Finished by focusing fire on the lowest-HP enemy each turn.

## What worked
- Hit-chance breakdown in the action list (base, flank, distance, aim) matched the rules and the rolls. The hit percentages were accurate on every attack.
- Illegal inputs were rejected with a clear reason and a fresh action list (e.g. "Ada has 1 AP, an attack needs 2", "Brask has no 'jab' card in hand").
- Flank bonus was applied correctly when a squad unit stood next to the target. Enemies also got flank when two Blightlings were adjacent to my unit (Blightling b vs Cog, round 2).
- Turn order and the round-start draw worked as described.
- Victory was announced cleanly with no further actions offered.

## Problems
- Brace is a hoarding trap. Brask and Cog both held two or three braces through the fight with no good moment to play them. The cards also clog the hand (see "Balance").
- Hand text after `end_turn` lists the next unit's cards only, so it's easy to lose track of which card is in whose hand. Example: after Ada's turn the observe showed her hand as `jab` while `aim` sat in the discard, and I had to check twice.
- The brace status "until Ada's next turn starts" is shown as "braced" in UNITS but not explained in the legal list. A short tag like "braced (until your next turn)" would help.
- The action text for `attack` does not say the target is out of range for a jab. I didn't test this.
- Sending two `act` calls in one batch where the second depends on the first caused a wasted rejected call (`attack 6` after `attack 5`). This is on my side, not a bug, but the error text was clear.
- No cost is shown for the current hit chance vs. the enemy's hit chance on my units. Blightling attacks on my units were shown at 50%/70%/75%, which made the danger readable, so this is minor.

## Balance
- Too strong: Ada's range 4 plus aim. From range 2 she hit 85% for 3 damage every turn and killed or nearly killed a target each round.
- Too weak: Blightlings never hit my squad for more than 2 damage per attack and never threatened a unit. The fight was over before any unit was at real risk.
- Never used: brace (I played it only once, on Ada, with no effect that mattered). Mine, climb and the ridge tiles were not used. Minerals stayed at 0.

## Fun
- Flank and aim stacking was the most interesting part: moving a second unit adjacent to a target changed a 75% jab into 95%.
- The kill chain, one unit softening up and another finishing, felt good.
- Round 1 felt slow: Ada, Cog and Brask took three rounds of jabs of 1 damage each to finish one 8-HP Blightling, and the enemy did almost nothing. Jab damage is too low to matter.