<!-- player 2 | seed 530536082 | ok true | agent turns 37 | 57 s -->
## Result
- Victory in round 4. All three Blightlings were destroyed, and no squad unit was lost (Ada finished at 6/10 HP, Cog at 8/10, Brask at 10/10).
- About 36 tool calls used. No crashes or rule-breaking outputs. One rejected action (attacking a dead enemy), and it returned a clear error.

## What I tried
- **Aim then attack/jab** (Ada R1, Cog R1, Ada R2, Ada R3, Ada R4, Cog R4): aim (1 AP) followed by an attack (2 AP). The preview updated correctly, e.g. Ada's R1 attack went from 85% to 95%.
- **Flank** (Cog R2 to (2,-1), Cog R3 to (1,-2)): flank cost 1 AP and dashed 2 hexes. The next attack got +20 ("flank +20"), e.g. Cog's R2 attack on c hit at 95%.
- **Mine** (Brask R1, rock at (1,1)): mined for 1 mineral and the rock became scrub. Brask then moved onto it and jabbed Blightling a at 95%.
- **Move + attack in one turn** (Brask R2 to (1,0), attack c; Brask R3 to (1,-1), attack b).
- **Jab** (Brask R1, Ada R3, Cog R4): 1 damage, correctly used for finishing.
- **Ranged attack at distance** (Ada on Blightling c at distance 4, shown 45% before aim, 65% with aim): distance penalty shown correctly.
- **Illegal input:** "attack 4" after Blightling a died (R2). Returned "no living unit has id 4" plus the legal action list.
- Ending turns with unused cards and AP to see discards and loss of unused AP.

## What worked
- Hit-chance breakdown in the action list is very clear (base, flank, cover, distance, aim).
- The THREATS section made each enemy's target obvious before my turn.
- Draw/discard/reshuffle works: Ada's draw pile emptied in R3 and reshuffled 6 discards at the start of R4.
- Turn order follows speed and is shown each round; dead enemies drop out of it.
- Mining and rock-to-scrub changed the map and gave a new route for Brask.

## Problems
- **Enemies get the flank bonus too, but the rules text reads as squad-only.** In R2 the THREATS line said Blightling b would hit Ada at "95% (base 75, flank +20)" because c stood next to Ada. The RULES line says "flank = squad only" but refers to the flank *action*. The bonus rule ("another unit of the attacker's side") is ambiguous about whether enemies can use it. Please clarify.
- **Unused cards are silently discarded at turn end.** Brask drew brace+aim in R3 and both were discarded with no use. It may be intended, but the early-warning text "unplayed cards discarded" is easy to miss when the hand is full of useful cards.
- **Brask had no useful card for most of the fight.** Brace is a pure defence card, and with the enemies' hit chances already at 75% it did nothing for the attacker.
- **Mineral has no use.** The state says "no use in this fight yet". The mineral I gained (1) has no effect, so mining is a pure map-clearing action in this build.
- **Minor state detail:** the discard count in the UNITS list is shown, but the draw pile reshuffle only happens when a unit draws, so the pile can show 0 while cards still sit in the discard. This is correct but could confuse a player.
- **Enemy target choice always landed on Ada** in R2–R3 (the unit with the highest hit chance). This was predictable from THREATS, which is good, but it means Ada took all the damage.

## Balance
- The squad was far stronger than the three Blightlings: 8 HP, 2 damage each, 75% to-hit on them. Every enemy died within 3 rounds without being able to kill anyone.
- Aim (+20) almost always made the difference between a miss and a hit. Aim is the best card by far in this build.
- Brace was never worth playing because enemies were already at 75%+ to hit a squad unit and only attacked with 2 damage.
- Jab (1 damage) was only useful as a finisher for a 1-HP enemy.
- Cover (scrub) was a -25% penalty that mattered: b on scrub was at 50-70% for the squad.

## Fun
- **Interesting:** the flank + aim combo. Positioning a second unit adjacent to a target, then aiming, gave 95% shots and felt like real tactics.
- **Interesting:** the choice to mine a rock to open a path for Brask on R1 changed a turn that otherwise had no good action.
- **Boring:** the fight was too easy. The enemies never threatened a kill, the enemy turns were mostly walking and one attack each, and the last 2 rounds were repetitive aim-plus-attack. A larger enemy count or tougher blightlings would make the card decisions matter.
- **Boring:** Brask spent R1 and R3 with no legal target in range and no real choice.