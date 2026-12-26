<!-- player 4 | seed 363571757 | ok true | agent turns 52 | 105 s -->
## Result
- Expedition 1 on Rustmoor ended in **VICTORY in round 13**. The Brassback was killed in round 12 by Cog's attack (Cog got the last hit), and all three units extracted.
- Materials on return: 4 minerals, 1 bio, 2 apex parts, plus the 3-mineral pay. Iron Reach opened.
- No tool errors except the expected rejections I tested on purpose. Expedition 2 was not started.
- Tool calls: about 65 of 80.

## What I tried
- **Ship:** `analyse minerals; research plating; fit plating 1`, then an illegal `buy ripper 1` (rejected correctly, with a clear message). Then `launch`.
- **Movement:** `move` onto an off-map hex (rejected), multi-step `go` routes, `climb`, `flank` (dash 2 hexes, +10 to hit), and `move` with a batch.
- **Cards:** `play aim` (with and without a target), `play brace`, `play jab`, `play patch`, `play trap` (placed twice), `play aim` + `attack` combos.
- **Caches and wrecks:** `search` on a trap cache (got 3 traps), a perk boiler cache (Brask), and `salvage` on a wreck.
- **Mutation:** Cog and Ada took offers (regrow, claw, hide). Brask took hide and claw.
- **Healing:** `repair` by Cog, twice.
- **Combat:** killed a Blightling (Cog, round 5), fought the Brassback from round 6 to 12 with all three units.
- **Extraction:** `go` to the landing zone, then `extract`, in batches.

## What worked
- The hit-chance breakdown is very clear, e.g. "50% to hit (base 75, cover -25)" and "80% (base 75, cover -25, flank +10, aim +20)". Choosing between aim, flank and cover is easy to read.
- THREATS names the next target and the hit chance, including "(lethal)". Brace showed "30% to hit (… brace -20)" and the number matched the rolls.
- Traps and "no awake enemy in sight" make the hand rules clear. The HAND NOTE warns before discards.
- Batches work well. `extract; go 0 -1; extract` brought three units home in one call.
- The mutation offers and the "regrow works only below mutation 12" rule were clear.
- Mutation "hide" (+4 max HP and +4 HP) was a strong pick. Ada went 13 → 17 HP.

## Problems
- **Repeated action lists:** Each `act` result on the ship repeats the full action list (about 60 lines). It fills the context fast. A short "LEGAL" summary would help.
- **Filler line:** "Rules: call observe." appears at the end of many results. It is unclear and adds nothing.
- **Dormant enemies listed as acting:** The turn order says "(acted: Blightling a [4] …)" even though the enemy is dormant and does nothing. This misleads about who acts.
- **Attack from range shows a large penalty:** At distance 4 the strider's attack got "distance -30" (three hexes gave -20). The rule is not stated anywhere I could see, so the player has to work it out.
- **Trap never fired:** Ada placed a trap at (2,-2) on the approach route. The apex stayed out of it, so I could not check the trap rule. Nothing in the state says what the trap will hit.
- **Speed after the boiler perk:** Brask's speed dropped 3 → 1 at once. The text says speed "sets only the turn order", but it also reads as a cost. Brask was then the last unit to act and the one the apex chased.
- **Cog's kill mutation:** The kill took Cog from 9 to 11. The warning only fires at 12, so the player can't see the "turns in N rounds" clock until it is too late. Cog then became "unstable" with Regrowth off.
- **Blight mutation is automatic:** At round 8, every unit got a free mutation level just from the blight counter, regardless of fights. The message is clear, but the timing is not obvious from the state until it fires.
- **`buy ripper` error:** The message says "Call the actions tool for the list", but it does not say which ship action is legal now.

## Balance
- **Brassback is strong for early units:** It took about 7 rounds of focused fire. Brask, a bulwark with the boiler, was hit for 6 damage three times (round 8, 9, 10) and dropped to 2 HP. The apex hit hard even with brace.
- **Blightlings are dangerous to the tinker:** A Blightling (4 damage, 75% to hit) took Cog from 10 to 2 HP in two turns while Cog attacked it at 50–80%.
- **Range is weak on the strider:** At range 4 the strider's hit chance was 55% before aim. It was the most useful attack once Cog and Brask had closed in.
- **Aim and flank are the best cards:** Aim + attack (3 AP) gave 75–95%. Brace alone reduced incoming hits to 30%.
- **Mutation "hide" and "claw" were the best offers:** "Regrow" healed only 1 per turn and only below 12. "Heart" costs speed.
- **Never used:** Escape, springs, lens, piston and piercer (no ship analysis for bio or apex yet). Steam trap was placed twice but never triggered. Ship seismograph not researched.

## Fun
- The Brassback fight was the highlight. The units split up, the apex hunted Brask, and the squad regrouped to finish it. Round 11 (Cog flank + Brask attack + Ada aim) felt tense and fair.
- Finding the perk boiler cache and the trap cache added some exploring.
- Watching the blight counter climb and forcing mutation choices made the expedition feel like it had a clock.
- Dull stretch: rounds 1–4 were mostly walking and waiting for enemies to come into sight. The "no awake enemy in sight" end-turn logic made waiting feel slow.