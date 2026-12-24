<!-- player 3 | seed 464299901 | ok true | agent turns 42 | 114 s -->
## Result

- The run ended in RETREAT at round 12. Cog and Brask extracted. Ada died. The Brassback was alive, at 11 of 24 HP.
- About 50 tool calls used. About 45 game actions done.
- No crash or engine error occurred. Several illegal inputs returned clear error messages.

## What I tried

- **Movement:** `go` to a wreck (multi-step), `move` (single steps), `climb` was listed but not used.
- **Mining:** `mine 4 -2` on a rock. It gave +1 mineral.
- **Cards:** `play brace` (several times), `play aim` (with 2 AP, then with 1 AP and no target), `play jab` on an adjacent enemy.
- **Attacks:** `attack` on a Blightling at range 4 (with distance penalty), attacks on the Brassback, and `flank` (twice, for +10 to hit).
- **Mutation:** `mutate hide`, `claw` not chosen, `plates`, `eye`. Each unit got offers at levels 1, 2 and 3.
- **Extraction:** `extract` from L for Cog and Brask.
- **Illegal inputs:** `attack 9` at distance 8. `move 2 1` from a hex 2 steps away.
- **Not tested:** `salvage`, `play harpoon`, `play patch`, `mutate regrow`, `mutate heart`, and `climb`.

## What worked

- Illegal input errors were clear. Example: `attack 9` returned "not adjacent (distance 8)".
- The `[wakes X]` tag in the legal list warned before a move woke a dormant enemy. This worked for Blightling b, Blightling e and the Brassback.
- Hit chance breakdowns were exact. Example: Ada at distance 4 showed "distance -30" and 55%.
- `flank` worked as stated. Brask flanked Blightling f and gained +10 to hit (85%).
- The kill counter and mutation worked. Cog killed Blightling f at blight 1. Mutation became 3 (1 + 2), and the level 1 offer appeared at once.
- Discard and keep rules matched the text. Cards stayed when no awake enemy was near. Cards went when an awake enemy was within 6 hexes.
- Batch actions stopped at the right points, with a clear reason.

## Problems

1. **Brassback did not move for two rounds after it started hunting.** It started hunting in round 4 at (1, 7). It stayed there in round 4 and round 5 start. It moved only in round 5 after my Cog moved away. The text said "walks toward the nearest squad unit". The reason for the pause was not shown.
2. **The HAND NOTE text is hard to read.** Example, round 2: "at end of turn these cards would be discarded: aim, brace (with fewer than 2 AP left, the cards are kept when no awake enemy in sight was within 6 hexes at the start of the turn)". It is not clear whether the cards stay or go.
3. **"level 3, highest level" in UNITS is unclear.** Ada showed this at mutation 9. The label does not say what the highest level is, or that no more offers come until level 4 exists.
4. **The brace text is confusing.** "Brace (1 AP): until its next turn starts." It is not clear when the bonus ends for a unit that acts again in the same round.
5. **Cards are lost fast.** Ada's unplayed `jab` was discarded several times when no enemy was adjacent. The state gives no clear warning before the end-of-turn discard for jab.
6. **Wreck routes wake enemies.** The path from Ada to the harpoon wreck at (8, -6) passed near Blightling e and woke it. The route `go` chose did not warn before the wake.
7. **`go` messages say "1 step" for a long move.** Example: "Ada goes toward (8, -6): 1 step". The text reports the stop, not the full path.
8. **Shuffle message.** "Brask shuffles 6 discarded cards into a new draw pile" appeared after Brask's draw pile reached 0. The draw happened in the same turn. This is correct, but the order of events is hard to follow.

## Balance

- **Brassback too strong for this stage.** It hit for 6 each turn, and 5 with plates. It took Cog from 10 to 4 and Brask from 10 to 4. It killed Ada from 6 HP in two turns.
- **Carapace makes the Brassback very hard to hurt.** At mutation level 0, a 3-damage attack does 1. Jab does 1. Our units needed mutation levels 2 or 3 to do real damage.
- **Blightlings are fair.** A 12 HP Blightling died in 2 or 3 hits with flank or aim.
- **Aim is the best card.** `aim` with an attack gave 95% to hit. It was used in most of my good hits.
- **Jab is weak.** It does 1 damage. It was discarded many times unused.
- **Brace is useful but expensive.** It cut enemy hit chance from 75% to 55%. It costs 1 AP, so the unit loses one attack.
- **Harpoon was never tested.** It is the only attack that ignores carapace. The wreck it needs was too far or too close to enemies. I could not judge it.
- **Time pressure is real.** Blight reached 9 by round 12. Ada's mutation rose quickly from kills. The BLIGHT counter gives a clear warning.

## Fun

- **Most fun:** The flank and aim combo on Blightling f. Three squad units worked together over two turns.
- **Tense:** The Brassback chase in rounds 6 to 12. Every hit felt dangerous. Cog's retreat and extraction at 4 HP was a real choice.
- **Less fun:** Long waiting turns with 1 or 2 AP lost, and cards discarded with no use.
- **Less fun:** Ada walked alone into the Brassback. She had no support left after two extractions. The game then ended quickly.