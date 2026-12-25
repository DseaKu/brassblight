<!-- player 2 | seed 240259452 | ok true | agent turns 55 | 139 s -->
## Result

- Rounds played: 13 (expedition 1, Rustmoor). Result: RETREAT. Three units extracted. The Brassback was never engaged.
- Actions done: about 70 tool calls. Ship: analyse minerals, research plating, fit plating, launch.
- Kills: Blightling a (round 5, Brask) and Blightling c (round 10, Cog). Bio material: 3 gained.
- Errors: none from the game. One rejected input (`move 5 5`, not adjacent) gave a clear error text.

## What I tried

- Ship: analyse, research, fit, launch.
- Movement: `go` to caches, `move` steps, a multi-step batch (`move; move; attack`).
- Cards: brace, jab, aim, and surge from a cache.
- Caches: searched a trap cache (Ada) and a surge cache (Cog).
- Mining: mine a rock with Brask, Ada and Cog.
- Combat: flank (Cog flanked Blightling c), attack, aim + attack, and attack + jab.
- Traps: placed one steam trap (Ada, round 6). It never triggered.
- Pod: Brask absorbed a blight pod (round 8).
- Repair: Cog repaired itself twice (+4 HP each).
- Mutation: chose bonuses for Ada, Brask and Cog.
- Extract: moved to the landing zone with 0 AP, then extracted all three units.

## What worked

- Hit chance text shows each modifier. Example: `85% (base 75, flank +10, aim +20)`.
- Flank worked. Brask and Cog killed Blightling a with flank and aim (round 5).
- The "turn ends by itself" rule and the batch stops were clear.
- Extract at 0 AP on a landing-zone hex worked as the text said.
- The retreat result text gave the materials and the unit list.
- Surge gave the stated net +1 AP (2 AP, minus 1 for the card).
- Hand notes warned before discards.

## Problems

1. **Blight clock is hard to read.** From round 6, every unit gains mutation with no kills. Brask reached mutation 12 at round 12 ("turns in 3 rounds"). Cog and Brask had 4 rounds or less left by round 11. The start state shows "turns in 19 rounds" but not the shared blight pace.
2. **Mutation offers are confusing.** Brask's state changed between turns. After the absorb, the text said "level 3, all 3 bonus levels reached, 2 bonuses to choose." After one choice, it said "also has the bonus of mutation level 3" and listed a new offer. It is unclear which offer is open.
3. **Absorb cost is not shown.** The absorb result did not warn about the earlier turn time. Brask's "turns in" number dropped from 10 to 6 in one step. The warning only appears at mutation 12 or more.
4. **Search needs AP after a move.** `go 2 2` moved Cog onto the cache and used all AP. Search was then not possible. The `go` text does not warn about this.
5. **AP display after surge.** After surge, Cog showed "AP 3/3" although the max is 3 and it had 3 AP. The max AP and the current AP look the same, which is confusing.
6. **Trap result is not shown.** Ada's trap at (-2, 3) was placed in round 6. The state shows "TRAPS: (-2, 3) placed by Ada," with no note on whether any enemy passed near it.
7. **Apex path is not shown.** At round 10 the Brassback was "10-12 hexes" away. The state gives no travel time. The team could not plan a route to it in time.

## Balance

- **Too weak: basic attack (3 damage).** A Blightling has 12 HP. Killing one took about 4 attacks and 2 to 3 units over 3 rounds.
- **Too weak: jab (1 damage).** Jab only helped as a finisher.
- **Too strong: Blightling damage.** Blightling c hit Brask for 4 at 75% in round 9. It hit Cog for 4 in round 4 and again in round 5. Cog fell to 2 HP.
- **Unclear: steam trap.** One trap was placed and not triggered. The value is unknown.
- **Unused:** escape, springs, seismograph, piercer, lens, piston (no ship research beyond plating).
- **Surge:** useful. It gave one more action for an attack and a move.

## Fun

- **Good:** the flank and aim kill of Blightling a in round 5. Two units worked together, and the odds were tight.
- **Good:** the mutation choices. Thick Hide and Brass Claw changed the feel of each unit.
- **Good:** the time pressure from the blight clock created real decisions. The squad chose to extract early.
- **Boring:** about 6 rounds of walking and waiting. The apex stayed far away. Most turns had no enemy in sight.
- **Boring:** Brask and Cog spent AP on jab and brace with 50% to 60% hit chances. Many turns were low-impact.