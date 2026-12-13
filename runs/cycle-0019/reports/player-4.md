<!-- player 4 | seed 841090427 | ok true | agent turns 29 | 81 s -->
## Result

- Rounds played: 7 (round 7 ended with Brask's turn still open).
- Tool calls used: about 44 of 50. The session was not over.
- Actions done: about 35 moves, 2 mines, 2 cards played (brace), 6 end-turns, and 3 illegal inputs.
- Kills: 0. Extracted: none.
- Errors: no crashes. Three illegal inputs returned clear error text.
- I found one Blightling (id 5, at (12, -1)). It stayed dormant. I did not attack it.

## What I tried

- Scouted with all three units toward the south, south-west, and east.
- Used `go` to walk units along known hexes.
- Tested `move` to a hex that was not adjacent (`move 3 3` from (1, 0)). Result: clear error.
- Tested `go` to an unseen hex (`go 0 8`). Result: clear error.
- Tested `go` into a rock hex (`go -2 10`). Result: clear error.
- Mined rock at (2, 1) with Brask. Mineral count rose to 1.
- Played brace with Brask and with Ada.
- Let cards end the turn unplayed, to test the discard rule.

## What worked

- `go` moves units along the shortest path and stops when AP runs out.
- The error messages for illegal moves were clear and listed the legal actions.
- The mine action worked as stated. The mined hex became scrub and the mineral count rose.
- Brace showed as "braced" on the unit and reset at its next turn.
- The SIGNS line changed correctly as Cog moved (NE 4-6, then E 4-6).
- The HAND NOTE warned that cards would be discarded at end of turn.
- The blight counter rose from round 4 as documented (1/12 at round 4, 4/12 at round 7).

## Problems

- **Dormant enemies still discard cards.** From round 6, Blightling b was in sight but dormant. At the end of round 7, Ada discarded "jab" and Cog discarded "brace, jab". The rules say discards happen when an enemy is in sight. Dormant enemies do nothing, so the discard feels unfair. The rules text should say this, or dormant enemies should not count.
- **Map text is hard to read.** Unseen hexes appear as blank gaps inside rows. I miscounted columns three times and tried to move to hexes that were not seen. A coordinate ruler per row would help.
- **Sign direction may be unclear.** At round 6, Brask at (8, -2) saw b at (12, -1). The SIGNS line said "SE, 4-6 hexes". b is mostly east of Brask. This may be correct, but the rule for direction is not clear to a player. A note in the rules would help.
- **Turn-order text is long.** Each `act` result repeats the full rules block. This costs a lot of context per call.
- **No stop condition is shown for scouting.** Six rounds passed with no contact. The state does not show how far enemies are from the landing zone.

## Balance

- **Too slow to find enemies (not yet tested in combat).** Six rounds of scouting found one Blightling. The blight rises from round 4, so the squad spends most of its time walking.
- **Blightling b is tougher than a squad unit.** It has 12/12 HP and damage 3. A squad unit has 10/10 HP and damage 3. I did not test a fight, so this is only a stat comparison.
- **Cards are wasted without enemies.** Any card in hand is lost at end of turn while a dormant enemy is in sight. That makes the card system punish the player for scouting.
- **Never used:** aim, jab (no adjacent enemy), flank, climb, and extract.

## Fun

- **Boring:** rounds 1 to 6 had no contact. The turns were mostly `go` calls with no decisions.
- **Interesting:** the SIGNS line gave a real hint about where a hidden enemy was. Finding b at (12, -1) felt like a discovery.
- **Interesting:** the mine action gives a small reward and changes the terrain. It felt useful in a small way.