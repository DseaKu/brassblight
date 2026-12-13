<!-- player 1 | seed 877783176 | ok true | agent turns 44 | 108 s -->
## Result

- Rounds played: 9 (the run did not end). The run stopped at about 45 tool calls. No SESSION OVER message appeared.
- Kills: 1 of 3 (Blightling e, round 6).
- Actions done: move, go, play aim, play brace, mine, climb, attack, end_turn, and several turns with no action.
- Units extracted: none. I did not test extract.
- Errors: two illegal inputs were rejected with clear messages (`move 5 5` in round 1, `attack 9` in round 9).

## What I tried

- Round 1: Ada, Cog and Brask scouted south and north-east with `go`. Brask played brace with no enemy in sight.
- Round 2: Brask mined a rock at (3,-3). Brask played brace again.
- Round 3: Cog walked to within 4 hexes of dormant Blightling e at (-7,12). The go stopped with "enemy woke". Cog then moved onto scrub.
- Rounds 4 to 6: Ada and Cog fought Blightling e with aim, attacks, flank and brace. Brask climbed onto a ridge at (-5,7).
- Rounds 7 to 9: Scouting west and south. A SIGNS line appeared in round 8. A second dormant Blightling c was seen at (-12,7) in round 9.

## What worked

- Illegal inputs return a clear error with the legal action list.
- `go` stops at the right moment: out of AP, enemy in sight, enemy woke, or target reached.
- Hit chance text lists each modifier. Example: round 6, Ada "85% (base 75, flank +10, distance -20, aim +20)".
- The flank bonus appeared when Brask stood next to the target.
- Brace cut the enemy hit chance on Cog from 50% to 30% (round 4).
- The hand note warns before cards are lost at end of turn.
- A kept hand shows the reason: "an enemy came into sight during the turn".
- The SIGNS line gave a direction and a distance band (round 8: "senses movement to the SW, 4-6 hexes away").

## Problems

1. **Dormant enemies cause card loss.** A dormant Blightling in sight counts as "an enemy in sight". Ada lost jab and aim at the end of round 3. Cog lost jab, jab in round 3. Ada lost jab and brace in round 9. The state does not say that dormant enemies count.
2. **Brace played with no enemy.** In round 1, Brask played brace with no enemy in sight. The card went to the discard pile with no effect. The card text does not warn about this.
3. **Minerals have no use.** The state says "no use in this fight yet". Mining gave +1 mineral and nothing else was possible.
4. **No healing rule visible.** Brask stayed at 7/10 HP for the rest of the run. The rules do not say if HP recovers.
5. **Blight timing is not clear from the start.** The first line says the level rises from round 4. Round 4 showed BLIGHT 1/12. Round 9 showed 6/12. The end level and its effect on the run are not shown.
6. **Scouting is slow.** Each unit moves 3 hexes per turn. After 8 rounds the squad had found only 2 of 6 Blightlings.

## Balance

- **Blightling:** 12 HP and 3 damage. One kill took about 6 attacks across 3 rounds. Many attacks missed at 40 to 50%.
- **Enemy hit chance:** 75% against a unit with no brace. This made the enemy hit often.
- **Aim and flank:** together they gave 85% hit chance. These are very strong.
- **Jab:** 1 damage only. I never found a good time to use it.
- **Brace:** useful. The 30% result in round 4 saved Cog.
- **Range 4 attacks:** distance 3 costs 20 points of hit chance. Attacks from range were weaker than adjacent attacks.

## Fun

- **Interesting:** the first kill used aim, flank and a brace. Each unit had a clear role.
- **Interesting:** walking within 4 hexes of a dormant enemy woke it. The enemy then came to the squad. This is a clear tension.
- **Frustrating:** cards lost at end of turn, when a dormant enemy was only in sight. The player cannot easily avoid this.
- **Boring:** long scouting turns with no sign of enemies. Most turns in rounds 7 to 9 had no decisions.