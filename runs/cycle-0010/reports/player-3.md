<!-- player 3 | seed 870487545 | ok true | agent turns 34 | 50 s -->
## Result
- Rounds played: 5 (round 5 was mid-turn when I hit the 50-tool-call limit; Brask still had 3 AP and a jab/brace hand).
- Enemies destroyed: Blightling c (round 4). Blightling a is at 5/8 HP, Blightling b at 2/8.
- Squad: Ada was destroyed in round 5 (HP 0/10). Brask 4/10, Cog 10/10.
- Actions done: about 50 tool calls, including attacks, aim, jab, climb, move, flank-free moves, and end turns.
- Errors: no engine crashes. Two rejected inputs (see below). One mistake of mine: in round 3 I ended Cog's turn with 3 AP unused while Blightling c was adjacent. I meant to attack and did not.

## What I tried
- Round 1: Ada attacked Blightling a at range 4 (45% to hit, missed). I tried `play jab 4` at distance 4, which was rejected with a clear message. Cog climbed onto the ridge at (0,2). Brask moved into scrub at (2,0).
- Round 2: Ada played aim and attacked a (95%, missed). Cog played aim, attacked c from the ridge (95%, hit, c to 5/8). Brask moved to (1,1), which flanked c, and jabbed it (hit, c to 4/8).
- Round 3: Ada played aim and attacked a (hit, a to 5/8). Brask attacked c (hit, c to 1/8).
- Round 4: Ada played aim and attacked c (hit, c destroyed). Brask moved to (0,1) and attacked b (hit, b to 5/8).
- Round 5: Cog moved to (-1,2) and attacked b (hit, b to 2/8). Then I hit the call limit.
- Also tested: flank listings (offered several times, not used), mining (listed but not used), brace (listed, not used), and rejected actions.

## What worked
- Aim (+20) clearly shows in the hit chance text, e.g. "95% to hit (base 75, aim +20)".
- Ridge height works: Cog on the ridge at (0,2) got "height +15" against c.
- Flank bonus works for squad attacks: "flank +20" appeared when Brask stood next to c with Cog.
- Rejected actions return a clear reason and the legal action list.
- The legal action list is useful: it shows hit chance and flank status for each target.

## Problems
- **Enemies get the flank bonus too, and the rules text does not say so.** Blightling a hit Ada at "95% to hit (base 75, flank +20)" because Blightling b stood next to her. The HIT CHANCE text says "flank +20 if another unit of the attacker's side stands next to the target" without saying this applies to enemies. The squad's own flank reasoning does not cover enemy flanking, so Ada, at range 0 from both, was easy prey. This was probably the main cause of Ada's death.
- **Brask's deck can't attack from a distance and had no damage card in several turns.** Brask's hand was brace, brace (round 4) and then jab, brace (round 5). Brask had no way to deal full damage, so his AP went to moving, and he often ended a turn with unused AP.
- **Cards get discarded even when unplayable.** Ada had `aim, aim` at the start of round 2 and used one; the other was discarded at turn end. That is per the rules, but it means hands are often lost.
- **Turn order text is confusing after death.** After c died, the round 4 turn-order line dropped c without a note. That is fine, but no event says the turn order changed.
- **Ada's draw pile emptied mid-round.** In round 3 the draw pile was 0 and the discard pile had 6. It reshuffled only at the start of round 4. That is correct per the rules, but the state gives no hint that a reshuffle is coming.
- **Unclear: does discarding aim hurt?** The "unplayed cards discarded" note appears in the end_turn text, which is useful.
- **Missing: no way to see enemy intent.** I could not see what a Blightling would do next, so I could not plan around enemy flank setups.

## Balance
- **Too strong for enemies:** Blightling a and b hit Ada for 2 each time at 95%, because of enemy flanking. Ada went from 10 HP to 0 in about 3 rounds.
- **Strong for squad:** aim plus a ridge attack gave 95% hits repeatedly. Cog on the ridge was very effective.
- **Weak:** Brask's brace-and-jab hand. A jab does 1 damage, and brace only helps defense. With no attack card, Brask was mostly a body.
- **Never used:** mining (no test beyond listing it), climb as a defensive move, and brace on Ada before enemies attacked.

## Fun
- Interesting: the flank-setup choice. Moving Brask to (1,1) to flank c, then having Cog hit, was satisfying.
- Interesting: the ridge at (0,2). Cog could hit at 90–95% from there and felt strong.
- Boring: long stretches where a unit had 0 AP and nothing to do, then ended its turn.
- Frustrating: a single bad roll (Ada's 45% miss in round 1) and then the enemy flank cascade. Ada was focused down with no counterplay.