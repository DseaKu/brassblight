<!-- player 2 | seed 56514260 | ok true | agent turns 29 | 53 s -->
## Result
- Expedition 1 (Rustmoor) ran to round 6 and ended in RETREAT. Ada extracted alone at 5/13 HP. Brask (round 6) and Cog (round 5) died. The Brassback was never hit.
- Expedition 2 (Fume Fen) started and was stopped after round 2 with all three units alive. I did not finish it.
- About 34 of the 80 tool calls were used. No SESSION OVER message appeared. No tool crashed.
- Ship actions done: analyse minerals, research plating, fit plating (Ada, then Tilda), select fumefen, launch.
- In expedition actions: about 20 moves, go, search, play surge, mine, play aim, play brace, play jab, attack, flank, extract, and march.

## What I tried
- **Expedition 1, round 1:** `go -4 0` batched three times. Ada walked three hexes and stopped when Blightling c came into sight. `move 5 5` was sent to Cog, which is not adjacent. `go 0 -5` was batched twice.
- **Round 2:** Ada searched the boiler cache at (-4,0). Cog searched and got surge x3 (round 3). Cog mined the rock at (-1,-4). `play surge` was used.
- **Round 3:** Ada used `play aim; attack 6; play jab 6` against Blightling c. Cog brace was played. Ada was hit to 9 HP.
- **Round 4:** Ada `play aim; attack 6`, then moved away. Brask flanked and attacked. Cog went to (-4,-1) next to the Brassback, which had climbed onto the ridge at (-5,-1).
- **Round 5:** Cog attacked and jabbed Blightling c, then died to Blightling c and the Brassback in the same round.
- **Round 6:** Brask died to the Brassback (85% hit, flank). Ada moved one hex onto the landing zone and extracted.
- **Ship, after the retreat:** Fit plating on Tilda, select fumefen, launch.
- **Expedition 2, round 1:** `escape` was tested with no device (correctly rejected). `march -5 0` was tried. End_turn was batched three times.

## What worked
- Rejected inputs give clear errors with the legal list. Examples: "(5, 5) is not adjacent to Cog at (0, 1) (distance 9)", and "'escape' ... the mech of Ada has no escape device (on the ship: 'research escape', then 'fit escape <unit id>')".
- Batches stop at useful points: an enemy waking, the apex coming into sight, a unit losing HP or dying.
- Warnings are clear: "[wakes Brassback]" on moves, "[ends the turn: no extract in this turn]", and HAND NOTE lines before end_turn.
- Hit-chance breakdowns in attack lines (cover -25, flank +10, height +15, distance -10) were easy to read and matched the results.
- The THREATS section was accurate. It correctly predicted Blightling c and the Brassback attacks on Ada, Cog and Brask.
- Extraction and the RETREAT rules behaved as described. Ada's extract carried 1 mineral home.
- Supply caches and their one-use items (surge) worked as written.

## Problems
1. **Max AP after the boiler perk.** After `search` at (-4,0) in round 2, the state showed "AP 1/4" and "AP -/4" at once. The perk text says "+1 max AP from the next turn". Speed also dropped from 5 to 3 immediately, which is documented.
2. **March moved only one unit.** In expedition 2, `march -5 0` moved Ada three hexes north-west to (0,-3). Tilda and Orrin did not move. The rule says "the whole squad walks there". The result line also said "Now: Orrin, AP 3/3" with no explanation of why Ada was the one that moved.
3. **Hand discards are inconsistent.** Brask discarded "jab, jab" in round 3 with no enemy near. Cog discarded "aim" in round 3 while Blightling c was within 6 hexes. The HAND NOTE text says cards are kept when no awake enemy was within 6 hexes at the start of the turn. Which rule applies is not clear from the text.
4. **Unclear hint on move.** `move 2 0` in round 1 was marked "[ends the turn: no extract in this turn]" with no explanation. It is not clear whether the move ends the turn or just blocks extraction.
5. **Sign text is vague.** Near the end of round 2, "APEX SIGN: ... hidden by rock or ridge" appeared. There is no hint that this affects attacks or only the sign.
6. **Death timing is hard to read.** Cog went from 6 HP to 0 when the Brassback hit for 6. The death message came after the hit line, which is correct, but nothing warned before the Brassback's move that a 95% hit with 6 damage was lethal. The THREATS line did say "(lethal)" only for some entries.
7. **Mine text.** The mine result said "+1 squad mineral" correctly. The ship later showed the mineral only after extraction. Fine, but the in-expedition state does not show that the mineral is at risk until extraction.

## Balance
- **Blightling c (4 damage, 75% to hit)** was the main threat in round 3 to 6. It hit Ada, Cog and Brask about every turn and was never killed. Each turn one unit lost 4 HP.
- **Brassback (6 damage)** killed Cog and Brask within one round each once it reached them. It was far too strong for a squad of 10 HP units with no healing.
- **Cover and height** mattered. The Brassback on a ridge got +15 to hit us and the flank bonus was big.
- **Surge** gave a real extra action. It was never needed in combat.
- **Aim** worked well: +20 to hit on a 1-AP card.
- **Perk boiler** gave 4 AP but cost 2 speed. It was useful for one search, but it does not feel worth 2 speed in combat.
- **Starting ship material** (4 minerals, 2 bio) was enough for one plating fit only. There is no good first purchase after that.

## Fun
- The early exploration with caches (boiler, surge, pods) and the map fog gave a good feel of discovery.
- Flanking and then attacking with Brask, and the Blightling trading hits with Ada, felt tactical.
- The tracks and "senses a trace" lines made the hunt feel real.
- The worst moment was losing Cog to a 6-damage apex hit after the team had no way to heal. Nothing before that moment asked me to pull the unit back. Retreating to extract with Ada alone was the only way out, and it was not a satisfying end.
- Being unable to kill Blightling c with 2-3 attacks per turn (many misses at 50–60%) was frustrating.