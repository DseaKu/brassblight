<!-- player 2 | seed 921082502 | ok true | agent turns 36 | 79 s -->
## Result
- Expedition 1 on Rustmoor, reached round 10 and stopped there. The Brassback (28/28 HP) was still alive and roaming, so the run did not end in a win, retreat, or defeat.
- About 53 tool calls used. No SESSION OVER message appeared, and I did not run out of budget.
- Actions done: 1 ship setup (analyse, research, fit, launch), about 25 unit moves and batches, 3 searches, 1 repair, 1 flank, 6 attacks (1 kill), 1 jab, 1 march, 1 go into the apex's range, 5 mutation choices, and 1 cache item pickup. I also tested several illegal inputs.
- No crashes. Only 1 friendly hit taken (Brask, 4 damage).

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch` in one call. It worked.
- Caches: Ada searched the barrel cache (range 4 → 5). Brask searched the surge cache (surge x3).
- Movement: `go` toward caches and the squad landing area, `move` onto adjacent hexes, `march` to the squad's target.
- Combat: Brask and Cog killed a Blightling in round 5 using `attack`, `jab`, and `flank`. Ada tried a long-range `attack` on the apex from 5 hexes.
- Mining: Brask mined a rock for +1 mineral.
- Repair: Brask used `repair` at 6/10 HP, restoring 4 HP.
- Mutation: chose bonuses for Brask (eye, claw), Ada (regrow), and Cog (hide) using `mutate <key>` and `mutate <key> <unit id>`.
- Illegal inputs: `move 5 5` (not adjacent) and `escape` (no device). Both returned clear error text and changed nothing.

## What worked
- Error messages are specific and list the legal actions. Example: `move 5 5` says "distance 9; not seen yet" and lists the legal moves.
- Hit-chance breakdown is clear. Example: Ada's shot at the apex showed "10% to hit (base 75, cover -25, distance -40)". Flank was shown as "+10" and reported as "85% (base 75, flank +10)".
- Mutation offers are announced with the exact `mutate` commands.
- Cache and wreck text is consistent: it gave the direction and distance from the nearest unit, and the cache state changed after a search.
- The THREATS and HAND NOTE lines helped in planning. Example: "HAND NOTE: at end of turn these cards would be discarded (Blightling f [9] is awake, 1 hex away)".

## Problems
1. **Batches stop at turn end, and the next action in the same batch is skipped.** Example: round 1, `go 0 -4; search` moved Ada 3 steps, ended her turn, and never ran `search`. Documented, but easy to trip over. The `go` on the cache hex needs a separate turn.
2. **Hand discard with an awake enemy nearby.** Round 4: Cog's "brace, aim" were discarded because Blightling f was 3 hexes away. Round 5: Ada's "jab, aim" were discarded with the enemy 5 hexes away. The HAND NOTE explains it, but a discard at 5–6 hexes feels harsh. The state does not say whether the discard distance uses the 6-hex rule from the start or end of the turn.
3. **Open-turn wording on landing-zone hexes.** Round 3: Cog's `go 2 3` ended with "OPEN TURN: Cog has 0 AP on a landing-zone hex. The turn stays open for 'extract'." This is correct but unexpected when you only meant to move. The landing zone covers most of the start area, so this happens a lot.
4. **Batch results are confusing when a `go` stops early.** Example: round 4, `go 2 1` ended at (1,0), not (2,1), and the message said "Whole route: 5 steps, 3 done". That is accurate, but it is not obvious that the unit stops after the AP runs out.
5. **Roaming apex movement is hard to track.** Round 8 onward: the apex moved W one hex per turn and stayed 4–9 hexes away. The APEX SIGN band changed from "7-9" to "4-6" to "7-9" with no clear cause. Chasing it with `go` took several turns.
6. **Blight pressure.** Blight started at round 6 and reached 5/15 by round 10. Brask reached mutation 7 with only 2 kills, so a unit can turn into an enemy quickly once it has kills.

## Balance
- **Too weak: long-range attacks on the apex.** Ada's attack at range 5 had a 10% chance to hit. Without `aim` (+20) or a melee attack (+lens or +eye), ranged damage is almost useless against Brassback, and carapace 1 also reduces each hit by 1.
- **Blightlings.** A Blightling (12 HP, 4 damage, speed 2) took 5 squad attacks in total (round 3–5) to kill. Its 4-damage hits were the only damage the squad took in this run.
- **Bonuses.** Mutation bonuses are useful, but the offers are all in the same mid-value tier.
- **Surge and trap.** Brask got surge x3 but never played it. The `play surge` option was available in the actions list every turn, so the item is not hard to find, but I did not find a moment where it was clearly needed.
- **Never used:** trap, leap, harpoon, patch, escape, climb (only listed), and the perk boiler cache (not reached).

## Fun
- **Interesting:** the flank and attack combo on the Blightling (round 5). Cog's flank gave +10 to hit and the squad finished the kill in 2 turns with 3 units.
- **Interesting:** the choice to absorb or not, and the mutation offers that appear mid-turn. Mutation levels pop up during march and show clearly.
- **Interesting:** caches are worth a detour. Barrel (+1 range) and surge items are real rewards for a few steps.
- **Boring:** long sequences of `go` moves with nothing in sight (rounds 7–10). Chasing a roaming apex one hex per turn felt slow. A visible apex track or a faster apex approach would help.