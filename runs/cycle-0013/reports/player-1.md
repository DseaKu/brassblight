<!-- player 1 | seed 362076706 | ok true | agent turns 37 | 46 s -->
## Result
Won on round 5. All three Blightlings destroyed, no squad losses (Ada 8/10, Cog 8/10, Brask 10/10 at the end). Used about 45 of the 50 tool calls. No errors or rejected actions. The game returned VICTORY, and I did not get a SESSION OVER message.

## What I tried
- **Aim then attack (Ada, round 1):** `play aim` (1 AP), then `attack 4` (2 AP) at 40% hit chance. It hit for 3.
- **Mining and movement (Cog, round 1):** `mine 1 1` (+1 mineral, the rock became scrub), then two moves.
- **Brace on a unit with no threat (Ada, round 2):** `play brace` with 1 leftover AP, then end turn.
- **Flank (Cog, round 3):** `flank -1 1` next to Blightling b, which Brask was already touching, then `attack 5`. It hit at 95% (flank +20) and killed b.
- **Attack plus jab (Ada, round 4):** `attack 6` then `play jab 6` on Blightling c, which was flanked by Cog.
- **Jab to finish (Ada, round 5):** `play jab 6` on c at 1 HP, 95%. Victory.
- **Illegal or awkward inputs:** I did not get to test these. Brask could not reach any adjacent hex to the enemy in round 3–4 because Ada and Cog blocked the path, and I saw no way to route around it.

## What worked
- The THREATS block was accurate. It correctly predicted "will move to (-1,-2), then attack Cog: 90%" and it showed the brace modifier (55%) after I braced.
- Hit-chance breakdowns were clear: each attack showed the exact modifiers (cover, flank, height, distance, aim, brace).
- Flank across units worked well. Flanking one enemy with another squad unit gave +20 and made kills reliable.
- The action list gave the hit chance before every attack, so decisions were easy.
- Discarding unplayed cards at end of turn was clear in the event log.

## Problems
- **Round 1 Ada hand:** after `attack 4`, the log said `jab` was still in hand, but the state after end_turn showed `discard 2`. Counts were consistent, so this is not a real bug. It is just easy to lose track of.
- **Brask stuck in a corner:** in round 3 Brask had 3 AP but could not reach an adjacent hex to Blightling c. It moved 1 hex and wasted 2 AP. The state gives no hint that the squad's own units block paths, and the legal action list does not show which hexes are reachable in 2+ steps.
- **Mining text mismatch:** the mine result said "breaks into rubble (scrub...)". The rule text says "scrub". Minor, but it's two names for one tile.
- **Enemy "walks toward nearest" with no hint of the path:** early on, THREATS said Blightling b "walks toward the nearest squad unit" but it actually climbed a ridge first. The ridge climb was not predicted.
- **Round 4 Blightling c:** THREATS said "will attack Ada [1]: 75%" when Cog had brace, but "Cog 55%" was also listed. The tie-break rule (highest hit chance first) was followed, so this is correct.
- **Brace from two different sources:** Brask had two `brace` cards in hand at once. Playing one on Brask marked it braced, but it was unclear whether a second brace would stack. I did not test it.

## Balance
- **Too strong:** Blightlings (8 HP, 2 damage) died in one or two good attacks. Once the squad had a flank, every attack was 85–95%, so enemies never got a real turn of pressure. The whole fight took 5 rounds and the squad lost only 4 HP total.
- **Too weak:** none of the enemies used a move-then-attack combo that beat the squad. Their single-hit 2 damage barely mattered.
- **Cards:** aim was used once. brace was used on Ada, Brask, Cog. Jab was the best cheap action at 1 AP to finish a 1-HP enemy. Attack (2 AP, 3 damage) was the main damage source.
- **Never used:** climb. Mine was used once for +1 mineral, but minerals had no use this fight, so mining felt pointless.

## Fun
- **Interesting:** the flank setup. Moving a unit to sit next to the same enemy as another squad unit turned a 60% shot into a 95% shot, and it felt like real teamwork.
- **Interesting:** finishing a 1-HP enemy with a 1-AP jab instead of a 2-AP attack.
- **Boring:** rounds 2–3 had a lot of waiting. Brask and Cog spent most turns moving one hex or ending with unused AP.
- **Boring:** with no minerals to spend, mining was a wasted action.
- **Missing:** no real choice about which enemy to hit first. The enemies came one at a time, so target selection never mattered.