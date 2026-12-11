<!-- player 4 | seed 49419133 | ok true | agent turns 37 | 73 s -->
## Result
- Played to victory in round 5. All three Blightlings were destroyed, and the squad lost no units.
- About 27 of the 50 tool calls were used. No SESSION OVER.
- One error of my own: I queued `jab` (1 AP) and then `attack` (2 AP) with Brask on 2 AP, so the attack was rejected. The rejection message was clear and listed the legal actions.

## What I tried
- Aim then ranged attack with Ada (round 1, aim + attack 4, 55% → 75%, hit for 3).
- Cog moved next to an enemy, then aim + jab (95%, hit for 1).
- Brask jab + attack on an adjacent enemy with the flank bonus (85%).
- Ada and Cog both used aim + attack in round 2 (95%).
- Brask played brace on a turn with 1 AP left (round 2). The threat list then showed "55% (brace -20)" against Brask.
- Ada moved two hexes to get out of enemy reach at 1 HP (round 5). The enemy then switched to Cog.
- Ada mined a rock (round 5, minerals 0 → 1).
- Cog used `flank -1 0` (round 4) and then attacked from that hex with the flank bonus (85%).
- Ada's end-of-turn discard, deck reshuffles and mid-turn `end_turn` with AP left.

## What worked
- The THREATS block is very useful. It shows the target, hit chance and the modifier that applies (flank, brace).
- The legal-action list shows the hit chance for each option (aim, flank, distance), so decisions are easy.
- Flank bonus, aim and brace all showed up correctly in the hit-chance numbers.
- Turn order, enemy movement and automatic turn ends behaved as described.
- Mining worked: "Squad minerals: 1" and the rock became scrub.

## Problems
- **Wasted AP on enemy turns, no visible reason.** Enemies that attacked ended with 1 AP unused ("1 AP unused, lost") in most rounds. That is fine as a rule, but the threat text said enemies move 1 AP and attack 2 AP, so 3 AP should allow move + attack. Nothing in the state tells the player why the extra AP is lost.
- **Threat text vs. real result.** Round 2: Blightling b's threat said it would attack Ada (75%). It attacked Ada at 75% as predicted, so this was consistent. But in round 3 the threat said Ada at 85% (flank) for b and c, and the attacks matched. No mismatch found, just noting the tie-break rule was hard to verify.
- **Mine message wording.** The result says "breaks into rubble (scrub: passable, cover -25)" while the rules text and the legend say "scrub". Small inconsistency.
- **Reshuffle messages.** "Ada shuffles 6 discarded cards into a new draw pile" appears in the events, but the draw pile size was not shown before the draw, so the player cannot tell when a reshuffle will happen.
- **No healing or recovery is visible.** Ada went 10 → 1 HP over 5 rounds with no way to recover in the state or the actions. This may be planned for later, but the state gives no hint.
- **Stacking aim not tested.** I had two aim cards in hand but only played one, so I could not confirm whether two aims stack.

## Balance
- **Enemies (12 HP, 3 damage):** hit 75% almost every turn. They focused on whichever unit could be reached, and Ada dropped to 1 HP from two hits. Against a single target this is strong.
- **Squad:** aim and flank made attacks reliable (75–95%). Blightlings died in 2–3 hits. The fight was very easy for the squad, but the enemies' 75% hit rate made low-HP units very risky.
- **Brace:** used once, but the effect (−20 on the target) was visible in the threat text. Brask's brace did not change the enemy's target choice.
- **Mining:** only one rock available nearby and it gives 1 mineral with no use yet, so it was never meaningful.
- **Never used:** climb (no ridges were reachable early), and the mineral score had no use.

## Fun
- Interesting: the moment when Ada at 1 HP had to retreat out of reach and the enemy redirected to Cog. The choice felt real.
- Flank positioning was the most engaging part. Moving a unit to create the +10 bonus changed the hit chance right in front of me.
- Boring: a long string of attack-and-jab turns with little variation. Each turn was usually "aim, attack" or "jab, attack", and the enemies never did anything except walk up and hit.
- Round 1 and round 2 were mostly the same turn pattern. A bigger map or more enemy variety would make it more interesting.