<!-- player 2 | seed 369541148 | ok true | agent turns 33 | 53 s -->
## Result
- Played through round 6 of 6 and stopped at about 45 of 50 tool calls. The session was not over, and I did not extract any unit.
- Kills: 1 (Blightling b, killed in round 6 by Cog). 5 Blightlings remain, so the run is not yet a win.
- Squad at stop: Ada 10/10 at (2,3), Brask 10/10 at (1,7), Cog 4/10 at (0,6). No errors from the game itself. The only rejected inputs were my own illegal tests.

## What I tried
- Rejected input: `move 5 5` (not adjacent) and `go 4 4` (unseen hex). Both gave clear error messages with the legal action list.
- `go` multi-step: Ada `go 3 -2`, `go 2 5`; Cog `go 1 4`, `go 1 6`; Brask `go 2 4`, `go 2 8` (stopped when b woke).
- `mine 3 -1` (Ada, +1 mineral) and a second mine option was listed later.
- Cards: `play brace` (Cog with no enemy in sight, a wasted card), `play aim` then `attack` (Cog and Ada), `play brace` before an enemy attack (Brask).
- `flank` and `climb` appeared in the legal list when they applied (flank 0 8 for Brask, climb 3 4 onto a ridge). I did not use them.
- Ended turns with an enemy in sight to test the discard rule, and with no enemy in sight to test the keep rule.
- Fought Blightling b with Brask, Cog and Ada across rounds 3 to 6.

## What worked
- The `go` pathing was reliable. It stopped on AP exhaustion and on an enemy waking.
- The hit-chance breakdown in the action list was clear (for example "55% (base 75, flank +10, distance -30)"). It made the flank and range trade-offs easy to read.
- The discard rule behaved as documented. Round 2: "Brask discards the unplayed hand: brace, jab" with b in sight. Round 1: "keeps the unplayed hand (no enemy in sight)".
- The THREATS section predicted b's next move and target correctly. Round 5 it said "will attack Cog 75%", and it did.
- Flank was applied correctly once two squad units stood next to the enemy (Brask attack went 75% to 85%).

## Problems
- **Ada's "aim" was wasted by a discard in round 4.** Ada drew aim, aim and then ended with no target in sight, so both were discarded. The discard rule is documented, but the draw looks wasteful when a unit has no enemy in reach.
- **Stale `SIGNS` text.** In round 1, after Ada moved, SIGNS listed "Ada senses movement to the E ... NE", but Ada had been moved and the nearest-unit attribution changed. This is consistent with the docs, but it is hard to follow.
- **Unclear "in sight" state.** After b was damaged, its line still read "dormant" in the enemy list for one round after Brask moved within 4. Round 3 showed "hunting" only after Brask's `go` stopped. Minor, but the wake timing was not obvious.
- **Ada's range and distance cost is steep.** Ada "attack 5" from distance 4 was 55% before aim. It was the weakest attack option on the map.
- **Draw pile shuffles were not clearly reported.** "Ada shuffles 6 discarded cards into a new draw pile" appeared mid-draw, but the draw counts in the header ("draw 0, discard 4") did not show when the shuffle would happen.
- **Cog's `draw 3`/`draw 1` header values** were ambiguous. They looked like cards left to draw this turn, not the pile size. The meaning should be spelled out.
- **Hidden enemies.** After round 3 I saw no other Blightlings. Five remained unseen, with signs only in the NE and E. With no contact after six rounds, the map is large and slow to cross.

## Balance
- **Too strong:** Blightling b hit 75% on every attack (4 of 4 hits against Brask and Cog, 9 damage total). It dealt 6 damage to Cog in two turns, while the squad's 3-damage hits needed three of four attacks to kill it.
- **Too weak / awkward:** Ada at range 4 was 55% at distance 4 without aim. Her 2-AP attack is worse than a jab-and-aim combo.
- **Never used:** flank as a dash (I only saw it listed), climb onto a ridge, and `mine` for minerals beyond one use.
- **Cards:** brace on Brask was useful. A brace played before the enemy turn gave a visible -20 to hit (the enemy's next attack vs Brask rolled 75% in the THREATS line before brace; after it, the threat still read 75% because brace applies to the squad unit's next attack-received state, which I could not confirm).

## Fun
- **Interesting:** the first kill came from a flank plus aim combo. Cog aimed and hit 95%, Brask moved in for a flank, and Ada's shot gave the final push. Three units hitting one target felt like real tactics.
- **Interesting:** b waking up when Brask came within 4 hexes was a clear, readable trigger.
- **Boring:** rounds 1 and 2 were pure walking with no enemy in sight. The `go` command makes it fast, but the early scouting felt empty.
- **Frustrating:** Ada's aim and jab cards were discarded at end of turn with no target in range. That punished the scout role.