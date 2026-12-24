<!-- player 2 | seed 227727875 | ok true | agent turns 43 | 111 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 14. The Brassback died. Ada and Cog extracted.
- Brask died in round 11 (apex hit, 6 damage).
- Ship phase: 4 analyses, research and fit actions, all accepted.
- Two actions were rejected as expected: `fit plating 1` (second time) and `move 5 5` (not adjacent).
- No crash or internal error seen.
- About 57 tool calls used.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`. Later: `analyse bio; research lens; fit lens 1`.
- Round 1–5: moved units, used `go` on a wreck, salvaged a harpoon wreck, climbed a ridge, tested `end_turn` in batches.
- Round 6: `go 4 1` woke the apex. It started hunting.
- Rounds 7–13: fought the apex with harpoon, aim, attack, jab, flank, brace, and mutation bonuses.
- Round 10: moved Ada to 1 HP onto the landing zone and extracted her.
- Round 14: `mutate claw; go 2 0; extract` with Cog.
- Tested an illegal move and an illegal card play. Both were rejected with clear reasons.

## What worked

- Batches like `end_turn; end_turn; end_turn` and `attack 10; play jab 10` ran as written. They stopped at the right points.
- The THREATS line gave the exact hit chance and the lethal flag. It helped every decision.
- Hit chance breakdowns (base, cover, flank, aim, mutation) made the math clear.
- The `flank` action worked. The +10 was shown in the hit chance.
- The `OPEN TURN` note on the landing zone was clear. `extract` worked after it.
- Wreck salvage gave 2 cards and 2 minerals, as the text said.
- Ship victory payout, the lost-pilot message, and the recruit message were all clear.
- Blight warnings and mutation offers were easy to follow.

## Problems

1. **Long wait with no contact.** Rounds 1–5 had no enemy in sight. The "senses movement" signs never turned into a fight. Six Blightlings were never seen or engaged. Mutation was only from blight.
2. **Blight alone gave mutation.** Every unit reached level 1 at round 8 without any kills. The bonuses came for free. The text does not warn about this.
3. **Round 9 threat text was misleading.** THREATS said the apex would hit Ada (lethal). It did. But Ada was not in danger of dying from the next move. The choice was clear only after I read the full line.
4. **Brask's brace did not stop the death.** Brace gave -20. The apex still hit 55% and killed Brask at 4 HP. Brace does not show that low HP plus a 55% hit kills in one turn.
5. **Batch stop message.** `go -1 -1; end_turn` stopped after the move with "BATCH STOPPED after 1 of 2: the turn of Brask ended". This is correct, but the message reads like an error.
6. **Rejected-action output is very long.** `fit plating 1` returned the full ship state and the full action list. It is hard to scan.
7. **Aim wasted by the turn end.** Brask played `aim` with no target in range. The text said "aim ends with this turn", but the card was still spent. The card preview should warn before the play.
8. **Regrowth text is unclear.** The offer said Regrowth "works only below mutation 12". Cog was at 11, and the next blight tick made it 12. The text does not say whether it helps before the blight tick.
9. **Hidden enemy count.** The ENEMIES line said "7 remain" at round 1. At victory "6 remain". The Blightlings were never shown, so the player cannot see the kill goal.
10. **Brask's death text.** The event said "Brask is destroyed". The ship later said "lost". "Destroyed" and "turned" are both used for losses. Their difference is unclear.

## Balance

- **Brassback is too strong for 10-HP mechs.** One hit does 6 damage at 75%. Two hits kill a 10-HP unit. I lost one pilot in 2 turns of fighting.
- **Carapace is hard to beat at level 0.** Attacks did 2 damage until mutation level 1. The apex needed about 9 hits.
- **Harpoon is good but unreliable.** It ignores carapace. It missed twice at 65% (rolls 67 and 91) in round 7.
- **Jab is weak.** 1 damage, often minimum.
- **Brace is weak.** -20 to hit still left 55% against the apex.
- **Lens and aim plus flank worked well.** These cards made the apex killable.
- **Never used:** Blightling fights, `repair`, `mine` (used once), `patch` (wreck not taken), `climb` (used once), `flank` (used once), Sabeth or other pilots (ship only).

## Fun

- **Interesting:** The apex fight. Each turn needed a new choice: aim, flank, brace, or move a damaged unit to the landing zone.
- **Interesting:** Mutation offers made each kill and each blight tick feel like progress.
- **Interesting:** The wreck salvage gave cards and minerals.
- **Boring:** Rounds 2–5 with no enemy and only "end_turn" batches.
- **Boring:** The Blightlings were never encountered. The planet felt empty except for the apex.
- **Frustrating:** Brask died to one apex hit that I could not prevent after my one-unit brace choice.