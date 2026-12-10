<!-- player 3 | seed 184971830 | ok true | agent turns 44 | 55 s -->
## Result
- Played rounds 1 to 5 (stopped at round 5, Cog's turn, enemies at b 2/8 HP and c 8/8 HP). Ada 4/10, Brask 6/10, Cog 8/10.
- Killed Blightling a (round 4, Ada's aim plus attack). No rejected actions or errors. The session was not marked over, but I believe I reached my tool-call budget, so I stopped there.
- Outcome still open: 2 enemies left, all three squad units alive.

## What I tried
- Round 1: Ada played aim and attacked Blightling a at range 4 (40% after the -30 distance penalty). It missed. Cog moved two hexes and jabbed a (50%), which missed. Brask moved toward the enemy.
- Round 2: Ada aim plus attack on a (60%, hit). Cog attacked a at 90% with aim, missed. Brask aim plus attack (90%, hit, a down to 2 HP).
- Round 3: Ada attacked a at 60%, missed. Cog attacked at 70%, missed. Cog mined rock (2,0) for a mineral. Brask braced.
- Round 4: Ada aim plus attack killed a. Cog used flank 0 1 onto b, then attacked b at 95% (hit, b to 5 HP). Brask moved.
- Round 5: Ada attacked b at 95% (hit, b to 2 HP) and braced. Cog's turn is open.
- Also tested: flank, climb listings, mine, brace, jab, aim, and a card that reshuffles the discard pile.

## What worked
- Aim then attack works as the hit-chance text says (+20 each time).
- Flank was clear: the action text named the unit that was already adjacent, and the +20 appeared in the hit-chance breakdown.
- THREATS is very useful. It told me when Ada was in danger and the brace effect on it.
- Discard and reshuffle worked: "Ada shuffles 6 discarded cards into a new draw pile" in round 4.
- Hit-chance breakdowns in each action line made the odds easy to check.

## Problems
- Ada's hit chance from a ridge enemy was 95%: c on the ridge at (-1,0) got +15 height plus +20 flank, and Ada had no way to avoid it. Ada went from 10 to 4 HP in two rounds by standing still next to two enemies. Unclear whether a unit should move away on its turn; no hint in the state.
- The per-unit card hand is confusing: after playing aim on Ada, "discard 1" appeared, then the aim card was no longer in the hand at the end of the turn. The state does not show what is in the draw pile after reshuffles, so it is hard to plan cards.
- "AP 0/3" on a unit that has already acted but is not the active unit is slightly confusing. The end-turn text says "(3 AP unused, lost ...)", which reads as if AP were wasted even when none was used.
- Minerals: I got 1 mineral from mining. The state says "no use in this fight yet", so there is nothing to spend it on.
- Blightling a attacked from scrub with no penalty; the threat line said 75% for a scrub-standing attacker, which seemed to ignore cover for enemies. Not clear whether cover only applies to squad targets.
- Brask's first flank option appeared while Brask was still 2+ hexes from the target. The flank list showed "flank 2 2" only once Cog was adjacent, which I found fine.
- Probable bug: in round 2 a hit with a flank bonus was 40% before Brask attacked, and then 60% after Ada's aim. Consistent, so not a bug, just noting the number moves when another unit acts.

## Balance
- Enemies are strong: height-advantaged Blightlings hit at 90–95%. Each round they dealt 2 damage almost every time (about 12 of the squad's 30 HP lost by round 5).
- Squad attacks at range or from scrub often missed (I missed 4 of 9 attacks at 40–70%).
- Aim is almost mandatory: it turns a 60% attack into a 90% one for 1 AP.
- Brace on Brask (–20) made the enemy switch targets to Cog (THREATS showed it), so the threat logic reacts to brace.
- Mineral gain (1 from mining) had no use.
- Blightling b was too weak to matter until flanked; flanking was the best damage option.

## Fun
- Flank plus attack setups felt good: Cog moved in, Ada got the flank, and an enemy went from 8 to 5 HP in one swing.
- Killing a at 2 HP with aim plus range was a satisfying turn.
- Dull moments: long walking turns for Brask with nothing to hit, and rounds where I could only end turn after spending the AP.
- Frustrating: repeated misses at 70–90%, and Ada being pinned by a ridge enemy at 95%.