<!-- player 2 | seed 188535277 | ok true | agent turns 43 | 57 s -->
## Result
- Reached round 5 with the squad still alive: Ada 10/10, Brask 8/10. Cog was destroyed in round 4.
- Blightling c and Blightling b are destroyed. Blightling a is at 4/8 HP, and the fight is still running.
- About 49 of the 50 tool calls were used. No errors from the game itself, and no SESSION OVER message. I stopped before the final end_turn to stay under the cap.

## What I tried
- Aim then attack (Ada, round 1 at 40%, a miss; round 2 at 95% on Blightling c, a hit).
- Move then jab with Cog (round 1, a miss at 60%). Cog then took two hits from a and c and died in round 4.
- Mining a rock with Brask (round 1). The rock became scrub and the squad gained 1 mineral.
- An illegal move to a non-adjacent hex (`move 0 -2` from (1,-1)). The game rejected it cleanly and listed the legal moves.
- Brace on Cog in round 3 (Cog at 4 HP). The brace did not save it: Blightling a hit for 2 at 90% in round 4.
- Brask moved next to b with 1 AP left and no jab in hand. It could not attack and ended with the AP wasted.
- Several turns where unplayed cards were discarded at turn end.

## What worked
- Hit chance breakdown in the action list (flank, height, cover, distance, aim, brace) is clear and matched the results.
- Turn order updates when a unit dies (c dropped out of the list after round 3).
- Flank bonus is shown and applied correctly, which made focus-firing worthwhile.
- Deck cycling works: the discard pile reshuffles into the draw pile when it empties (round 4).
- Illegal input returns a clear error with the legal action list.

## Problems
- **Dead cards at the end of a turn with AP still unused are wasted.** Example: round 2, Brask had 1 AP and 2 cards (brace, aim). It could not attack (attack costs 2), so both were discarded. The rules text covers the discard but not this trap.
- **Attack cost vs. jab cost is confusing.** A melee attack costs 2 AP, while jab costs 1 AP for 1 damage. Players with 1 AP left have no useful option and the UI does not warn about it.
- **Brace on Cog did not show the expected result to the player.** It reduced the incoming hit but the 90% shown still killed Cog. The hit preview could show a clearer warning about lethal risk.
- **Shuffle timing is not previewed.** Ada's draw pile hit 0 in round 3 and reshuffled in round 4 without warning in the state.
- **Distance rule is inconsistent on the preview.** Attacks at range 2 showed "distance -10" and the flank bonus appeared as "flank +20" even when the flanking unit was on the other side. This is hard to verify from the text alone.
- **Hit chance is rounded in a confusing way.** A brace-reduced attack from a flank showed 75% (round 3) which equals base 75 + flank 20 - brace 20, which is correct but the 95% clamp is not explained anywhere.
- The `aim` card is discarded at turn end if unused, but it is not clear that aim applies only to the next attack in the same turn (this is stated, but easy to miss).

## Balance
- Blightlings hit hard: a 2-damage unit hit Cog at 90–95% per turn when Cog was flanked and on low ground. Enemy accuracy is very high against adjacent squad units.
- Squad attacks are weak at range 1 (75% base) against enemies on ridges (-15).
- Brask's 1-damage jab with aim had the same expected value as a 2-AP attack in several cases, so jab is a good use of spare AP.
- Blightling HP (8) is low enough that Ada's 3-damage attacks plus flank kill them in about two attacks.
- Cog died in 3 turns of focus fire: it was the front-line unit and had no escape.

## Fun
- The aim + focus-fire loop (Ada plus a flanker) was satisfying: 95% hits and kills in one turn.
- Choosing where to flank and when to spend AP on movement versus attacks felt meaningful.
- The moment when a unit has 1 AP left and only bad options is frustrating, not fun, since it's a dead turn.