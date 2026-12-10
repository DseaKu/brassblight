<!-- player 3 | seed 77841524 | ok true | agent turns 39 | 51 s -->
## Result
Won on round 5 with all three squad units alive (Ada 4/10, Brask 10/10, Cog 6/10). I played about 40 of the 50 tool calls. No engine errors. The illegal inputs I tried were rejected cleanly.

## What I tried
- **Move:** Ada stepped (0,0)→(1,-1) to get next to Blightling a. Cog and Brask also moved one hex at a time. Brask walked (2,-1)→(1,0)→(0,1) across round 4.
- **Attack:** Ada, Brask and Cog each attacked every enemy at least once. Blightling a died in round 2 (Ada), b in round 4 (Ada), and c in round 5 (Cog).
- **Illegal inputs:** `move 3 -1` from Cog's position (not adjacent) was rejected. `attack 5` with Brask on 1 AP (attack costs 2) was rejected.
- **End turn:** Used often, including with unused AP to see what carried over.
- **Enemy AI:** Watched the enemy turns to see what they targeted and how they moved.

## What worked
- The turn order matches the speed numbers in the `observe` output. Blightling a (spd 6) acted before Ada (spd 5) in round 2.
- Attack text shows the damage and the target's HP.
- The `actions` list gives each option's AP cost and shows only legal moves.
- The victory message and the GAME OVER summary were clear.

## Problems
- **Movement is one hex per call.** `actions` lists only adjacent hexes, so reaching a far target takes several calls and a lot of planning.
- **Cog got stuck in round 2.** It sat at (0,0) with Ada on (1,-1), Brask on (1,0) and rock on (0,-1) and (-1,0). `actions` offered only two moves back, and it had no way to reach the enemy. It spent its whole turn doing nothing. Nothing in the state flagged that it was boxed in.
- **Enemy with 1 AP left: no attack.** Blightling a's turn in round 2 ended with "1 AP unused, lost" after one attack. The rules don't say why an attack costs 2 AP for the squad but not for enemies, or why the attack stopped at 1 AP.
- **Stalemate-prone enemies.** Blightling c stayed at 2 HP and kept attacking from one hex. There is no retreat or fleeing rule, so enemies don't seem to have any reason to disengage.
- **Missing info in state:** The state doesn't show who blocks whom or what each enemy will do next turn. The "Round N" header also appears inside the same events list, which made it hard to read at a glance.

## Balance
- **Enemies hit for 2 each turn, and the squad hit for 3.** Blightlings have 8 HP, so each one takes three hits. Each attack costs 2 AP, so a unit with 3 AP can only attack once per turn. That made the fights slow.
- **Ada took the most damage** (10 → 4) because she was the only squad unit in front in round 1–3. The Blightlings focused her each time.
- **Never used:** No cards or special actions appeared in this prototype. The only actions were move, attack and end_turn.

## Fun
- **Fun:** Round 3, when Brask and Ada both hit Blightling b to finish it, and Cog finished c in round 5. Focus fire felt good.
- **Boring:** Rounds 2 and 4 were mostly waiting. Cog was stuck and had nothing to do, and single-hex moves made the squad's turns feel slow.