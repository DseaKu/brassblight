<!-- player 3 | seed 945705366 | ok true | agent turns 57 | 132 s -->
## Result

- The run ended in **VICTORY** at round 16. The Brassback died in round 15. Three squad units extracted: Brask, Ada and Cog. Minerals carried home: 1.
- Kills: 2 Blightlings and the Brassback (3 total).
- Tool calls used: about 65 of 80.
- Rejected actions: 2. `attack 9` at distance 8 was rejected with a clear message. `go 0 3` was rejected because the hex was occupied.
- No crashes or game-state errors.

## What I tried

- Scouting with `go` moves. The batch stopped correctly when a Blightling came into sight.
- An illegal attack at range 8 with Brask (range 1).
- Waking a dormant Blightling on purpose by moving within 4 hexes.
- Cards: `aim`, `brace`, `jab`. I played each at least once.
- End of turn with an awake enemy in sight, to test the discard rule.
- Focused fire on Blightlings, using flank and aim.
- Mutation choices at levels 1, 2 and 3 for all three units.
- Mining a rock with `mine`.
- Hunting the Brassback from round 12 onward, then extraction at the landing zone.

## What worked

- The hit chance line showed each modifier (base, flank, distance, aim, Lens Eye). This made tactical choices easy.
- `flank` and `play aim` combined well. A flanked attack reached 95% with aim and Lens Eye.
- The discard rule was clear. The end-of-turn "HAND NOTE" warned before cards were lost.
- Mutation offers, kill credit (+2) and the blight count were correct.
- The Brassback carapace rule worked. At mutation level 3, my hits did full damage.
- Extraction with `go` plus `extract` in one call worked well.

## Problems

1. **Batch ran a second unit's move silently.** In round 5, `go -5 3; go -6 4; end_turn` moved Ada, then Cog. The batch stopped only after Cog's turn ended. The first `go` was for Ada and the second for Cog. This is easy to misread.
2. **Dead jab cards.** Ada and Brask held `jab` but could not use it at range. Both cards were discarded at end of turn (e.g., round 4, Ada: "discards the unplayed hand: jab, jab"). The state does not warn about this before the card is drawn.
3. **Unclear aim text.** `play aim` with no target shows "[no target in range now: aim ends with this turn]". It is not clear whether the card is lost or kept.
4. **Unclear mutation label.** At mutation 9, the state says "level 3, highest level". The next offer does not exist at that point. It is not clear that level 4 does not exist. The label also hides the 12 limit.
5. **Missing move log.** A hunting Blightling (`a`) did not show a move in the round 7 log. The map showed it still at (-10,7). It moved in round 8. The cause is unclear.
6. **Blight pressure.** At blight 12, every unit lost 1 HP per turn. The events said "Extract to escape it." The HP loss is not shown in the turn-order preview. I had to track it by hand.
7. **Hunt timing.** The Brassback moved onto my squad in round 12. Its apex sign changed from "7-9" to "4-6" to visible within two rounds. The band and hunting state did not show the exact distance clearly.

## Balance

- **Too strong:** Lens Eye (+10) and aim (+20) together. Flanked attacks reached 95%, and most attacks hit. Cards were almost always decisive.
- **Too strong (Brassback vs. my damage):** At mutation level 3, the Brassback took full damage. It fell in about 3 rounds of focused attacks.
- **Too weak:** Blightlings dealt 4 damage and went down in 2 to 4 hits. They gave little pressure, except when two units were in reach.
- **Never used well:** `brace`. I played it twice, and it never changed a hit. `jab` was used only adjacent. Mining gave 1 mineral in the whole run.
- **Weak timing:** Two Blightlings died in rounds 4 and 9. The blight reached 12 in round 15. That left one round to extract.

## Fun

- **Fun:** The flank and aim combos. Placing a second unit next to the target felt like a real tactical choice.
- **Fun:** The Brassback hunt. Four units rotated attacks over three rounds. Ada dropped to 2 HP, which raised the tension.
- **Fun:** The blight clock as a timer. It forced the choice between finishing the hunt and extracting in time.
- **Boring:** Long walks with `go` through empty fog. Scouting took 5 rounds before the first sign.
- **Boring:** Losing all turns to cards that could not be used.

## Corrections

No clear English errors in your message. No corrections.