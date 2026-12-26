<!-- player 2 | seed 552729427 | ok true | agent turns 51 | 100 s -->
## Result
- One expedition on Rustmoor, played through round 15 to a **VICTORY**. The Brassback died (round 14) and Ada extracted (round 15). The ship paid 3 minerals and 2 apex parts were added.
- Ship phase: analysed minerals, researched plating, fitted it to Ada. Iron Reach opened after the win.
- Units: Ada survived (13/13 HP after repair, mutation 14). Cog died in round 11 and Brask in round 12, both to the Brassback. The recruits Tilda and Orrin took their places.
- I used about 72 of 80 tool calls. No SESSION OVER message appeared. The game itself did not error; several of my own inputs were rejected (listed below).

## What I tried
- Ship: analyse, research, fit, and an over-budget research (seismograph, rejected for lack of minerals).
- Expedition: illegal moves (off-map `move 9 9`, rock, ridge `go` into `(-3,-1)`), `go` walks for all three units, `search` on all four caches (surge, boiler, barrel, and the trap cache was never reached), `mine` on rocks, `march`, `end_turn`, `repair`, `play brace`, `play aim`, `play surge` (not used), `play jab`, `mutate` choices, `attack` at range 1–4, `flank` (listed, never used), and `extract`.
- Fought a dormant Blightling (woke it at round 5), killed it with Ada (aim + attack, then jab), then fought the Brassback with all units.

## What worked
- Actions list and state are detailed. The move hint `[wakes ...]` on a `move` line was useful. Threat lines ("will attack Cog: 75%, 6 damage (lethal)") made the apex fight readable.
- `go` batches worked well for walking, and the batch stop messages were clear.
- Aim on a unit with 3 AP gives a readable hit-chance breakdown; the carapace note ("carapace 1 ignored: Ada has mutation level 2") explained why the apex took full damage from mutated units.
- The hunt flow works: roaming apex → hunting after a fight nearby → kill → "Return to the landing zone" → extract → VICTORY with pay.
- Mutation offers and bonus effects matched the text (Lens Eye +10 to hit, Scale Plates, Brass Claw).

## Problems
1. **Boiler AP timing mismatch.** The perk text says "+1 max AP from the next turn". In the game, on the turn Cog searched the boiler cache (round 2), the unit list showed `AP 1/4` and `AP -/4` right away, and Cog ended with 4 AP on its next turn. Either the text or the timing is wrong.
2. **March vs dormant enemy.** A `march` ran until "dormant enemy came into sight: Blightling b". After that, the next `march` was refused with "an enemy is in sight: Blightling b [5]", even though the rules say dormant enemies are not awake. The rule text for march says "no enemy in sight", so it is unclear whether dormant ones count.
3. **Batch error output is very long.** When one action in a batch was rejected, the error printed the full legal-action list (sometimes 40+ lines) for the active unit, plus the ship's full action list after launching. It is hard to scan in the middle of a turn.
4. **Hand discard on a dormant or distant enemy.** Cards were discarded at end of turn with the note "(Blightling e is awake, 5 hexes away)". For Brask this meant two cards (jab, brace) were lost in round 6 when it could not use them (Brask had 2 AP left, no target in range). The 6-hex discard rule punishes ending a turn without reaching a target; the hand note warns of it, but there is no option to keep cards.
5. **Timing of the "turns in N rounds" counter.** Ada's counter dropped while the blight rose. The warning "turns into an enemy in round 16" did appear, but only one round before. The "turns in 19 rounds" at start is easy to misread as a fixed countdown.
6. **Seismograph research error.** `analyse minerals; research plating; fit plating 1; research seismograph; launch` was rejected at step 4 because the earlier steps had spent the minerals. The batch then stopped and skipped `launch`. Not a bug, but the order is easy to get wrong.
7. **Cog died at 0 HP with no warning after the boiler speed change.** Not a bug, but at 4 HP Cog stayed adjacent to the apex (6 dmg, lethal) because it had no safe retreat option that the state suggested.

## Balance
- **Brassback is very strong for the start squad.** It killed two of three units (Cog round 11, Brask round 12) and needed about 10 squad attacks. Carapace 1 means 3-damage hits do 2 unless a mutation ignores the point. Mutation level 1 arrives at blight 3 (round 8), so the squad has no damage bonus until then.
- **Ada alone was strong.** The strider's range 4 with aim gave 85% hits with Lens Eye, and she killed the Blightling and most of the apex damage.
- **Blight timing.** All three units reached mutation level 1 at round 8 and level 2 at round 11, whatever their kills. The blight rose every round from round 6, so slow fights are penalised. Fights before round 8 cannot use mutation bonuses.
- **Caches.** The boiler (speed -2 for +1 AP) and the surge (2 AP for one use) were both easy to take. The barrel (range +1 for Brask) helped more than I expected.
- **Pay.** A win on Rustmoor gave 3 minerals and 2 apex parts. That is enough for one new pilot or a mech upgrade.

## Fun
- The early exploration (caches, wrecks, pods, tracks) felt like a real expedition. Finding the apex by its SIGN line was satisfying.
- The first Blightling kill (Ada: aim, aim, then jab for the last HP) was the best fight moment. The 50% → 95% swing from aim was clear.
- The mutation offers were fun to choose from.
- The last part was tense: the apex at 1 HP was hidden behind rock, then came into the open and died to a jab. Ada then had to reach the landing zone before turning into an enemy in round 16. That countdown is good drama.
- Less fun: waiting rounds for the squad to walk across a large map, and losing two units with no way to heal them except one repair per turn.