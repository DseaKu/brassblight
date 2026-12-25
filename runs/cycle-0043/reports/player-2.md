<!-- player 2 | seed 3125852 | ok true | agent turns 45 | 106 s -->
## Result
- Expedition 1 on Rustmoor ran 14 rounds and ended in RETREAT. Brask, Cog and Ada all extracted, and 2 minerals and 3 bio material came home. The Brassback was never found, let alone killed.
- Actions done: about 45 expedition actions and 3 ship actions (analyse minerals, research plating, fit plating, launch; then analyse bio, research lens, fit lens). I did not start expedition 2.
- Rejected actions: 3, all with clear messages ('play jab 99' with no such unit, 'attack 6' at distance 5, 'hire agna 2' with too few minerals).
- No crashes or SESSION OVER. About 59 of 80 tool calls used.

## What I tried
- Ship: analyse minerals, research plating, fit plating to Ada, launch. Later analyse bio, research lens, fit lens to Ada.
- Cache searches: trap cache (Cog, trap x3), barrel (Ada, +1 range), boiler (Brask, +4 HP, +1 max AP, -2 speed). The surge cache was never reached.
- Wreck salvage (harpoon wreck at (5,-1)): +2 minerals and two harpoon cards.
- Absorbed a blight pod with Cog (mutation 6 to 9, +1 bio). Mutation offers for levels 1-3.
- Steam trap: placed by Cog at (-1,-3); a Blightling walked into it and took 6 damage.
- Combat: basic attack, jab, aim+attack, harpoon x2 (cost 1 AP each), brace.
- Repair (Ada, +3 HP at 10/13), extraction with 1 AP left, early extraction of the 2-HP Brask.
- Illegal inputs: unknown unit id, attack out of range, hire without minerals.

## What worked
- Error text is clear. 'attack 6' at distance 5 said "not adjacent (distance 5)" and the batch stopped without running the rest.
- The hit-chance breakdown is very useful: "base 75, height -15, distance -40, aim +20". Players can see why a shot is 20%.
- The turn-order line, THREATS line and hand notes made it easy to plan.
- Traps work as described. The 6 damage ignores carapace and ends the enemy's turn.
- Extraction and RETREAT worked as described. Materials went to the ship when a unit extracted, and the next expedition starts from the ship.
- Harpoon costs 1 AP and does 4 damage. It is the best card for finishing enemies.
- Search at a cache heals +4 HP, and the heal also works on the searching unit mid-fight.

## Problems
1. **My mistake, but the game did not warn me.** Round 4: Brask stood next to a hunting Blightling with 3 AP. I sent `end_turn` and wasted the whole turn. The `end_turn` output only showed a HAND NOTE. A warning like "an adjacent enemy and 3 AP are unused" would help.
2. **Search after moving needs AP left.** `go 4 1; search` stopped after the move because the turn ended at 0 AP, so the search never ran. This is not explained anywhere.
3. **Cards are discarded when an enemy is near but out of reach.** Cog discarded aim and jab in round 5 and aim and brace in round 6 because a Blightling was within 6 hexes. Neither card could be used that turn.
4. **Hand-size cap.** The hand stayed at 2 and the draw pile was unused for many turns. Ada held aim, aim from round 1 to round 7 with no enemy in sight.
5. **Pile counts are confusing.** In round 14 Ada showed "draw 2, discard 5" after the reshuffle. The text does not say when a reshuffle happens.
6. **Cog and Ada cannot reach the apex with the mech list given.** The Brassback's roaming and sign were shown, but there was no way to find it in time with 2-3 units.
7. **Mutation level text.** At level 1 the message says "its hits now ignore 1 carapace point of the apex" before the bonus is picked. This is fine but slightly misleading.

## Balance
- **Too strong: enemies on ridges.** A Blightling on a ridge (height +15) hit Brask at 90%. It hit four times in a row for 4 damage each. Brask went from 10 HP to 2 HP in three rounds.
- **Too weak: strider's range.** Each hex beyond the first costs -10 to hit. At distance 5 Ada's basic attack had 20% chance and at distance 4 about 30%. Harpoon (range 3) at distance 2 was 60%.
- **Strong: steam trap.** 6 damage on a 12-HP Blightling, and it can be placed in front of the squad.
- **Strong: plating and lens.** Plating made Ada's 13 HP useful. Lens gave +5 hit on attack and harpoon.
- **Never used:** the Brassback was never engaged. Piston, springs, piercer, escape and seismograph were not researched or fitted.
- **Mutation.** Blight 15 comes fast. A pod absorb (+3) and kills (+2 each) brought Cog from 6 to 11 by round 11, so Cog turned into an enemy in about 5 rounds.

## Fun
- **Interesting:** the trap-and-retreat sequence with Cog and Brask. The trap caught the Blightling at 6 damage, and Brask escaped by walking 4 hexes away at 2 HP.
- **Interesting:** the early extraction of Brask (2 HP) to lock in materials for a RETREAT. It felt like a real decision.
- **Interesting:** the wreck salvage and the choice to absorb a pod for power at the cost of time.
- **Boring:** rounds 1-4 were mostly walking to caches while nothing was in sight. The sense of "something is coming" was only in the SIGNS line.
- **Boring:** repeated end-of-turn discards and waiting for the blight counter.
- **Unclear:** the apex stayed "roaming" and out of sight for 13 rounds. It was never a threat to the squad, so the hunt felt distant.