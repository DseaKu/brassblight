<!-- player 2 | seed 442821807 | ok true | agent turns 26 | 31 s -->
## Result
Victory in round 4. All three Blightlings were destroyed. I played about 27 tool calls of the 50 allowed. One call was rejected (`attack 5` with 1 AP left), and one was a rejected `play jab 4` (Brask had no jab card). No crashes. All squad units survived, with Brask at 1/10 HP.

## What I tried
- Ada: attacked from range 2 (85%, flank bonus), attacked again at range 2, jabbed, and attacked at range 1 with flank. I also tried an out-of-AP attack, which was correctly rejected.
- Cog: used `flank` onto a hex next to an enemy, then attacked. This gave 95% hits. Also used the flank-then-attack pattern in rounds 1–4.
- Brask: attacked, then tried to jab without owning a jab card (rejected). Used flank onto enemy c in round 3.
- Ended turns with unused AP to see whether leftover AP and cards were discarded. They were.
- Never used mine, climb, brace, aim (other than one wasted aim), or the ridges. Brace was never played in a fight.

## What worked
- The flank system is easy to read. Each `flank` line says which unit is already adjacent, and the attack hit chance updates to show +20.
- Hit chances are shown before each attack, and they matched the rolls' outcomes in the log.
- The THREATS section made it easy to see which unit each enemy would attack.
- The rejection messages were clear and listed the legal actions again.
- Victory was announced cleanly and the game reported no more actions.

## Problems
- **Jab is a card, but the rules text also says "jab <unit id>" as an action.** Brask started with no jab card, yet the legal-action list for him showed no jab, and my first call tried `play jab 4` with no card. This is correct behaviour, but the rules text alone doesn't make clear that jab requires a drawn card and is not a free attack.
- **Enemies target low-HP units even at equal hit chance.** In round 3, Brask (4 HP) was the target of Blightling c at 75%, and was hit down to 1 HP. Ada, Cog were also at 75% with more HP. This follows the stated tie-break, but it made Brask very fragile.
- **Draw piles run out in a way that is hard to predict.** Ada's draw pile hit 0 in round 3, then a shuffle happened at the start of round 4. The state shows counts, but not that a shuffle is about to happen.
- **Round 2 event text:** "Blightling a ends the turn (1 AP unused, lost)" is clear, but enemies don't use the threat display's "move_to" field, so it is unclear when an enemy steps and when it attacks. A step message would help.
- **Brask's flank list said "already next to it: Ada [1], Cog [3]"** when Brask was not adjacent to the target in some cases. I did not confirm this is an error, so treat it as unclear rather than a bug.
- **Mineral system is unused.** SQUAD MINERALS stayed at 0 for the whole fight. I never mined a rock, so there is no in-game reason to do so yet. The state says "no use in this fight yet", which is accurate.

## Balance
- Enemies were weak. Blightlings (12 HP, 3 damage) died in roughly 2–3 turns of focus fire.
- Flank bonus (+20) made almost every attack 85–95%. Nearly every attack landed in this session. The fight felt too easy because flanking was always available.
- Enemies also hit at 75–95% (flank by their allies), so damage taken was mostly from flanked positions.
- Cards: aim was never useful because the flank bonus was already high. I wasted two aims and one more. Brace was never used.
- Jab (1 damage) was almost never worth an AP compared with the 2-AP attack, though it was useful for finishing blows (e.g., Blightling b at 1 HP).

## Fun
- Most fun: the flank-then-attack combo, where Cog or Brask stepped in and turned a 75% shot into 95%. This gives a real tactical choice each turn.
- Focus fire on one enemy at a time felt satisfying, though it was usually obvious which target to pick.
- Least fun: the fight was mostly one turn of "flank, attack, attack" per unit. There was no real danger until Brask dropped to 1 HP, and the enemy never moved onto a ridge or into cover, so terrain didn't matter.
- Ridges, rocks, and scrub didn't affect any fight. I'd like to see them matter.