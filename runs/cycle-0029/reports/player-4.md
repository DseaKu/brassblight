<!-- player 4 | seed 521218787 | ok true | agent turns 49 | 133 s -->
## Result

- Expedition 1: 12 rounds. Ended in RETREAT. Ada, Cog and Brask extracted. The Brassback stayed alive and was never seen.
- Kills: 2 Blightlings. Blightling b (round 4, Brask) and Blightling c (round 8, Brask).
- Expedition 2: launched with a ship upgrade (lens on Brask, plating on Brask). Only round 1 was played.
- Approximately 71 of 80 tool calls used.
- No fatal errors. Several wasted calls were my own input mistakes (for example, `mutate claw` on a unit with no offer, and `go` to an occupied hex).

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`. Then `fit lens 2` before research (correctly rejected). Later `analyse bio; research lens; fit lens 2; fit plating 2; launch`.
- Movement: `go` to a far hex (stopped at 0 AP and on enemy sight), `move` to a non-adjacent hex (rejected with reason), `move` onto a ridge (rejected, told to use `climb`), `flank`, `mine`, `salvage` on a wreck.
- Combat: `attack` at range 4 (Ada), `play aim`, `play jab`, `attack` plus `play jab` in one batch, `play brace`, `play harpoon` (rejected).
- Support: `repair` (Ada, Cog, Brask), mutation choices for all three units.
- Extraction: all three units extracted at (-1, 0) and (0, -1).

## What worked

- The `go` command walks several hexes and stops on new enemy sight.
- `move` into a hex next to a dormant enemy shows `[wakes Blightling b]` before you commit.
- The hit chance text shows each modifier (distance, height, cover, flank, aim). This made decisions clear.
- `flank` worked. Brask's flank gave +10 and helped the kill on Blightling b.
- `repair` restored 4 HP for 2 AP, as stated.
- The SIGNS, FAR SIGN and APEX SIGN lines gave useful direction and distance bands.
- RETREAT, the ship summary and the stock totals matched the expected values (minerals 6, bio 2 added).

## Problems

1. **Mutation rises without kills.** Ada's mutation went 0 (round 5), 1 (round 6), 2 (round 7), 3 (round 8), 4 (round 9), 5 (round 10). Ada had no kills. Brask rose from 9 to 11 in rounds 10 to 12 with no kills. The rules do not say this. Players will not expect it.
2. **Brask "all 3 bonus levels reached" still shows an offer.** At round 10 the state says "level 3, all 3 bonus levels reached", but the offer still lists plates, heart and regrow. The text contradicts itself.
3. **Wrong error text for harpoon.** `play harpoon 2` with no enemy in sight returned "Brask [2] is on your side." The real reason is that no enemy is in range. The text should say that.
4. **HAND NOTE wording is hard to read.** The note "with fewer than 2 AP left, the cards are kept when no awake enemy in sight was within 6 hexes" needs a second reading. It is not clear when cards are discarded.
5. **Reshuffle timing is not clear.** Ada had draw 0 and discard 6 in round 7. The hand stayed empty until the next round started. The shuffle happened at round start only. The rules do not say this.
6. **Salvaged harpoons are wasted.** Brask salvaged a wreck at round 5. The two harpoons were not used and were discarded at round 6 end, because no enemy was within 3 hexes. The state shows the discard, but the salvage text does not warn about it.
7. **Brassback never found.** Over 12 rounds the APEX SIGN flipped between "SW of Cog" and "SW of Ada" at 7 to 13+ hexes. The Brassback did not hunt. The sign gives no route to it.

## Balance

- **Too strong: Blightlings in melee.** A Blightling hit 4 damage at 75% on plain. It hit Ada, Cog and Brask repeatedly.
- **Too weak: jab.** Jab does 1 damage. It was used only for the last 1 HP of a target.
- **Weak: brace.** Brace (-20 to hit) was played only at round 8 and the hand was often discarded unused.
- **Weak: plating.** +3 max HP was small against 4 damage hits.
- **Ranged Ada.** Ada at range 4 hit 45% without aim. Aim (+20) made the same shot 95%. Aim is needed.
- **Mutation pace.** Passive mutation rise made Brask and Ada reach level 3 before the Brassback was found. Mutation was faster than kills.
- **Brassback.** I could not test whether the carapace rule is balanced. I never reached it.

## Fun

- Flank plus attack killed Blightling b at 85% (round 4). Brask's flank use felt tactical.
- Choosing between mutations (claw, plates, eye, hide) made each unit feel different.
- The decision to retreat at round 12 was clear. The retreat reward is minerals 6 and bio 2.
- Slow stretches: rounds 5 to 11 had long walks with no enemy contact, and each `go` stopped after 3 hexes. This made exploration tedious.
- Mine and salvage gave small useful materials. Their value is clear.