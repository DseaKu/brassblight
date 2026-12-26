<!-- player 4 | seed 554917597 | ok true | agent turns 45 | 91 s -->
## Result
- **Expedition 1 (Rustmoor):** RETREAT in round 7. Brask extracted in round 6 at 4/10 HP, Ada extracted in round 7 at full HP, and Cog died in round 6. The Brassback was still alive at 28/28 HP, so no pay. Materials carried home: 2 minerals and 2 bio.
- **Expedition 2 (Rustmoor):** started with Ada, Brask and the new recruit Tilda. It stopped unfinished in round 5 with the Brassback hunting. Ada was at 7/13 HP next to it, and Brask and Tilda had not extracted.
- **Errors:** no crashes. Several rejected inputs (out-of-range attack, moving into rock, 1-AP attack, ridge via `go`) all returned clear messages.
- **Tool calls:** about 68 of 80 used.

## What I tried
- Ship: analyse minerals, research plating, fit plating, launch. Later research seismograph in the ship phase.
- Moves: `go` toward caches, pods and the seismograph hex; `move` to adjacent hexes; `flank`; `climb` (only as a suggested error).
- Cards: `play aim` then attack (aim gave +20 and the hit chance showed it), `play brace`, `play jab` (not used; no adjacent target at the time).
- Attacks: basic `attack` at range 1 and range 4; a kill on a Blightling; Brassback attacks with carapace.
- Items and pods: `search` on the surge cache, `play surge` (not used), `absorb` on a full pod, and the Cog mutation choice.
- Support: `repair` (Brask 6→10 HP), `mine` on rocks, `extract` on L, and `end_turn` batches.
- Illegal inputs: `move 5 5` (not seen, too far), `go 0 4` (rock), `attack 4` at distance 6 and with 1 AP, `mutate claw` in the wrong turn, `absorb` off a pod, `go 5 -2` onto a ridge.

## What worked
- Hit-chance lines are very useful. They list each modifier (flank +10, aim +20, distance -30, height ±15, carapace) and the THREATS line predicts the enemy's next attack.
- The "turn stays open on L with 0 AP" message and the HAND NOTE (cards that would be discarded) prevented mistakes.
- The seismograph gives the apex's exact hex and `go 10 -3` walked toward it.
- Flank plus attack on a Blightling killed it in round 3. Aim plus attack is a good combo.
- The extract rule works as described. A retreat with a living unit keeps the materials.
- Ship text was clear: costs, locks and reasons on every action.

## Problems
1. **Ada never reshuffled (possible bug).** From round 4 of expedition 1, Ada showed "draw pile 0, discard 4" through round 7 and kept the same two cards (jab, aim). Brask, by contrast, got "shuffles 6 discarded cards into a new draw pile" in round 6. Either Ada's deck is stuck or the draw rule is not shown.
2. **Hand size is not stated.** Units never held more than 2 cards at turn start, and draws stopped (Ada in round 2 drew nothing). The rule behind this is not in the state text.
3. **`go` step counter is misleading.** Messages say "3 steps" or "1 step" while "Whole route" says 7 steps or 9 steps. The "steps" number seems to count only this turn's movement, but that is not explained.
4. **Turns wasted without a warning.** In expedition 2, when no enemy was in sight, `end_turn` left 3 AP unused for every unit. That is allowed, but a plain warning would help when a batch ends turns by accident.
5. **Mutation choice is easy to miss.** Cog's offer ("Choose ... in the turn of Cog") shows only at its turn start. I queued `mutate hide` by mistake because I did not re-read the offer. A reminder in the batch result would help.
6. **Ship text.** "Each analysis and each research works once per campaign" was clear. But the seismograph line in the research list still says "needs no fit", which is confusing next to the other upgrades.

## Balance
- **Brassback (Rustmoor) far too strong for the start squad.** It hit for 6 at 75–90% (more with height +15), so two hits killed a 10-HP mech. Our hits did 2 damage after carapace 1, so 28 HP took many turns. No squad killed it in 7 rounds of expedition 1.
- **Blightling is a fair threat.** 12 HP, 4 damage; the squad killed one easily with flank and aim.
- **Start upgrades too expensive.** The 4 start minerals bought only plating. Lens, piston and springs need bio research too. Some pay-offs are out of reach on the first expedition.
- **Pods and caches are good value** (surge ×3, boiler, trap) but the absorb mutation cost is too high early: Cog went to mutation 5 and then 6 and died soon after.
- **Never used:** escape, springs, piercer, harpoon, leap, steam trap and the `repair` by a Sabeth pilot (not hired).

## Fun
- The apex encounter is tense. The Brassback came out of the fog, hunted, took the high ground (+15 to hit for it, -15 for us) and picked off the weakest unit.
- Flank and aim combos on a Blightling felt satisfying, and the hit-chance breakdown made the choices clear.
- Turning a dying Cog's mutation into Thick Hide, then Lens Eye, was a real choice.
- The slow part was walking: units spent 2–3 rounds walking toward caches and the apex, and a lot of rounds passed with nothing to do.