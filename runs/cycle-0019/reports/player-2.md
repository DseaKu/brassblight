<!-- player 2 | seed 532218924 | ok true | agent turns 44 | 98 s -->
## Result

- Rounds played: 10 (the session was not over; I stopped at 45 of 50 tool calls).
- Actions done: about 40 game actions (moves, go, attacks, flanks, cards, mines, climb, extract test).
- Kills: 1 of 3 needed (Blightling f, round 5).
- Squad: Ada 7/10 HP. Brask and Cog at 10/10 HP. No squad unit lost.
- Errors: no crash. Two illegal inputs returned clear error text (see Problems).
- The 5 other Blightlings were never found. No SIGNS line appeared in any round.

## What I tried

- Scouted south, south-east, east and west with `go` (Ada, Cog, Brask).
- Illegal input: `move 5 5` (non-adjacent, unseen hex). Got a clear error and the legal list.
- Round 2: Brask `climb 2 1` onto a ridge. Result: Brask on ridge, 1 AP left.
- Round 2: Brask `play brace`. Result: card went to discard, status showed "braced".
- Round 3: Ada moved to (0,6), woke Blightling f at distance 4, then `attack 9` at 45% (distance -30). Missed.
- Round 4: Ada `play aim`, then `attack 9` at 95%. Hit for 3.
- Round 4: Cog `flank 1 6`, then `attack 9` at 85%. Missed.
- Round 5: Ada aim + attack (95%, hit). Cog aim + attack (95%, hit). Brask `move 1 7` + `attack 9` (85%, hit). f destroyed.
- Brask `mine 4 5` with 1 AP left. Result: +1 mineral, rock became scrub.
- Illegal input: `extract` from (5,7). Got a clear error that named the nearest L hex.
- Ada `climb -3 10` (2 AP). Result: Ada on ridge, 1 AP left.

## What worked

- `go` moved units along known hexes and stopped at 0 AP, with a clear reason.
- Attack and flank text showed the exact hit chance and its modifiers (base, distance, aim, flank).
- Aim plus flank reached the clamp of 95%. The breakdown made the math easy to check.
- Cards kept or discarded at end of turn followed the stated rule. Reshuffle messages were clear.
- Illegal action errors listed the legal actions again.
- The THREATS block showed the next attack and its hit chance.

## Problems

1. **Discard rule with a dormant enemy in sight.** Cog in round 2 had no adjacent enemy. The dormant Blightling was in sight, so `aim` and `jab` were discarded at end of turn. The player could not avoid this except by playing cards for no effect. The rule is correct, but it is harsh for dormant enemies.
2. **Wake-up has no preview.** Ada's move to (0,6) woke Blightling f at distance 4. The `actions` list did not warn that the move would wake it. The result text reported it only after the move.
3. **Speed text does not match movement.** Blightling f shows `speed 2`. In round 3 it moved 3 hexes ((0,10) to (0,7)) and used all 3 AP. It is unclear what speed means for enemies.
4. **Sensing never showed a sign.** No SIGNS line appeared in 10 rounds. The squad went to (0,12), (-3,12), (6,2) and (5,7). The 5 hidden enemies never came within 6 hexes of the squad. This may be normal, but I could not confirm that sensing works.
5. **Mineral has no use.** The state says "no use in this fight yet". Mining gave 1 mineral and nothing else.
6. **Scouting cost.** Each round used 3 or more calls. Finding the enemies took most of the budget. Exploring with `go` is slow when the map is large and the enemies are far.
7. **Unclear wording.** "Blightling f [9]" uses the letter from the map. The letter changes when the enemy count changes. Simple names would be clearer.

## Balance

- **Ada (range 4)** was the strongest unit. She hit from distance 4 at 45%. With aim she hit at 95%. She took the first hit from the Blightling in round 4 (HP 10 to 7).
- **Melee units** hit at 75% to 85% with flank. Each one used 2 AP per attack.
- **Blightling** had 12 HP. It needed 4 hits of 3 damage. It hit back at 75% for 3 damage. It was not hard in a 4-unit fight.
- **Aim** (1 AP) plus a 2 AP attack gave a strong result. Aim was never discarded when it was played. It was discarded when unused.
- **Brace** had no visible effect in this run. Nothing attacked Brask.
- **Jab** was never useful. It needs an adjacent enemy and costs 1 AP for 1 damage.
- **Mine** gave a mineral with no use.
- **Blight** rose from 1 (round 4) to 7 (round 10). It will reach 12 at round 15. With 5 enemies still hidden, the time limit is tight.

## Fun

- **Interesting:** the first kill. Four units stacked on one enemy with flank. Each unit had a clear choice (aim, flank, or move). The hit chances changed each turn.
- **Interesting:** the ridge climb and the height rule. They add a choice about where to stand.
- **Boring:** rounds 6 to 10. Four units walked through empty map. Each round needed many `go` calls and found nothing.
- **Boring:** unused cards were discarded many times. This felt like a waste of AP.
- **Tense:** the blight counter. It forced progress, but the lack of contact made the pressure feel unfair.