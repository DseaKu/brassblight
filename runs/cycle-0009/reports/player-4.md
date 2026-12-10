<!-- player 4 | seed 497406780 | ok true | agent turns 32 | 44 s -->
## Result
- Played rounds 1 to 4 (stopped at about 44 of 50 tool calls). Two of three enemies are dead: Blightling a (round 4, Brask) and Blightling b (round 4, Ada). Blightling c is alive at 5/8 HP at (-2, 4). The squad is all alive: Ada 8/10, Brask 10/10, Cog 2/10.
- No errors from the game. Two of my own calls were rejected as illegal (see Problems).

## What I tried
- Aim then attack (Ada, round 1): aim, then attack 4 at 75% (distance 3). Hit for 3.
- Stacking aim (Ada, round 2): tried a second `play aim` while already aimed. Rejected with a clear message.
- Flank bonus (Ada, round 2): attack 5 at 95% after Cog was adjacent to the target.
- Move then jab (Brask, round 2): moved to (1,-1), then jab 4 at 70% for 1 damage.
- Move then attack and aim+attack combos for Brask, Cog and Ada through rounds 3-4.
- Ended turns with unused AP and unplayed cards to see discard behaviour.
- Climb was offered (Cog, round 2) but not used.

## What worked
- Hit-chance breakdown in each action line (base, cover, flank, distance, aim) is clear and matches the outcome.
- Aim does not stack, and the game says so.
- Enemy turns are readable in the event log.
- Deck cycling works: "shuffles 6 discarded cards into a new draw pile" appeared at the right time.
- Kills, damage and turn order are shown clearly.

## Problems
- **Wasted turns, my own mistakes, but the game allowed them without warning:**
  - Round 2, Cog: I ended its turn with 3 AP unused while adjacent to Blightling b. The game gave no reminder that an attack was available.
  - Round 3, Ada: I ended with 3 AP unused while adjacent to a (4 HP). Her two jab cards were discarded unplayed.
- **Cards are easy to lose:** the "discards unplayed hand" rule punishes this heavily. Ada discarded `aim` in round 2 and `jab, jab` in round 3 with no use. Nothing in the state shows the cost before the end-turn action.
- **Cog's low HP has no warning:** Cog went from 10 to 2 HP in four rounds, mostly from flanked hits (95% to hit). The state shows no threat or "next hit kills" information.
- **Brask does almost nothing early:** it spent round 1 standing still at (1,0) and the first useful action was round 2. Its speed of 3 makes it slow to reach the fight.
- **Map:** scrub and ridge tiles are described but I never saw a mine action or a climb used, so I can't say if they matter.
- **Rejected inputs:** `play aim` while already aimed gives a clear error. No other illegal inputs were tried.

## Balance
- **Ada is the strongest unit:** range 4 with aim, and most kills came from her or from flank bonuses.
- **Cog is the weakest:** range 1, it took most of the enemy damage and dropped to 2/10.
- **Enemies:** Blightlings hit reliably (75-95%) when flanked, so a flanked squad unit loses HP quickly.
- **Never used:** brace (both sides), mine, climb.

## Fun
- Interesting: aim plus flank plus a long-range shot brought enemy hit chances up to 95%, and the rounds felt decisive.
- Interesting: choosing between finishing a weak enemy and protecting a low-HP unit.
- Boring: several turns were just move-then-end, and Brask had almost nothing to do for most of rounds 1 and 3.