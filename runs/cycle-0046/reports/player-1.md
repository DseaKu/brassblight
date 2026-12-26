<!-- player 1 | seed 402078512 | ok true | agent turns 53 | 94 s -->
## Result
- Finished expedition 1 on Rustmoor with **VICTORY in round 14**. The Brassback died in round 12, and Cog and Brask extracted in round 14. Ada died in round 10.
- Ship phase: analysed minerals, researched plating, fitted it to Ada, launched. Ship stock after the win: minerals 7, bio 4, apex parts 2. Iron Reach opened.
- About 58 of 80 tool calls used. No SESSION OVER message. The tool errors I hit were all my own mistakes (wrong target, AP too low, a jab card I had already played), and the messages explained each one.

## What I tried
- Ship: analyse, research, fit, launch. Also `select fumefen` was in the action list but I did not use it.
- Movement: `move` (illegal non-adjacent target, rejected), `go` (multi-step, also through a friendly unit's hex), `march` (stopped after 0 rounds on newer tracks), `climb` (listed, not used), `mine` (rock to scrub, +1 mineral).
- Items and pods: `search` on the boiler cache, `absorb` on a blight pod, `search` also gave +HP.
- Cards: `aim`, `brace`, `jab`, `play aim` followed by `attack`, `play jab`, `repair`, `flank` (listed, not played).
- Combat: killed Blightling f (4 attacks, three units), then fought the Brassback with 5 attacks from three units, including a kill by Brask.
- Mutations: took `eye`, `hide`, `plates`, `heart`, `regrow`, `claw` across the squad.
- Turn order: watched the enemy turn order and the apex's round-by-round moves. Used batches like `end_turn; play brace; end_turn`.
- Extraction: `go -1 2; extract` for Cog and Brask at the landing zone.

## What worked
- The batch rules behaved as described. Batches stopped on "enemy came into sight" and "apex woke" and on each turn end.
- Rejected actions gave clear errors with the right fix: `attack 9` at distance 7, `attack 9` with 1 AP, and `play jab` with no jab card.
- Hit chances were shown before each action (for example "95% to hit (base 75, flank +10, aim +20)"), so the choices were easy to read.
- Flank and aim bonuses were applied and shown in the results.
- The blight warning ("turns into an enemy in round 15") was accurate and gave time to extract.
- Ship-side results were clear: the Ada loss, the recruit Tilda with the start mech, and mutations not carrying over to the roster.

## Problems
1. **Aim is wasted when attack needs more AP.** Round 3, Ada had 2 AP. `play aim; attack 9` spent 1 AP on aim, then rejected the attack (1 AP left, attack needs 2). The aim card was lost. The aim rule says "2 or more AP", which is checked before the cost. A player needs 3 AP for aim plus attack, and the text does not say so.
2. **Hand-discard text contradicts itself.** Round 3: "keeps the unplayed hand (no awake enemy in sight was within 6 hexes at the start of the turn)". Round 5: "discards the unplayed hand: aim" with no enemy close. The NOTE lines also say "No card in hand works with 1 AP" while brace costs 1 AP. Players cannot predict what survives a turn.
3. **Output is very large.** Every act and observe prints the full map, unit list, and rules text (several thousand tokens). After about 20 calls the useful lines (HP, AP, threats) were hard to find.
4. **`go` route is long.** Brask `go -2 7` from (-3,6) took a 4-step detour for a 2-hex target (through (-1,6)). This is expected but surprising; the text says "3 steps" without the reason.
5. **Mutation offers can stack.** Cog got two offers in a row (levels 1 and 2 in quick succession). The offer waits for the unit's own turn, so Brask sat at level 2 for a full round with an open offer. Only the active unit's offer is shown.
6. **Thick Hide HP timing is unclear.** Ada took 6 HP (13 to 7), then Thick Hide gave +4 max and +4 HP to 11/17. Fine, but the observe screen showed "mutation 3/15" for two rounds before the offer was taken.
7. **Brask kill gave unstable at 12.** The kill-warning ("kill gives Brask mutation 12: unstable") appeared only on the attack action. It was accurate, but I could not see the threshold ahead of time.

## Balance
- **Apex is too strong for this unit set at level 0.** Brassback (28 HP, 6 damage, carapace 1) killed Ada at 17 max HP in three hits (13, 7, 0). Units with 3 damage do 2 per hit before mutation, so the fight needed about 14 hits. Mutation level 1 (ignore 1 carapace) made it reasonable.
- **Blightlings are too weak to matter.** Blightling f (4 damage, 12 HP) died to 4 attacks across three units. The only real threat came from the apex.
- **Brask's kill and absorb path was very strong.** An absorb (+3 mutation) plus two kills gave Brask level 3 by round 11 and then carried the final hits.
- **Rough pacing:** 14 rounds was a long fight for one apex. Blight rose from round 6, which forced extraction timing.

## Fun
- **Interesting:** the apex hunt. It roams, wakes when a unit is within 4 hexes, then comes to you. Choosing when to wake it was a real decision.
- **Interesting:** mutation choices. Claw vs eye vs plates changed the turn math (claw gave the kill on Brassback with 4+1).
- **Interesting:** the blight timer as pressure. The warning gave a clear extraction plan, though the recovery took an extra round.
- **Boring:** long walks with no enemy in sight. Rounds 1–3 were mostly moves and searches with little to decide.
- **Boring:** one-AP leftovers. With 1–2 AP left most turns ended with nothing to do.