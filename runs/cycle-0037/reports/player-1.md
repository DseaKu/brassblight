<!-- player 1 | seed 838146811 | ok true | agent turns 46 | 124 s -->
## Result

- One expedition on Rustmoor. VICTORY in round 15.
- The Brassback was destroyed. Ada and Brask extracted. Cog died in round 10.
- About 47 tool calls used. No crash. The session did not end with SESSION OVER.
- Materials: 1 mineral, 1 bio material, 2 apex parts. Pay: 3 minerals.

## What I tried

- Ship: analyse minerals, research plating, fit plating 1, launch.
- Moves with move and go. Batches with several actions.
- Attacks at range 1, 2 and 4. Attacks with aim, with flank and with brace.
- Jab, trap placement, search on a cache, mine on a rock, repair.
- Mutation choices at level 1, 2 and 3.
- Extraction with the batch "go; extract".
- Illegal inputs: attack out of range, attack with 1 AP, move onto an occupied hex, trap on a rock.
- Not tested: escape, climb, hire, buy, Iron Reach, Fume Fen, fit on ship beyond plating.

## What worked

- The attack line shows each modifier: base, flank, distance, aim, cover, height.
- The THREATS line shows the next enemy attack, the hit chance and "(lethal)".
- Steam trap killed Blightling f in round 6. The enemy moved next to the trap.
- Flank gave +10 when a second squad unit stood next to the enemy.
- Repair worked while the apex was roaming, because a roaming apex is not awake.
- The "RETURN" line gave the exact extract commands.
- Illegal actions gave clear error text. Examples: "out of range (distance 5, Ada's range 4)" and "an attack needs 2".

## Problems

1. **Aim wasted out of range.** Round 3: Ada played aim with Blightling f 5 hexes away. The next attack was out of range. The aim stayed on Ada and was discarded at end of turn. The warning "[no target in range now: aim ends with this turn]" did not say the card is lost.
2. **Cards discarded at end of turn.** Round 3: Ada discarded aim x2. Round 4: Cog discarded aim. Round 5: Brask discarded brace x2. The hand note warns, but the player cannot keep the cards when enemies are close.
3. **Batch runs the next unit.** Round 8: "go -4 1; go -4 1" ran the second go for Cog after Ada had 0 AP. This is by design, but it is surprising in a batch.
4. **Steam Heart text and state differ.** The mutation text says "-2 speed from the next round on". Brask speed changed from 3 to 1 at once, in the same turn.
5. **Trap next to an enemy does nothing at once.** A trap placed next to an adjacent enemy did not trigger. It triggers only when an enemy moves next to it. The text does not say this clearly.
6. **No retaliation preview on attack.** Round 10: Cog (6 HP) attacked the Brassback. The turn had shown "(lethal)" for the apex. The attack line did not show the retaliation. Cog died to the apex's 6 damage.
7. **Kill mutation after a trap.** Brask got +2 mutation for the Blightling killed by a trap. This is correct, but it is not shown before the kill.
8. **Apex attacks stop batches.** Batches stopped often: "Ada reached mutation level 2", "an enemy died", "the Brassback came into sight". This is useful, but it limits batch play.

## Balance

- **Brassback too strong for the start squad.** 28 HP, 6 damage. Two hits killed a 10 HP unit. It hit for 5 or 6 in most turns.
- **Jab too weak.** Jab does 1 damage for 1 AP. I used it only to finish an enemy.
- **Long shots weak.** Range 4 gave -30 to hit. Attacks at range 4 had 30 % to 55 % chance.
- **Steam Heart too costly.** +1 AP, but speed fell from 3 to 1. Brask could hardly reach the fight.
- **Trap strong.** One steam trap (6 damage) killed a 12 HP Blightling.
- **Mutations useful.** Claw, plates and eye each changed the fight. Plates cut 1 damage from each apex hit.
- **Repair useful.** 4 HP for 2 AP let Brask stay in the fight.
- **Blight timer strong.** Ada reached mutation level 3 by round 14 with no kills. Mutation choices came often.
- **Never used:** escape, lens, piston, piercer, hire, sabeth, rampart, ripper (ship items).

## Fun

- **Most fun:** the trap ambush in round 6, the flank hits on the apex, and the final kill with aim and jab.
- **Good tension:** the blight timer and the apex duel with low HP.
- **Mutation choices** gave a feel of building a unit.
- **Boring:** only 2 of the 6 Blightlings came close in 15 rounds. Many turns had no enemy in sight. Waiting and discarded cards felt wasteful.