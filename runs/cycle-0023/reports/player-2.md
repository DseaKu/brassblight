<!-- player 2 | seed 614803997 | ok true | agent turns 57 | 143 s -->
## Result

- Rounds played: 15. The run ended with VICTORY.
- Kills: 3 of 3 required (round 3, round 6, round 12).
- Extracted: Cog (round 15) and Brask (round 15).
- Lost: Ada, destroyed in round 12 by the enemy and the blight.
- Errors: no tool or rule errors. Every rejected input returned a clear reason.
- I used about 80 tool calls, so the session ended at the limit.

## What I tried

- Scouting with `go` and fog of war. Ada and Cog found enemies by moving outward.
- Attacks at range 4 (Ada) and adjacent (Cog, Brask).
- Cards: `aim`, `jab`, `brace`. I used `aim` before attacks and `jab` after attacks.
- Flanking with `flank` to add +10 to hit.
- Climbing a ridge with `climb` (Brask, round 6).
- Mining rocks with `mine` (Cog, round 4). This gave 2 minerals.
- Mutation choices at levels 1, 2 and 3 for all three units.
- An illegal `move` to an unseen hex, and an illegal `mutate` with a bonus the unit already had. Both gave clear errors.
- Ending turns with cards in hand, with and without an awake enemy in sight.

## What worked

- Hit chance text was clear. It listed base, flank, aim, distance, cover and mutation for each attack.
- The HAND NOTE warned before end of turn when cards would be discarded.
- `go` stopped when an enemy came into sight or woke, as the text said.
- `attack` followed by `play jab` in one `act` call worked well. It saved tool calls.
- Mutation offers, bonus names and the kill bonus (+2 per kill) matched the rules text.
- The RETURN line showed the nearest landing hex and the next steps.

## Problems

1. **Ada died with no warning in the state I read.** In round 11, Ada had 5 HP and mutation 12/12. The blight took 1 HP per turn. An enemy hit her for 4 (round 11 and round 12). I read the state at round 11 and at round 12 start. I did not see a BLIGHT WARNING line for Ada. The "Ada is destroyed" event came after the burn in round 12.
2. **The limit text is unclear.** The first line says "at the limit each unit loses 1 HP per turn" from blight 8 onward. The real rule is that only units with mutation 12 or more lose HP. At blight 10 or 11, Brask did not lose HP, but the line still said "each unit". Round 15 says "each squad unit loses 1 HP", which is correct for that case.
3. **Mutation numbers above the limit look odd.** Cog showed "mutation 13/12" and then "14/12". The text should cap or explain this.
4. **Missing wake event.** In round 4, "Blightling c" moved on its own turn and later showed as "hunting". The log had no "notices the squad" line for c. Blightling a and d did have that line.
5. **Hidden enemy count is not clear.** After round 9, "ENEMIES: 4 remain: 1 in sight, 3 out of sight" did not tell me where the 3 hidden enemies were. The SIGNS and FAR SIGN lines were the only clue.
6. **Cards are often lost.** Jab and brace were discarded many times at end of turn. Brask discarded `jab, jab` in round 11 because it moved with all its AP. The HAND NOTE warned about this, but the rule makes cards hard to keep.
7. **Brask's offer and the `heart` bonus.** Steam Heart was offered at levels 1 and 2 but I never picked it. I could not test its AP effect.

## Balance

- **Too strong: enemy attacks on plain hexes.** A Blightling hit 75% for 4 damage. It hit Ada twice in a row (rounds 11 and 12) and took her from 10 to 1 HP.
- **Too strong: the blight on kill-holders.** Ada reached mutation 12 at round 11. Each kill adds +2 mutation, so the killing unit burns early.
- **Too weak: Blightling HP.** A 12 HP Blightling needed 3 to 4 hits. Most kills took two or three units working together.
- **Too weak: jab.** Jab does 1 damage. It only helped to finish enemies at 4 HP or less.
- **Never used:** Steam Heart (heart), and I did not test the extract rule with minerals.
- **Mining:** 2 minerals were gained, but nothing used them in this fight.

## Fun

- **Interesting:** the flank plus aim combinations. For example, round 5: Brask flanked Blightling c and took it from 6 to 3 HP, and Ada finished it in round 6.
- **Interesting:** the end game. Cog and Brask had to walk 8 hexes to the landing zone while the blight rose. Cog extracted at 8 HP and Brask at 13 HP.
- **Interesting:** the mutation offers. Choosing between hide, regrow and plates gave a real decision.
- **Boring:** the long walks at speed 3. Brask spent rounds 7 to 14 walking and did little else.
- **Boring:** many turns ended with cards discarded and 1 to 2 AP unused.