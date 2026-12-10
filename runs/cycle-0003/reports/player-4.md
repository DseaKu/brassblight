<!-- player 4 | seed 237143045 | ok true | agent turns 54 | 49 s -->
## Result
- Reached round 4 with the session ended by the tool-call limit. Cog's round 4 moves and end turn were not run.
- Destroyed 1 of 3 enemies (Blightling b). Blightlings a (8/8) and c (5/8) are still alive.
- Squad: Ada 4/10 (round 4), Brask 10/10, Cog 8/10.
- No tool errors except one rejected illegal move, which was expected.

## What I tried
- Round 1: Ada moved three hexes toward Blightling a, using 3 AP. Cog moved two steps, then tested the rock hex `move -1 0`, which was rejected. Brask moved three steps toward Blightling b.
- Round 2: Ada attacked Blightling a and missed (50%). Cog hit Blightling b (75%). Brask moved adjacent and hit b (95%).
- Round 3: Ada hit Blightling c (75%). Cog killed Blightling b (95%, flank). Brask advanced.
- Round 4: Ada attacked c and missed (75%). Ada retreated one hex to (-2, 0) with its last AP. Cog moved one hex.
- Enemy attacks: Blightling a hit Ada in rounds 2 and 3 region (2 damage each time), missed once, and Blightling c and a hit Ada again in rounds 3–4.

## What worked
- Legal-action lists were accurate. The AP cost shown (move 1, attack 2) matched what was deducted.
- Illegal input returned a clear error that named the distance.
- Hit chances were shown before each attack, and the flank bonus (+20, "95%") appeared in the list. This made the decision easy.
- Turn order was visible and matched play: enemies with higher speed acted first.
- Rolls were shown in the output, so results could be checked.

## Problems
- **Enemy hit chance ignores cover.** Blightling a attacked Ada at "95% to hit" in round 3. Ada was on plain at (-2,-1), so this is plausible. But the enemy's hit percentages were never shown beforehand, so I couldn't judge the risk of standing next to them.
- **Ada was focused down.** Blightling a and c both hit Ada at 95% for 2 damage per attack. Ada went from 10 to 4 HP in two rounds with no way to avoid it. Blightling a also stayed adjacent after every hit.
- **Hit-chance modifiers are only partly shown.** Attack lines list "(base 75, cover -25)" or "(base 75, flank +20)", but the enemy attacks show no breakdown.
- **Unused AP is lost with no warning.** Several turns ended with 1 to 3 AP unused, and the only signal was the "unused, lost" text in end_turn.
- **Enemy movement reads oddly.** Blightling a moved to (-3,-2), then did not attack Ada in round 1 even though it was near. In round 2 it moved to (-3,-1) and then attacked. The enemy AI looks like it moves and attacks with fixed heuristics, but I could not see why it chose these hexes.
- **Map label ambiguity.** The text map shows 'a' and '1' in the same row without a clear legend for multiple units on the same tile. This did not cause a problem, but it could.

## Balance
- **Enemies too strong against Ada.** Blightlings hit at 95% (on plain) and did 2 damage each; Ada had only 10 HP.
- **Squad too strong against Blightling b.** Cog and Brask hit at 95% with the flank bonus and killed it fast.
- **Ada's 50% attack on scrub** was the weakest action; the cover penalty plus misses cost tempo.
- **Never used:** cards, and any action other than move, attack, and end_turn. None were offered in the action lists.

## Fun
- The flank bonus made picking the right hex matter: Brask and Cog got 95% attacks by stepping beside the Blightling.
- The round-3 kill on Blightling b was the most satisfying moment.
- Long stretches where Ada moved and attacked without much choice were less fun. Once a unit's AP ran out, the rest of the round felt flat.
- The retreat from Blightling a was a real decision (Ada at 4 HP) but ended up as a one-hex step that did not clearly help.