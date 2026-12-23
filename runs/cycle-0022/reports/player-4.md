<!-- player 4 | seed 202791524 | ok true | agent turns 56 | 137 s -->
## Result

- Victory in round 16. Three Blightlings destroyed. All three squad units extracted. Minerals carried home: 4.
- About 60 of the 80 tool calls used.
- No game errors. Rejected inputs gave clear messages.

## What I tried

- Scouted north with Ada, then east and south. Used `go` for most moves.
- Attacked at range 3 and 4, and used jab.
- Played aim before attacks, and brace on Brask.
- Used Cog's flank to add the flank bonus.
- Mined rocks with Brask (mineral gain).
- Woke a dormant Blightling by moving close.
- Sent illegal inputs: an unseen hex, a rock hex, and a move to a far hex. Each was rejected.
- Extracted Cog at 4/10 HP in round 12, then extracted the other two units in round 16.

## What worked

- The hit chance line gives every modifier. Example, round 7, Cog: "60% to hit (base 75, cover -25, flank +10)".
- Flank helped. Round 3, Cog: flank plus attack gave 85%.
- Aim plus attack gave 95% at range 1 (round 4, Ada).
- The wake warning worked. Example: "[wakes Blightling e]" appeared before the move.
- THREATS showed each planned enemy attack and its hit chance.
- `go` stopped when an enemy came into sight.
- A batch stopped when an enemy died.
- Extraction at L worked. The VICTORY message was clear.

## Problems

1. **Cards lost at end of turn.** While an awake enemy was in sight, unused cards were discarded. Examples: round 3 (Ada: jab, jab discarded), round 6 (Brask: aim, jab discarded). The unit had no AP left to use them, so the discard was forced. The rule is clear, but the player loses cards often.
2. **HAND NOTE text is hard to read.** Example, round 12: "(with fewer than 2 AP left, the cards are kept when no awake enemy was in sight at the start of the turn)". The rule for keeping cards needs a simpler wording.
3. **No blight warning seen.** I did not see a BLIGHT WARNING line in rounds 14 to 16. Ada lost HP on each turn from round 15 without a prior warning line in the output I read.
4. **Turn order line is long.** It repeats "(acted: ...; still to act: ...)" with many "unknown enemy" entries. It is hard to read in a fight with six enemies.
5. **Far sign gave no exact range.** Round 4, Brask: "FAR SIGN ... 10-12 hexes away". Later the enemy woke at distance 4 with no closer sign. The band can be far from the real distance.

## Balance

- **Too slow to kill.** A 12 HP Blightling needs four hits from a 3 damage unit. Blightling b took five player turns (rounds 11 to 14).
- **Ranged attacks are weak at range.** Ada's distance penalty (-10 per hex) gave 40% and 45% at distance 3 and 4.
- **Enemies hit hard.** Cog fell from 10 to 4 HP after two hits on plain hexes.
- **Jab is weak but useful.** It deals 1 damage. It worked as a finishing hit when the enemy had 1 to 2 HP.
- **Aim is strong.** It adds +20 and made several kills possible.
- **Minerals have no use.** I gained 4 minerals and nothing used them.
- **Blight pressure is real.** The blight reached 12 in round 15. The run ended in round 16, close to the limit.

## Fun

- Round 4: Ada, then Cog, killed a 12 HP Blightling in one turn with aim and flank.
- The flank and aim combos felt good when they worked.
- The blight clock made the extraction phase tense.
- The dormant wake rule was a surprise. Moving one hex too close woke a large enemy.
- Long fights with 40% to 60% rolls felt slow and repetitive, especially rounds 6 to 8 on Blightling e.