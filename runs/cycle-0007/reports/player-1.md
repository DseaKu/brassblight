<!-- player 1 | seed 251610733 | ok true | agent turns 42 | 55 s -->
## Result
- Played rounds 1 through 5 (ended mid-round 5, Cog's turn with 1 AP left). I used about 49 of the 50 tool calls, so the session is not over but I have no calls left.
- Killed Blightling a (round 2, Ada) and Blightling b (round 3, Cog). Blightling c was alive at 1/8 HP and sat on a ridge at (1,2).
- No errors from the game engine. One rejected input: `play jab 5` when the jab card had already been discarded. The error text was clear.

## What I tried
- Aim then attack (Ada, round 1): aim raised the hit chance from 85% to 95%, and the 3 AP cost was correct.
- Attacks at range 2 to 4 (Ada), adjacent attacks and jabs (Cog, Brask), and attack + jab in one turn (Cog round 1, Brask round 4 with aim).
- Brace on a squad unit (Brask round 2, Cog round 4). The enemy hit chance dropped by 20 as stated (Blightling c's hit on Cog showed "brace -20", 45%).
- Ending a turn with unused AP (Ada round 2 and round 5, Cog round 3).
- Climb and move onto a scrub hex with leftover AP (Cog round 3).
- Attacking a target I could not reach. Ada's attack list correctly showed range-4 targets only.
- Playing a card that was not in hand (rejected cleanly).

## What worked
- Hit chance breakdown is clear and matches the rules text: flank +20 when an ally stands next to the target, cover -25 on scrub, distance -10 per hex, height -15 when attacking up onto a ridge.
- Blightling movement and turn order are readable in the event log.
- Legal action lists show AP cost and hit chance, so choosing moves is easy.
- The ridge height effect was visible: Blightling c on ridge (1,2) took -15 from Brask and Cog.

## Problems
- **Ada's aim was spent on a 1-AP-left turn** (round 2) only if you play it. Not a bug, but the actions list still offered `play aim` with 1 AP left and no attack available. Hard to tell whether this is wasteful.
- **Enemy flank bonus not shown in a clear way.** Blightling a attacked Cog at "95% (base 75, flank +20)" in round 2 with no ally next to Cog except Ada's position; I could not verify the flank source from the state. The breakdown should name which unit gives the flank.
- **Enemy turn order is sometimes surprising.** In round 1 Blightling a (speed 6) acted first but then did nothing with 1 HP left; round 2 it attacked Cog from a 95% chance. Unclear why it chose Cog over retreating.
- **No indication of which AP a card cost before playing.** The hand lists "brace, jab" but not the cost; only the actions list shows "AP 1".
- **Cards cycled oddly.** Cog's hand showed "brace, brace" with draw pile 1 and discard 3 in round 5; there is no visible deck composition, so the player cannot plan card draws.
- **Blightling c stayed at 1 HP for several turns** and nothing indicated a retreat or fleeing behaviour. Its attack on Cog was accurate, but it used a ridge while my squad had no ridge.

## Balance
- Blightlings are weak: 8 HP and 2 damage each. Two squad hits kill one.
- Squad damage is 3 per attack, so a single Blightling takes about 3 attacks. That feels fine for prototype pacing.
- Aim + attack at 95% is strong; it almost guarantees a hit on a flanked target.
- Brace on the squad units is useful: it cut Cog's incoming hit to 45% once.
- Ada at range 4 was rarely useful at distance 3-4 (60% or less), so ranged attacks felt weaker than adjacent melee.
- Enemies never used aim or brace, so they looked dumb rather than dangerous.

## Fun
- Interesting: choosing between aim-then-attack and attack-then-jab each turn, and deciding whether to spend AP on a ridge climb.
- Boring: long stretches where enemies just walk up and trade hits. Round 4 and 5 were mostly Cog and Brask missing a 1-HP enemy.
- Attacks on a 1-HP unit missing repeatedly (Ada 60%, Cog 80%) made the endgame drag, with no reason to avoid the fight.