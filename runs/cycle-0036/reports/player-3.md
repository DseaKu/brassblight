<!-- player 3 | seed 81766 | ok true | agent turns 58 | 108 s -->
## Result

- Expedition 1 on Rustmoor ran for 14 rounds.
- The Brassback (apex) was destroyed in round 14 by Brask. The squad collected 2 apex parts and 1 bio material.
- Kills: 2 (Blightling e in round 7, the Brassback in round 14).
- Cog died in round 11.
- The run did not end. No unit extracted, so no VICTORY was reached. The tool-call limit stopped the session.
- I made about 80 tool calls. Several batched actions were rejected. Each rejection stopped the batch as documented.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`, then `launch`. Also tried `hire sabeth 2` with no minerals left (rejected).
- Movement: `move`, `go` to a far hex, `go` to a cache, `go` to a hex that was not seen yet (rejected), `climb` (Brask and Ada), `flank`.
- Cards: `play aim` with 2+ AP, `play brace`, `play jab`, `play trap` (several hexes), `play aim` with no aim card (rejected).
- Attacks: `attack` at range 1 and range 2–3 with the strider, with and without aim.
- Utility: `search` (caches), `mine` (rock to scrub), `repair` (at full HP, rejected; at 6/13 HP, worked), `mutate` (all bonus keys).
- Invalid inputs: `move 9 9` (off map), `mine` on scrub (rejected), `go` onto a ridge (rejected with a clear hint).

## What worked

- The `analyse` / `research` / `fit` chain worked as written.
- `search` gave the item (trap x3) or the perk (barrel, +1 range). The barrel perk gave Cog range 2.
- `repair` restored 4 HP for Ada. `regrow` added +1 HP each turn.
- `flank` gave +10 to hit for the squad. The flank text was clear.
- The batch stop rules worked. The batch stopped when a turn ended, a unit was hit, or an enemy woke.
- Traps were placed and listed in the TRAPS line with their owner.
- Hit chances in the ACTIONS list were accurate. The attack result matched the shown chance.
- Ada's deck reshuffled when the draw pile was empty. The log said so.

## Problems

1. **Ship output shows errors for good steps.** In the first ship call, the three successful actions appeared under an `ERROR` tag. Only `hire sabeth 2` failed. The mixed output is confusing.
2. **Wrong unit in an error message.** After Ada ended its turn, `mine 3 -4` (sent in the same batch) was rejected. The message said "not adjacent to Cog at (-2, 6)". It should name the unit that was meant, or say that the turn had already changed.
3. **Mutation rules are unclear.** Every unit gained mutation each round, even with no kills. Blight counts rose 1 per round. The state shows "mutation 4/15 (level 1, next at 6)" and "level 2, next at 9". "Level" and "mutation" are two numbers. The meaning of "next at" is not explained.
4. **"Turns in N rounds without kills" is not explained.** The countdown went from 19 to 4. I did not know what happens at 0.
5. **Mutation offers appear on another unit's turn.** The log says "Brask reaches mutation level 1 ... Brask chooses in the turn of Brask". Players can miss the choice. The message "Choose the bonus of level 2 first" (round 14) is hard to read.
6. **`go` routes are long.** Brask's `go 5 -5` took a 6-step route for a 5-hex distance. `go 2 -5` gave a 10-step route. The route is not explained.
7. **Hand and deck limits are hard to plan.** Each mech has a 6-card deck. Aim and brace were discarded at end of turn when the unit had 1 AP. The HAND NOTE helps, but the 6-card cycle makes cards run out in about 3 turns.
8. **Lethal warning came too late for me.** The state showed "(lethal)" for Cog at 5 HP. I still attacked with Cog from an adjacent hex. Cog died on the next apex attack. This was my choice. A stronger warning before an attack that leaves a unit lethal would help.
9. **Missing information.** The state does not show the bonus that each mutation level gives in one line. For example, "hide +4 max HP" is shown only after the choice. "Each level ignores 1 carapace point" is shown only in the attack text.

## Balance

- **Brassback (apex) hits hard.** It did 5 damage at 50% (cover) and 6 damage on Brask. A unit with 10 HP died in two hits.
- **Blightlings hit hard early.** Blightling e hit Ada for 4 three times at 75%.
- **Aim is very strong.** `play aim` (+20) gave 85–95% hits on the apex. But aim costs 1 AP, so it needs 3 AP to be useful.
- **Brask (bulwark) is the best tank.** `hide` gave +4 max HP and +4 HP. Brask stayed at full HP for most of the fight.
- **Cog (tinker) was weakest.** It had 10 HP and no repair. It was lost in round 11.
- **Ada (strider) was useful.** Range 4 let Ada attack from a distance. The strider also took the first hits from Blightling e.
- **Traps were never used against enemies.** I placed 4 traps. None triggered. The apex and Blightlings did not walk over them.
- **Not tested:** lens, piston, piercer, ripper, rampart, agna, corvin, the bio and apex analyses, and steam heart (except as a choice). The steam heart and boiler effects were not tried.

## Fun

- The apex fight was the best part. The Brassback hunted, moved into the squad, and attacked. The squad had to rotate attacks and use flank.
- Brask's flank with a 10% bonus, followed by an aim attack from Ada, gave the final hits. It felt like team play.
- Repair and regrow made Ada survive two Blightling hits.
- The dormant Blightlings woke when I came near. This made scouting feel tense.
- The long gaps with no enemy in sight were boring. Many rounds were only movement toward far caches and wrecks.
- The blight counter reached 9/15 by round 14. It gave a clear clock, which added pressure.