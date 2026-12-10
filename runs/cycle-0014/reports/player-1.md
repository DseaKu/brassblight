<!-- player 1 | seed 88901456 | ok true | agent turns 45 | 54 s -->
## Result
Victory in round 5. All three Blightlings were destroyed. Ada was destroyed in round 4, so Brask and Cog finished the fight. I used 49 of 50 tool calls, with no errors from the game itself. Two of my tool calls were my own wrong moves (Brask move targets I miscounted), which the game rejected cleanly.

## What I tried
- **Attacks and cards:** `attack` at range 1 and range 4, `jab`, `play aim` and `play brace` on several units, and `attack` on a target at distance 2 (b at 85% with flank and distance -10).
- **Movement and terrain:** `move` onto scrub, and `mine` on a rock (Brask at (1,1) in round 1, giving 1 mineral).
- **Flank:** `flank` by Cog in round 4 (to (0,-1)) and by Brask in round 4 (to (2,-2)). Both worked.
- **Illegal inputs:** `move 0 -1` and `move -1 0` from Brask at (1,0), which is distance 2 away. The game rejected both and listed the legal actions.
- **Turn order:** I watched the initiative order each round.
- **Aim after the attack:** in round 1 I played `aim` with 1 AP left over, after Ada had already attacked. It had no effect because the unit had no attack left.

## What worked
- The hit chance breakdown in the action list (for example "95% (base 75, flank +20)") made every shot easy to read.
- THREATS predicted enemy targets correctly every turn, including the "will move to (1,-1), then attack" lines.
- Flank and cover were applied correctly. Cover showed as -25 for b on scrub, and flank showed as +20 when a squad ally was adjacent.
- Brace on an enemy's attack reduced its hit chance and the THREATS line updated to show it (75% → 55%).
- Mining gave +1 mineral, and the map updated the rock to scrub.

## Problems
1. **Aim after the attack is a dead card.** `play aim` is offered with 1 AP left even when the unit has no attack it can still use. Round 1, Ada: after `attack 4`, `play aim` was listed as legal and used, with no benefit.
2. **Ada's death was avoidable in planning.** Round 3 went like this: Ada was at 7 HP and b flanked it for 3, then c hit for 3 (c's flank came from Ada being next to b). Ada dropped to 1 HP. The THREATS line showed "95% (flank +20)" for both enemies on Ada one full turn ahead, but nothing in the state tells you that Ada has no safe hex to retreat to. Moving a unit out of THREATS range is not clearly available.
3. **Flank is easy to lose by moving.** Cog's round 4 flank to (0,-1) gave Cog +20 on its attack. Its attack still missed at 70%, and b then hit Ada (the 1-HP unit) at 75% and killed it. The flank was correct, but the flank bonus was 70% not 95%, because cover (-25) was on b's scrub hex. The HIT CHANCE line explains that, but it is easy to miss.
4. **Mine message says "rubble", map says scrub.** The mine text reads "breaks into rubble (scrub: passable, cover -25)" while every other place says "scrub". Minor wording clash.
5. **Enemy turn logs don't say why a target was chosen.** Blightling b in round 3 attacked Ada (95%) instead of Brask (75%), which was the right choice. The log only shows the attack, not why.
6. **Brask's 'move' list shows hexes that cannot reach the enemy.** Round 2, Brask had AP 3 and was adjacent to b, but the list also offered `move 0 1` and others that do nothing useful. Not a bug, just noise.
7. **Ridges never came up.** The ridge at (0,-4) and (-1,-1) was offered as a climb in the list, but no one in the squad used it. I did not test whether ridge height changed the odds for an attack.

## Balance
- **Enemies too strong early:** Blightling a and c each dealt 3 damage at 95% in round 2 because the other enemy flanked them. Against a 10 HP unit this is a two-turn kill.
- **Squad too strong in attack:** Once an enemy stood next to two squad units, a 95% attack with 3 dmg and a 1-dmg jab killed a 12-HP enemy in about 2 turns, with no risk.
- **Aim and brace:** Aim was used only once effectively (Brask round 3, 90%). Brace on Cog (round 1) cut a 75% attack to 55%, which was useful. The cards stay in hand and get discarded when unused, so they are easy to waste.
- **Jab:** jab for 1 damage was used as a finisher repeatedly. It is fine, but it is weak against 12-HP enemies (three jabs ≈ one attack).

## Fun
- **Interesting:** the flank mechanic. Moving a second unit adjacent to an enemy changed the odds from 75% to 95% for both sides, and the choice of which hex to use mattered.
- **Interesting:** Ada at 1 HP forced a real choice about whether to kill c (the cheaper kill) or retreat. The game made the stakes clear.
- **Boring:** rounds 1–2 were mostly "attack the adjacent enemy with the highest chance" with no real decision. Every turn was the same pattern.
- **Boring:** the enemies walked to the squad in a single line and did nothing else. No enemy ever tried to use a ridge or moved to a better hex than its chosen attack hex.