<!-- player 4 | seed 630370461 | ok true | agent turns 31 | 43 s -->
## Result
- Played 4 rounds (round 4 ended with Cog's turn still open). I used about 46 of 50 tool calls. The session was not over and no run outcome was reached.
- Actions: 9 moves, 1 mine, 1 attack, 2 card plays (aim), several end_turns. No extractions, no kills, and no squad unit was damaged.
- Errors: 3 rejected inputs, all from my own bad guesses (`move 5 5` on an unseen hex, `move 4 -5` and `move 5 -1` into rock). Each rejection listed the legal actions, which was helpful.

## What I tried
- Landing, then Ada, Cog, and Brask each scouting in different directions for 3 rounds before contact.
- `move` onto a non-adjacent hex and onto rock (rejected).
- `play aim` on Ada, then a move, to see whether aim persisted (it is discarded at turn end).
- `mine 3 0` and `mine 4 0` on Brask, to test mining.
- `attack 5` from distance 3 with Ada (aim not played that turn).
- Watching the enemy turn, the deck reshuffle, and the THREATS section.

## What worked
- Legal-action lists are clear: AP cost, terrain, and hit chance are shown per option.
- `attack 5` showed the hit breakdown (base 75, height -15, distance -20 = 40%) before committing. That is a clear, useful display.
- Fog and dormancy behaved as described. Blightling `e` stayed dormant at distance 5 from Ada and did nothing.
- The deck reshuffle worked as described: Ada's 6 discards were shuffled in at the start of round 4.
- Mining gave +1 mineral each time and turned rock into passable scrub.
- THREATS correctly predicted "b will attack Ada: 75%" and the enemy then moved adjacent and held its last AP.

## Problems
1. **Error text leaks hidden terrain.** `move 5 5` returned "(5, 5) is rock" for a hex that the map showed as unseen. The fog is supposed to hide it, so an unseen hex's terrain should not appear in an error.
2. **Asymmetric scouting is slow.** Enemies are first seen in round 3 at distance ~4–5. Two rounds of scouting with 3 AP per unit produced no contact. A "where are they" hint would help, or a bigger early-round cost for going far.
3. **Turn-order text is confusing.** "Blightling b [5] (spd 5)" appears between Ada and Cog, but "unknown enemy" slots are shown as well. It is not clear which enemies act at which slot, or why b moved after Ada ended. The turn order is also repeated each action, which is noisy.
4. **Map rendering is hard to read.** Fog-remembered hexes use the same glyphs as visible terrain (`,` `;` `~` `%`), and the map keeps changing row lengths (e.g. row r=-1 gets `.` at the far right). It is easy to misread what is in sight.
5. **Stale "unknown" vs. "remembered" terrain.** Hexes I had seen earlier showed as remembered terrain, and the rock at (5,-1) turned out to be rock while the map showed `#` for remembered rock. No real inconsistency, but I could not verify it without more calls.
6. **Card hand state is confusing.** After `end_turn`, the events say "discards the unplayed hand" but the unit's hand reads "empty" only in the next UNITS block. Cards seemed to persist between turns in some outputs (e.g. Cog's `brace, aim` were not discarded until after its turn). Clarity needed.
7. **Duplicate-card draws.** Cog drew `brace, brace` in round 4, which is fine, but the state did not say whether the deck contains duplicates.

## Balance
- **Too weak early:** the scouting pace. Brask and Cog spent all four rounds walking and contributed nothing.
- **Aim** was used once and wasted: it gives +20 to the next attack this turn, but I had no target in range, so the card was discarded at turn end.
- **Brace** was never tested in an enemy attack.
- **Jab** was never used (no adjacent enemy).
- **Ada at 40%** hit chance from range 3 on a ridge target. Her first attack did 3 of 12 HP. Blightlings have 12 HP and the squad 10, so one range-4 unit will need several attacks per kill.
- **Blightling b** could walk 2 hexes and still had 1 AP left over, which is a bit wasteful but correct per the rules.

## Fun
- **Interesting:** the moment a dormant enemy woke (b, after Ada came within 4) and then climbed a ridge. Threat prediction made the next move legible.
- **Interesting:** the 40% attack preview showed the height cost clearly.
- **Boring:** the first three rounds were pure walking. No choices with weight, and no contact until round 3.
- **Boring:** `end_turn` with 3 AP unused happened twice (Ada round 2, Cog round 3). The turn-ending cost is hard to see before committing.