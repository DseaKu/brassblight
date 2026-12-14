<!-- player 1 | seed 657243329 | ok true | agent turns 41 | 95 s -->
## Result

- Rounds played: 11 (session ended by my tool budget, not by a game end).
- Actions done: about 47 tool calls, including scouting, attacks, cards, mining, climbing and flanks.
- Kills: 3 of 3 required. The third kill came in round 11 (Blightling e).
- Extraction: not done. No squad unit has extracted. Three Blightlings remain. The blight level is 8/12 at round 11.
- Errors: none from the game engine. Several of my own batched inputs were rejected or applied to the wrong unit (see Problems).

## What I tried

- Ada: scouted north, attacked at range 4 with and without aim, climbed a ridge, mined a rock, tested `extract` off the landing zone, and tested an off-map move.
- Cog: scouted, used `play aim` and `play jab`, attacked, mined a rock, and moved through flank hexes.
- Brask: used `flank` (it woke a dormant enemy as warned), `attack`, `play brace`, `play aim`, and `climb`.
- Batches: I used several `act` batches with `;`. I also tested a batch with an extra `end_turn` after an auto-ended turn.

## What worked

- Range attacks: Ada hit at distance 2 to 4 with the shown hit chance. The chance changed with flank, aim and distance as the text said.
- Flank: adjacent squad units gave +10 to hit. The `flank` action showed the wake warning before I used it.
- Aim: `play aim` then `attack` gave 95% in good cases. The result text matched the displayed chance.
- Sensing: SIGNS gave useful direction and band. The band changed from "4-6" to "1-3" as I moved closer.
- Hand rules: unplayed cards were kept when no awake enemy was in sight. They were discarded when an awake enemy was in sight. The HAND NOTE line predicted this correctly.
- Error messages: illegal `move`, `go` onto a ridge and early `extract` gave clear reasons.
- Ridge `climb` worked and the state showed the height text.

## Problems

1. **Batch steps run on the next unit.** In round 1, `go 0 -1; go 0 -2; play aim` ran the aim card on Brask, not Cog. Cog had 0 AP, so the turn passed silently. The output says "Brask plays Aim". The player may not notice.
2. **Extra `end_turn` in a batch skips the next unit.** In round 8 I sent `move 1 -7; move 1 -8; end_turn`. Ada used all AP and ended. The last `end_turn` then ended Cog's turn with 3 AP unused. Round 11 showed the same result. A batch should stop when the active unit changes, or warn about it.
3. **`go` stops on a ridge but the batch continues.** `go 1 -5` gave the ridge error, but it was in a batch and the error text is long. Consider a shorter reason.
4. **Dormant enemy in sight without a warning in the first batch.** In round 4, `flank 3 -6` woke Blightling a. The warning text said "[wakes Blightling a]", but the batch still ran the next attack. Automatic stop on wake would help.
5. **Missing information:** The state does not show which enemy is out of sight after a kill. "3 more enemies out of sight" is clear, but I could not tell whether their sign was the same unit. The BLIGHT line does not say how many rounds remain for extraction after kills.
6. **Unclear rule text:** The hand rule has two clauses. A unit with fewer than 2 AP "keeps" its hand only if no awake enemy was in sight at turn start. I could not tell from the text which case applied in some turns.
7. **Turn order:** Blightling e moved and attacked in the same round it appeared. The order line was easy to read. I did not see a problem here.

## Balance

- **Blightlings are strong against the squad.** Blightling d and e hit 75% and did 3 damage. Squad units have 10 HP. Cog fell to 4 HP after two hits.
- **Squad hit rate is low at range.** Ada's attack at distance 4 was 45%. Flank and aim were needed for good odds.
- **Aim is the best card.** It gave +20 for 1 AP. Most kills used aim or flank.
- **Brace felt weak.** Brace cost 1 AP and gave -20 to hit on the unit. Enemies still hit at 75% on Brask (braced) in round 9 and at 75% in round 10 when the brace had expired.
- **Jab is weak.** Jab does 1 damage. It was useful only as an add-on after an attack.
- **Mining is weak.** Mining gave +1 mineral. Minerals had no use in this prototype.
- **Blight pace:** The blight rose 1 per round from round 4. At round 11 the level was 8/12. Extraction time looked tight with three Blightlings left.

## Fun

- **Good:** The first kill took three rounds of attacks, flanks and aim. It felt like a planned fight.
- **Good:** Scouting into fog with the SIGNS line gave real tension. Two enemies woke at unexpected times.
- **Good:** Late fights with a 3-HP enemy and a 4-HP squad unit were tense.
- **Boring:** Many turns were only walking with no contact. The landing zone was far from the fight.
- **Boring:** Turns with no awake enemy in sight had nothing to do but walk.
- **Frustrating:** Batch mistakes (Problems 1 and 2) cost my AP and skipped units. This is more about the tool than the game, but it changed the result of several turns.