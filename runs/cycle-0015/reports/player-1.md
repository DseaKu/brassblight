<!-- player 1 | seed 788386059 | ok true | agent turns 29 | 35 s -->
## Result
- Won on round 5 with all three Blightlings destroyed (a, b, c). Squad survived: Ada 7/10, Brask 10/10, Cog 1/10.
- Used 36 of the 50 tool calls (observe 1, actions 9, act 26). No errors or rejected actions.
- Turns played: rounds 1–5, the last one ending in victory.

## What I tried
- Ada: aim then attack (range 3, 75% after aim), attack at range 2 and 4, attack followed by jab with the remaining AP, brace on her own turn to protect her from enemies.
- Cog: move 1 hex at a time toward enemies, attack, brace.
- Brask: flank (1 AP) into the hex beside an enemy that Cog already stood next to, then attack with the flank bonus. Also aim then attack, attack then jab.
- Did not try: mine, climb, or a second flank by Ada, Cog's and Ada's flank options were only checked in the legal lists. I did not use the 'mine' or 'climb' actions, and I did not test an illegal move input.

## What worked
- Flank bonus: Brask's flank onto (1,-2) took Blightling b from 100% to 95%, and that was the clearest use of the squad's positioning.
- Legal-action lists show the exact hit chance with each modifier, such as "95% to hit (base 75, flank +20)". This made decisions easy.
- THREATS predicted enemy targets correctly. Example: round 2 it said Blightling b would attack Brask after Cog braced, and b did attack Brask.
- Brace on a unit reduces incoming hits by 20 and shows as "brace -20" in the threats. Cog's brace in round 2 lowered its threat from 95% to 75%.
- Automatic turn end works: when Brask's last AP was spent on a jab, the turn ended and enemies moved.

## Problems
- Unused AP is lost silently. Ada had 1 AP left after killing b in round 3 and used brace only because it was the only card left. There is no way to bank AP.
- Cards are discarded at the end of a turn even when they would have been useful next turn (for example, Ada discarded jab in round 1, and aim in round 3). The text says this, but it makes card planning hard.
- The deck ran out fast: Ada's draw pile was 0 in round 3 and she reshuffled in round 4. The reshuffle message appears only in the event log, not in the state text.
- "Flank" and "attack" both list the same hex as adjacent after a flank, which is fine, but the flank result text ("dashes via (1,-1) to (1,-2)") does not say that the flank bonus is now active.
- Enemy moves in round 1 (Blightling c walked 3 hexes, all AP spent, no attack) produced no attack message. That is correct but it is not obvious the enemy was only walking.
- Cog reached 1/10 HP while staying in the front line. Nothing in the state warned that the squad was being surrounded.

## Balance
- Enemies hit hard against a unit that is flanked and on a ridge: Blightling a on the ridge at (-1,-1) hit Cog at 95% in round 2.
- Enemies were weak in round 1: they moved toward the squad but did not attack, and the squad had free attacks on them.
- Ada's range 4 with aim made long-range hits reliable (75% at distance 3). Her damage was the squad's main source.
- Jab (1 dmg for 1 AP) was rarely worth it compared with a 2-AP attack (3 dmg). The only useful jab was to finish off a 1-HP enemy when attack would overkill, or to spend leftover AP.
- Aim (+20) was used on Ada and Brask. Brace was used on Cog and Ada. Both felt useful.
- The fight was short (5 rounds) and the enemies had no special abilities, so the difficulty was low.

## Fun
- Flanking Blightling b with Brask and Cog was the most satisfying moment: 95% hits, b dropped from 12 to 9 to 6 to 3 to 2 across rounds.
- Brask flanking Blightling a from behind on the ridge in round 3 (80% vs. 60% without flank) was a good use of positioning.
- The turn-by-turn choice between attacking and bracing Cog (who was low on HP) made the last rounds tense.
- Once the enemies moved in, the fight felt like a puzzle with only a few good options, which was enjoyable.