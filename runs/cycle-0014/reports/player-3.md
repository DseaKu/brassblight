<!-- player 3 | seed 397772959 | ok true | agent turns 43 | 57 s -->
## Result
- Victory in round 5. All three Blightlings (a, b, c) were destroyed. The game reported "No more actions are possible."
- About 47 of the 50 tool calls were used. No tool errors or rejected actions.
- Squad losses: none. Final HP: Ada 7/10, Brask 10/10, Cog 4/10.

## What I tried
- **Aim + attack:** Ada played aim, then attacked Blightling a at distance 1 (95%, hit for 3).
- **Flank:** Cog flanked from (0,1) to (-1,0) with a 2-hex dash. Brask moved to (1,-1) and attacked a, which got the flank bonus (95%). Later Cog flanked c from (-2,1) (95%).
- **Ranged attack:** Ada attacked at distance 3 (55% with distance -20) and at distance 2 (85%).
- **Double bonus:** Ada used aim, then attacked a flanked enemy (aim +20 and flank +20 together).
- **Jab:** Brask and Cog used jab for 1 damage to finish enemies.
- **Cards:** brace (Ada, Brask) and playing an unused aim (Cog).
- **Movement:** Cog and Brask moved onto scrub for cover.
- **Mine:** I did not try mine. The legal list offered it, but I never stood next to a rock.
- **Illegal input:** I did not test any illegal inputs.

## What worked
- The THREATS section matched the enemy turns in every case I checked. Example: in round 3 b moved to (-2,0) and attacked Cog as the state showed.
- Hit-chance breakdowns were exact. Example: "95% (base 75, flank +20, aim +20)" was shown and used.
- The flank action listed the right hexes, and its AP cost was exact.
- Round and turn order were easy to follow. The UNITS list shows which unit is active.
- Brace status persists across the enemy turn, shown as "braced" on the unit.

## Problems
- **Aim is silently wasted when the target is flanked.** In round 3, Ada's attack showed "base 75, flank +20, aim +20" = 115, clamped to 95. The aim card was spent for no gain. The action list does not warn about this.
- **The flank option only shows up after a move.** In round 2, Brask had a legal `flank -2 0` once it stood at (0,-1). Before that move, the action list did not show it, and I did not see it until after I had moved to (-1,0). Brask then had only 1 AP left and could not attack. The flank option would have been usable had I checked the list first. The list should show every option the unit can use before it moves.
- **The enemy threat prediction changed between my actions.** In round 3, THREATS said b would attack Brask at 70%. After Cog moved, it said Cog at 95%. This is correct, but the state gives no hint that the prediction can change within a turn.
- **Enemy "attack = 2 AP" leftovers are lost.** Enemies that had 1 AP left just ended. This is consistent with the rules, but it is not stated in the event text.
- **No ranged enemy, no rock/mine use.** I did not test mine. Also, I saw no enemy with range above 1, so the range rules were not tested from the enemy side.

## Balance
- **Too strong for the squad.** Enemies were 12 HP, 3 damage, 75% to hit. The squad hit 95% most turns with flank, and enemies landed only 3 hits in 5 rounds. Enemy total damage: Ada 3, Cog 6 (two hits). The enemies were never a real threat.
- **Flank is the strongest tool.** Almost every kill used a flank. Aim was less useful, and only Ada's aim ever mattered (it was wasted once when flanked).
- **Brace was never useful.** I played brace twice. It only affects hits on the braced unit, and enemies were rarely hitting that unit.
- **Jab (1 damage) was used only to finish enemies.** It is weak but gave exact damage for kills.
- **Brask and Cog had few turns of value early.** Both had no AP at the start of round 1 and only acted after the enemy had moved.

## Fun
- **Interesting:** the flank timing. Positioning Cog and Brask so one flanked another (rounds 1 and 3) was the most satisfying play.
- **Interesting:** the round 3 double-bonus turn (aim with flank) showed the aim clamp; it made me think about card timing.
- **Boring:** rounds 2 and 4 were mostly walking and jabbing. Enemy b kept walking to the squad and missing, so there was little to decide.
- **Boring:** the fight was over by round 5. Enemies never got a flank bonus against the squad except once, and the squad had no way to set up a real threat.