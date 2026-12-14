<!-- player 1 | seed 483162079 | ok true | agent turns 54 | 162 s -->
## Result

- Victory in round 15. Three Blightlings destroyed (kills 3/3).
- Cog and Brask extracted at (2, -1) in round 15.
- Ada died in round 15. The blight limit (12) reached, and her last HP was lost at the start of her turn.
- No game errors. One illegal input was tested and rejected with a clear message.
- About 72 of 80 tool calls used.

## What I tried

- Scouting with `go` and `move` across the map.
- Climbing onto a ridge at (4,-7) and moving back down.
- Ranged attack (Ada, range 4) and adjacent attacks (Cog, Brask).
- `jab`, `aim`, `brace`, and `mine` (Brask, round 4).
- Ending turns with unplayed cards, with and without an awake enemy in sight.
- Illegal input: `move 0 -5` from Brask at (4,-7).
- Coordinated attacks on one Blightling from several squad units.
- Extraction at the landing zone.
- I did not test the `flank` action itself.

## What worked

- Coordinated kill (rounds 3 to 5): Ada woke Blightling b. It hunted into the squad. Cog and Brask attacked it. The kill used flank bonuses.
- Hit chance lines show every modifier (base, flank, height, cover, aim, distance). This made each decision clear.
- The SIGNS line gave useful direction and distance for hidden enemies.
- Cards kept when no awake enemy was in sight (rounds 1, 2, 8). Cards discarded when an awake enemy was in sight. The rule text matched play.
- Brask kept its hand when an enemy came into sight during its turn, as the rule text says.
- Ridge height effect was visible. Brask hit a Blightling on a ridge at 60%. A Blightling hit Brask on plain at 90%.
- The batch stop on HP loss or enemy wake gave useful checkpoints.
- The illegal `move` error named the reason (distance 4, not adjacent).

## Problems

1. **`go` ends the turn silently and discards cards.** When `go` spends the last AP, the turn ends. Cards are then discarded. Examples: Cog in round 3 lost brace and aim. Cog in round 6 lost aim and jab. Cog in round 11 lost aim and jab. The HAND NOTE appeared only in the earlier actions list, not in the `go` result. Suggest repeating the warning in the `go` result.
2. **Jab cards with no target.** Ada held two jab cards in round 4. No enemy was adjacent, so both were discarded at end of turn. Ada had no way to reach an adjacent hex with AP left.
3. **Blight timer wording is unclear.** Round 1 said "limit in 14 rounds". The level reached 12 in round 15. "Limit in N rounds" does not say when the level reaches the limit. Suggest a clear countdown, for example "reaches 12 in round 15".
4. **No warning for lethal blight.** At 12, each unit loses 1 HP at the start of its turn. Ada had 1 HP at round 14 and died at the start of round 15. The state did not say that Ada would die. Suggest a line that names each unit that will die next turn.
5. **No healing.** The rules and state give no way to heal HP. Ada went from 10 HP to 1 HP over rounds 10 to 12 and could not recover.
6. **Mineral has no use.** Mining gives "+1 mineral" and the state says "no use in this fight yet". Mining costs 1 AP. The purpose is unclear.
7. **Aim lasts only one turn.** I played aim in round 2 with a dormant enemy in sight. No attack followed, so the card was wasted. The rules say aim lasts "this turn". This is correct, but the player has little reason to hold it.
8. **Turn order hint in RETURN lines changes.** The RETURN line lists units in a different order from the real turn order. It is hard to follow.

## Balance

- **Blightling too strong for a lone unit.** Blightling f hit Ada at 75% in rounds 10, 11, and 12. That was 9 damage on a 10 HP unit.
- **Squad damage too slow.** Attacks deal 3 damage for 2 AP. A 12 HP Blightling needs about four attacks. Each kill took two or three squad turns.
- **Jab weak.** Jab deals 1 damage for 1 AP. It only acted as a finisher.
- **Aim strong.** +20 to hit made many attacks above 85%. I played aim almost every turn it was in hand.
- **Ridge effect strong.** A 30-point swing (90% vs. 60%) changed which unit should attack.
- **Blight timer too short.** With 6 enemies and a long map, 15 rounds left little time. The end was a rush.

## Fun

- **Interesting:** Rounds 4 and 5. Three units attacked one Blightling from different sides. Cards and flank bonuses made each choice matter.
- **Tense:** Round 13. Ada had 1 HP. Her attack killed the third Blightling.
- **Interesting:** Ridge climbing changed hit chances sharply. It made position matter.
- **Boring:** Long walks to scout. Enemies were not found until round 5. Many turns ended with no action.
- **Frustrating:** Discarded cards (aim, jab, brace) after `go` or when no target was adjacent. These turns felt wasted.
- **Frustrating:** Splitting the squad. Ada alone took three hits and could not return before the blight limit.