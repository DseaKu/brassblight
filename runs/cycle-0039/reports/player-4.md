<!-- player 4 | seed 825791011 | ok true | agent turns 42 | 106 s -->
## Result

- Expedition 1 (Rustmoor): RETREAT in round 11. Three units extracted. The Brassback stayed alive. Materials carried home: 1 mineral, 2 bio material.
- Expedition 2 (Rustmoor): started and ran to round 5. No enemy contact. I stopped because of the tool call limit.
- Actions: about 50 tool calls. Two Blightlings died, and the Brassback was never engaged.
- No crash or SESSION OVER. Several illegal inputs were rejected with clear messages.

## What I tried

- Ship: analyse minerals, research plating, fit plating. Later analyse bio, research springs, fit springs, launch.
- Movement: go and move to hexes, climb onto a ridge, mine a rock, extract from the landing zone.
- Combat: attack, jab, aim, brace, flank (listed, not used), repair (Ada at 2 HP).
- Cards: play aim, play brace, play jab, play leap.
- Caches: search on a perk boiler cache. Ada moved onto it first.
- Mutation: chose eye, plates and hide at mutation levels 1, 2 and 3.
- Batching: several actions in one call, and end_turn chains.
- Illegal inputs: move 5 5, go 9 9, play leap 0 3, escape without device, fit plating 1 twice.

## What worked

- Rejected inputs gave exact reasons. Example: "(5, 5) is not adjacent to Cog at (0, 1) (distance 9)".
- Hit chance lines were clear. Example: "65% to hit (base 75, flank +10, distance -20)".
- The THREATS line gave hit chance and lethal warnings before my choices.
- A move that woke an enemy was marked "[wakes Blightling b]".
- Batches stopped on the right events, for example when an enemy came into sight.
- Repair worked with no awake enemy in sight. Ada went from 2 to 10 HP.
- Extract with 1 unit gave the materials to the stock, as the ship text says.
- Ridge height worked well. Brask on a ridge hit at 95% and 90%.
- Cog extracted from the landing zone at 2 HP, which saved the unit.

## Problems

1. **Boiler text and AP do not match.** The cache text says "+1 max AP from the next turn". After search in round 2, Ada showed "AP 2/4" in the same turn. Speed dropped at once too.
2. **Mutation event text is unclear.** Round 7: "Ada reaches mutation level 1 ... (its hits now ignore 1 carapace point)". Ada had chosen Lens Eye, which is +10 to hit. The carapace text does not match the choice.
3. **Aim wording is unclear.** The actions list showed "play aim AP 1" with "[no target in range now: aim ends with this turn]". The card text says it needs 2 AP and an enemy in sight. It is unclear whether the card is wasted in that case.
4. **Apex sign stays the same for several rounds.** In expedition 2, "APEX SIGN: the Brassback is to the W of Ada, 4-6 hexes" stayed the same from round 3 to round 5. The apex never came. Without the seismograph there is no exact hex. The seismograph costs 2 minerals, and I had 1.
5. **Idle rounds.** In expedition 2 nothing happened for five rounds. Ada's "turns in N rounds" counter counted down with no contact.
6. **Missing information in the state.** The state does not show how the roaming apex chooses its path. The "unknown enemy" entries give no hint of distance.
7. **Blightling damage text.** Ada's hit on a Blightling was shown as "HIT for 3 damage" with the same base value. This matches the code, but the Blightling damage (4) is not shown for the squad.

## Balance

- **Too strong: Blightlings.** Two Blightlings with flank +10 hit Cog for 4 on most turns. Cog went from 10 to 2 HP in two rounds.
- **Too strong: ridge height.** Height +15 for the attacker made jabs and attacks near 90% or more.
- **Weak: Cog (tinker, jab cards).** Its 1-damage jabs did little. Two jabs did 2 damage in total.
- **Weak: attack cost.** Attack costs 2 AP and aim costs 1 AP. Aim plus attack uses 3 of 3 or 4 AP, so each unit acted once per turn.
- **Never used:** surge and trap caches, hire (sabeth, corvin, agna), plating on the other mechs, escape, lens, piston, seismograph. Only plating and springs were used.
- **Good:** Ada's strider range 4 with aim gave reliable kills. Mutation gave her 2 HP and 4 max HP extra at level 3.

## Fun

- **Interesting:** the ridge climb and the flank bonus. Brask's climb changed the fight at once.
- **Interesting:** the blight counter. Ada gained mutation from each kill. The choice of bonus at each level felt like a real decision.
- **Interesting:** the retreat with one extracted unit. The materials still came home.
- **Boring:** expedition 2 rounds 2 to 5 were end_turn chains with nothing to decide.
- **Boring:** the apex never came into fight in 11 rounds of expedition 1.
- **Frustrating:** the lone Ada fight at low HP. Five enemies and the Brassback were left, with no way to reach the apex.