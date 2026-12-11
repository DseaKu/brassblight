<!-- player 1 | seed 86111882 | ok true | agent turns 41 | 67 s -->
## Result
- Reached round 6 and won: all three Blightlings destroyed, squad lost none. The game reported VICTORY and no further actions were possible.
- About 40 tool calls used. No SESSION OVER, no crashes, no state corruption seen.
- Actions: roughly 25 `act` calls covering attack, aim, jab (card), move, flank, and a retreat move. Not tested: `mine`, `climb`, `brace` in a real fight, `end_turn` with unused cards that matter.

## What I tried
- R1: Ada played aim then attacked Blightling a (75%, hit, 12→9). Cog moved adjacent to a and tried to jab with no jab card. Brask aimed then attacked b from 80% (hit).
- R2: Ada aim+attack on a (85%, hit, 9→6). Cog attacked (hit, 6→3) then jabbed (hit, 3→2). Brask flanked a from (0,2) for 1 AP then attacked (85%, killed a).
- R3: Ada attacked c (75%, miss) then jabbed (miss). Cog flanked c via (0,1) then attacked (85%, hit). Brask moved to (0,1) and attacked c (85%, hit).
- R4: Ada aim+attack on c (95%, hit). Cog attacked c (85%, killed it). Brask moved then attacked b (60%, miss).
- R5: Ada aim+attack on b (80%, hit). Brask attacked and jabbed b (both missed). Ada dropped to 1 HP.
- R6: Ada retreated 3 hexes out of b's reach (3 AP, move-only). Cog flanked b and attacked (60%, hit). Brask aimed then attacked b (80%, killed it, victory).

## What worked
- Threat preview was accurate every time (e.g. "will move to (-1, 2), then attack Cog: 75%").
- Hit-chance breakdown in the action list is clear and matched the rolls (aim +20, flank +10, cover -25, distance -10).
- Flank was the strongest tool: it adds +10 and costs 1 AP, and the flank dash was reliable.
- The auto-end of a unit's turn at 0 AP works cleanly.
- Turn order display was readable and matched actual order.
- Retreating Ada beyond b's reach (move 2 + attack 2 = 4 AP needed, b had 3) was a clean, correct use of the rules.

## Problems
- **Jab is card-only and not discoverable from the rules.** The RULES text describes jab as an action ("jab <unit id> (1 AP)" under CARDS), and in R1 I tried `play jab 4` on Cog while its hand was only `aim`. The error was clear, but it cost a wasted aim card. The action list says "attack" costs 2 AP but does not say jab needs a jab card in hand.
- **Aim is spent and lost if the follow-up doesn't happen.** In R1 Cog played aim with 2 AP left, but the only follow-up it could afford (jab) was impossible, so the aim card and the AP were wasted. Better guard: the action list should show attack/jab options before the card is played, or aim should not be listed as playable when no adjacent/in-range target can use it with remaining AP.
- **Cog's 1-AP leftover was never usable.** In R4 and R5 Cog ended with 1 or 3 AP unused, and in R5 it had nothing to do. Not a bug, but there was no clear hint that a unit's remaining AP is lost.
- **Enemy target choice is lowest HP on ties.** In R5 b hit Ada (4 HP) rather than Brask (10 HP) at equal hit chance, which led to Ada at 1 HP. The threat line showed this clearly, but nothing in the rules says how targets are picked beyond "highest hit chance, then lowest HP".
- **Squad HP recovery is not shown.** Ada stayed at 1 HP for the rest of the game with no way to heal, and the state does not mention healing or rest. Unclear whether that is intended.
- **Minerals have no visible use.** "SQUAD MINERALS: 0 (no use in this fight yet)" — I never gained any, since I never mined.
- Minor: "Ada discards the unplayed hand: aim" after I aimed and attacked is fine, but the discard message lists cards that were already played in the same turn, which could confuse.

## Balance
- Enemy hit chance was high: 75–85% against squad units, and they hit 5 of 8 attacks. Blightlings (12 HP, 3 dmg, speed 2–6) hit hard for a 10 HP squad. Two flanked hits took a squad unit to 4 HP.
- Squad hit chance was good with aim and flank (80–95%), so the squad had the edge when it used cards properly.
- Blightling c (speed 2) never got an attack in before it was killed; it was not a threat.
- Ada's 4-range attacks at 30–50% from distance were rarely worth it; adjacent with flank was far better.
- Jab (1 dmg) was almost never worth a card.
- Brace was never used in play, so I could not judge it.
- Climb and mine were never used, so no judgment.

## Fun
- Boring: long stretches where the squad just stood still and attacked adjacent enemies. The fight was short (6 rounds) and mostly a matter of stacking aim and flank.
- Interesting: the flank choice — stepping one unit into a second hex to add +10 — made real decisions. The retreat with Ada (R6) to get out of enemy reach was the most tactical moment.
- Interesting: enemy hit chances near 75–85% made each round tense, especially when Ada dropped to 1 HP.