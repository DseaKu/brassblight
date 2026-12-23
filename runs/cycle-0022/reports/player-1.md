<!-- player 1 | seed 239484273 | ok true | agent turns 41 | 104 s -->
## Result

- The run ended in VICTORY in round 11.
- Three Blightlings were destroyed (kills 3/3). All three squad units extracted. Minerals carried home: 0.
- I used about 42 tool calls in total.
- No tool errors occurred, except one test move to an off-map hex, which the game rejected correctly.

## What I tried

- Scouted with Ada and Cog in round 1. Found a Blightling (d) at (5,3) in round 2.
- Woke d on purpose with Cog. Killed d in round 4, using aim, flank, attack, and jab.
- Found a second Blightling (f) at (2,8) in round 5. Killed f in round 7 with focus fire.
- Found a third Blightling (e) at (-3,9) in round 7. Killed e in round 9.
- Moved all units to the landing zone. Extracted Cog (round 10), Brask (round 10), and Ada (round 11).
- Tested these actions: move, go, attack, flank, climb, play aim, play brace, play jab, end_turn, extract, and a move to an off-map hex (`move 9 9`, rejected).
- Used `play brace` before ending turns with awake enemies in sight, to keep the card effect.

## What worked

- Dormant enemies stayed dormant until a unit came within 4 hexes. Ada at distance 5 did not wake d.
- Hit chance text was clear. It listed each modifier (base, flank, distance, aim, cover, brace). The predicted chance matched every roll.
- Flank moves gave +10 to hit, and the text said so.
- The SIGNS line and the kill count helped me find the enemies.
- `go` plus `extract` in one batch worked for returning units (for example `go 0 2; extract`).
- The batch stop rules worked. The batch stopped when a unit lost HP or an enemy woke.
- The BLIGHT counter and the rounds-left text gave a clear time limit.
- The draw and discard counts updated correctly. The shuffle happened when the draw pile ran out.

## Problems

1. **Pathing of `go` is hard to predict.** In round 1, `go 3 2` for Brask moved it 3 steps west to (-1,3). The target was east at (3,2). In round 5, `go 2 4` for Cog took 3 steps through (3,2) and (3,3) to reach (2,4), which is 2 steps straight. The route went around a unit, but the state does not say so.
2. **`play aim` with no target is unclear.** The card text says "[no target in range now: aim ends with this turn]". It does not say whether the card is spent or kept.
3. **Sign wording differs.** A sign said "senses movement". The far sign said "senses a trace". The text does not explain the difference.
4. **The THREATS prediction changes during the turn.** In round 3, the state said Blightling d "will move to (1,3), then attack Ada". After my moves, the real enemy turn attacked Cog. This is correct behavior, but a note that the forecast is updated after each move would help.
5. **The hand note is confusing at end of turn.** The note "with fewer than 2 AP left, the cards are kept when no awake enemy was in sight" is long. Cards are often discarded when an enemy is in sight, even with AP left. I had to read the rules text to be sure.
6. **Discard rule is costly.** Many cards (aim, jab, brace) were discarded at the end of turns with awake enemies in sight. This happened about six times. The state does not warn about it before the last action unless a HAND NOTE appears.
7. **No threat from the blight.** The BLIGHT counter reached only 8/12 by round 11. The BLIGHT WARNING line never appeared.

## Balance

- **Blightlings are too weak.** They hit for 3 damage. In the whole run they dealt only 6 damage to my units (Cog 3, Brask 3). No unit was in danger.
- **Blightlings never used multiple attacks.** Each enemy moved and attacked once per turn. Each one walked into one unit and was then killed by focus fire.
- **Aim is very strong.** Aim plus attack gave 85 to 95% hit chance. Almost every aimed attack hit.
- **Brace was used as a defense.** It cut enemy hit chance by 20. It was often the only card that was not wasted.
- **Jab is weak.** It does 1 damage. I used it only to finish or to add small damage.
- **Blightling HP (12) takes about four hits.** One kill needed about three units and two or three rounds.
- **Time limit is not tested.** The fight ended before the blight rose to the danger level.

## Fun

- **Interesting:** Waking a dormant Blightling on purpose and fighting it with three units. The flank bonus and aim combinations made choices feel real.
- **Interesting:** The sign and far sign lines. They made the hunt for hidden enemies feel like scouting.
- **Interesting:** Ada's range 4 let her attack from safe distance and keep out of reach.
- **Boring:** Long walks to the landing zone with `go` at the end. The enemies were weak, so the return trip had no tension.
- **Boring:** Many turns ended with unused AP and cards lost to discard.
- **Boring:** The blight pressure never mattered in this seed.