<!-- player 3 | seed 548355776 | ok true | agent turns 53 | 130 s -->
## Result

- The run ended in VICTORY at round 15.
- I destroyed 3 Blightlings: e (round 4), c (round 8) and a (round 12).
- All 3 squad units extracted. Cog extracted in round 14. Ada and Brask extracted in round 15.
- I used about 58 of the 80 tool calls.
- Errors: 2 rejected inputs (a `go` to an unseen hex, and a `move` to a non-adjacent hex). Both returned clear messages. One `extract` was rejected because the unit was not on L yet. The game did not crash.
- 3 Blightlings remained unhunted. Enemy 3 units never attacked after round 12.

## What I tried

- Scouted with Ada, Cog and Brask. Used `go` on known hexes.
- Used `move`, `attack`, `flank`, `mine`, `extract`, and `end_turn`.
- Played `aim`, `jab` and `brace`.
- Used batches (`move 4 -3; attack 8`, `flank 3 -6; attack 6`, `end_turn; end_turn`).
- Tested inputs that should fail: `go` to an unseen hex, `move` to a hex two steps away, `extract` from a hex off L.
- Woke dormant Blightlings on purpose, using `move` into the 4-hex range.
- Killed each Blightling with two or three squad units. I used flank and aim together.
- Brought the squad back to L during the blight phase.

## What worked

- The hit chance line matched the rules. Examples:
  - Ada `attack 8` at distance 2 showed 65% (base 75, distance -10).
  - Ada with `aim` and flank at distance 2 showed 95%.
  - Brask `flank` plus `aim` plus `jab` showed 95%.
- The THREATS line gave useful warnings. Example: "Blightling e [8] at (5,-4): will move to (4,-3), then attack Ada [1]: 75% to hit."
- The batch stop on "enemy woke" worked well. Example: `move 4 -3; attack 8` stopped after the move, before the attack.
- The error text for `extract` was clear. It said which unit stood where.
- The RETURN hint gave a ready command list for the extraction phase.
- SIGNS and FAR SIGN gave a usable scouting direction. Example: "FAR SIGN: Cog senses a trace to the E, 10-12 hexes away."
- Turn order and the wake warnings ("[wakes Blightling e]") were clear in the actions list.
- The blight counter rose on schedule. It rose from round 4 and reached 12 in round 15, as the rules say.

## Problems

1. **Batch actions move to the next unit.** In round 1, I sent `go 3 -3; go 4 -4` for Ada. Ada ran out of AP after the first move. The second `go` then ran for Cog. The result text says this, but it is easy to miss. A player may not expect it.
2. **Cards are lost even with no target.** Cog discarded "jab, aim" in round 6. An awake enemy was in sight, but Cog could not reach it. The game gives no way to keep the cards. The HAND NOTE warns, but the rule forces the loss.
3. **`go` can take a different path than the target line.** In round 9, `go 1 -5` said "3 steps, now at (2,-6)". The moves went around rock through (4,-7) and (3,-7). The path is valid, but the result text does not show why the route differs.
4. **`extract` in a batch after `go` can fail.** `go -1 0; extract` ran `extract` for the next unit, because Ada's AP ended first. The error was correct. A player may expect `extract` to apply to the unit that just moved. The rules should say this clearly.
5. **No healing is shown.** Cog stayed at 7/10 HP from round 3 to the end. Brask and Ada also took damage and did not heal. The rules do not say whether healing exists.
6. **`brace` effect is not tested.** I played `brace` only with no enemy in sight. Enemies attacked my braced unit only once. That attack was not on a braced unit. I cannot confirm the -20 effect in play.
7. **The `aim` card is much stronger than the others.** Ada and Brask drew `aim` often. `brace` was never useful to me. It sat in the hand and was discarded many times.
8. **Deck piles are hard to track.** Ada had draw pile 0 at round 5. The next draw triggered a shuffle during the turn ("Ada shuffles 6 discarded cards"). The message is clear. But the pile counts change in the middle of the turn, so a player cannot plan a hand.

## Balance

- **Enemies were weak.** Each Blightling had 12 HP and dealt 3 damage. Each one hit my squad about 75% of the time. In 15 rounds, I took 7 damage on Cog, 3 on Ada, and 3 on Brask. No unit died.
- **Squad was strong.** Flank (+10) and aim (+20) gave 85-95% hit chance on most attacks. Each kill took 3 to 4 attacks.
- **Blight limit was not a pressure.** I reached L easily by round 13. The 12-round blight limit did not stop me. Staying on the map longer may be harder if enemies are placed far away.
- **Jab is weak.** It does 1 damage. It was useful only to finish a target with 1 HP.
- **Brace was never used in combat.**
- **Mining gave 1 mineral in the whole run.** Its value is unclear, because minerals are not used in the fight.

## Fun

- **Flank plus aim was the best play.** Two squad units next to one enemy, plus an aim card, gave near-certain hits. This felt like real tactics.
- **Waking enemies on purpose was interesting.** The "[wakes ...]" tag in the actions list helped me choose.
- **Scouting with signs was tense.** The SIGNS and FAR SIGN lines made each step feel like a search.
- **The blight clock added a deadline.** Round 13 onward felt like a timer. Extraction felt urgent.
- **Long stretches were dull.** Rounds 9 to 12 were mostly walking and waiting. The map is large, and enemy dormancy means long waits. Enemies that move toward the squad earlier would make it more active.
- **Card discards felt bad.** Losing a card that could not be played was frustrating.

## Language corrections

None.