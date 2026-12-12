<!-- player 1 | seed 667063210 | ok true | agent turns 43 | 54 s -->
## Result
- Reached round 8 with 46 of 50 tool calls used. The session did not end (no SESSION OVER).
- Actions: about 22 moves, 3 mines, 1 climb, 2 cards played (brace, aim), 1 attack (Cog on Blightling f), 1 extract (Brask, round 2). 3 rejected actions, all with clear messages.
- Kills: 0. Enemies seen: only Blightling f. The other 5 were never found.
- Current state: Ada at (-1,-1) with full HP. Cog at (0,5), 4/10 HP, next to f. Brask extracted.

## What I tried
- Moved Ada north from the landing zone to (1,-9) over rounds 1–4, looking for enemies. No enemies were in sight.
- Mined three rocks with Ada and Cog for minerals.
- Climbed Cog onto the ridge at (0,3) (2 AP).
- Played brace (Brask) and aim (Cog), then attacked f with aimed Cog.
- Tried illegal inputs: a non-adjacent move (`move 0 -2`), a move onto a ridge (`move 0 3`), and `attack 4` with no enemy in sight.
- Extracted Brask at round 2 with no kills.
- Sent Ada back south in rounds 6–8 to rejoin the squad.

## What worked
- Illegal moves return a clear reason and the list of legal actions, with no AP lost.
- The dormant wake message ("Blightling f [9] … notices the squad and starts hunting") made the moment obvious.
- The THREATS line matched what happened: it said f would attack Cog at 75%, and f did, in rounds 5, 6 and 7.
- The aim preview is useful: "attack 9 … 75% → 95% (aim +20)" showed the effect before I committed.
- The extract text states the kill count and that the run would be RETREAT if it ended now.
- The ridge climb's "+15 to hit units below" hint is clear in the action text.

## Problems
- **Extract has no confirmation.** Brask left at round 2 with 0 kills. The only warning is in the action text. A confirmation step, or a "this unit leaves permanently" line in the state, would help.
- **Splitting the squad leaves a unit alone with no information.** Ada spent rounds 1–4 walking north with nothing in sight. The state gives no hint about where the 6 Blightlings are, and the map shows no enemy heading. The only contact came from Cog in the south at round 4.
- **Cards are wasted when there is no target.** Ada discarded jab and aim at the end of rounds 2, 3, 4, 5 and 6 with no enemy in sight. Brask discarded aim and brace; Cog discarded jab, brace and aim. The state shows "unplayed cards discarded" but gives no way to keep them.
- **Mineral count has no use.** The state says "no use in this fight yet". I mined 3 rocks, which gave 3 minerals and nothing else. Either the minerals need a sink or the cost of mining should be made clearer.
- **Map legend is ambiguous.** Visible plain is `.` but remembered plain is `,`. Both look like punctuation at a glance, and the legend lists them on separate lines. This is easy to misread.
- **Hidden-enemy events are not logged.** Blightling f's moves were only logged once it was in sight, so the "unknown enemy" turns tell me nothing.

## Balance
- **Blightling f:** 12 HP, speed 2, 3 damage, 75% to hit. It hit Cog in rounds 6 and 7, and Cog went from 10 to 4 HP in two turns. It is strong against a lone unit on plain.
- **Cog:** aim on the attack gave 95% and a 3-damage hit (f 12→9). Cog could not kill f alone in two turns, and it took two hits back.
- **Brask:** never attacked. It spent rounds 1–2 on brace and then extracted.
- **Ada:** range 4 was never used, since no enemy was in sight when she was near the squad.
- **Mines:** the mineral count does nothing so far, so mining is a cost in AP with no return.
- **Ridge:** Cog climbed the ridge at (0,3) but never attacked from it, so I could not check the height bonus.

## Fun
- **Interesting:** the dormant wake. Cog stepped to (0,5), and f at distance 3 woke and walked in. The "notices the squad" line made the risk clear.
- **Interesting:** the 95% aimed attack on f. It felt like a real decision (spend 1 AP on aim, then 2 AP on the attack).
- **Boring:** Ada's walk north. Four rounds of single-hex moves, with no enemy and no choice to make. Cards were discarded every turn.
- **Boring:** one-hex-per-action movement means a unit's turn is many tool calls. This ate most of my budget.
- **Not fun:** losing Brask at round 2 with no warning, then playing the rest of the run with two units.