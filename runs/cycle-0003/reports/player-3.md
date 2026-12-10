<!-- player 3 | seed 582707297 | ok true | agent turns 48 | 44 s -->
## Result
- Won in round 4 with all three squad units alive. Ada ended at 8/10 HP, Brask at 6/10, Cog at 10/10.
- Actions taken: 4 moves and 9 attacks in round 1 through round 4 (about 14 actions in total), plus 1 deliberately illegal input.
- Errors: none from the game. The one rejected input is noted below.
- Session status: game over (VICTORY). I used about 40 of 50 tool calls.

## What I tried
- Read the full state with `observe`, then used `actions` before every move to check the legal list.
- Moved Ada, Cog, and Brask toward the enemies. Attacked with all three units.
- Ended turns early with AP left over, to see what happens to unused AP.
- Tried an attack with 1 AP left (`attack 6` for Ada in round 2). The game rejected it.
- Watched the turn order across all four rounds. Enemies moved between my turns.

## What worked
- The attack and hit-chance readout is clear. For example, `attack 4` showed "95% to hit (base 75, flank +20)" before I committed.
- The illegal-action error is helpful: "Ada has 1 AP, an attack needs 2. Call the actions tool for the list."
- Victory is detected right after the last kill and the game ends cleanly.
- The event log shows every enemy move and attack with the roll and the AP left.

## Problems
- **Cog at 1 AP, adjacent to an enemy.** In round 1, Cog moved next to Blightling a (2,-1) with 1 AP left. It could not attack, so it had to end the turn with the AP wasted. The move itself was my choice, but the action list gives no hint that you need to plan 3 AP for move + attack.
- **Hit chance numbers look odd.** Most attacks read 95% with no visible reason, but attacks from some hexes read 75% with no flank bonus. Examples: "Brask attacks Blightling a [4]: 95% to hit" (round 1), and "Blightling b attacks Brask [2]: 75% to hit" (round 2). The text says only "flank +20" or nothing. It does not explain why the value changes. Cover in the map legend is shown as "-25%" but I never saw it applied, because no fight took place on scrub.
- **Hit chance differs between the two sides.** Ada's attack on Blightling c in round 2 showed 75%, but the same unit at a flank showed 95%. This may be correct, but the line "(base 75)" with no modifier is easy to misread.
- **`actions` omits attacks it cannot afford.** With 1 AP, the attack option disappeared from the list rather than showing as "unaffordable". That's fine, but the player has no way to see that an attack exists and is simply too expensive.
- **Enemies' turns are not interleaved visibly in the state.** Turn order is shown once per round and the round counter increments mid-result. It is hard to see which unit acts next.

## Balance
- The enemies are weak. Blightlings deal 2 damage per hit and die in 2–3 hits. The squad took 4 damage in total across the whole fight.
- Blightlings were never a threat. They attacked only three times (Ada once, Brask twice), and missed once.
- Ada and Cog both hit at 95% most of the time. The player's hit chance seems very high against these enemies.
- Brask spent the whole fight on 75–95% attacks and had no meaningful role beyond damage.
- No cover or flanking actually changed the outcome, because no unit ever stood on scrub when attacked.

## Fun
- The early rounds were a steady, low-tension series of 3-damage hits. Turns felt mechanical: move, attack, end.
- Positioning mattered in one way: the flank bonus made the 95% hits, so moving to the far side of an enemy was the main decision.
- The fight ended before any tension built. A longer fight or an enemy that can hit harder would tell us more.
- The Cog's 1-AP stall in round 1 was the most frustrating moment, because the player can't tell in advance that the move leaves too little AP to attack.