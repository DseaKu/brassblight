<!-- player 2 | seed 345646018 | ok true | agent turns 44 | 120 s -->
## Result

- One expedition, on Rustmoor. Victory in round 12: the Brassback was destroyed and Brask extracted.
- Ship actions: analyse, research, fit, and a second research (piercer) after the victory.
- Units lost: Cog (round 9, Blightling) and Ada (round 12, Brassback).
- Tool calls used: about 51 of 80. No game errors. The rejected inputs were deliberate tests.

## What I tried

- Ship: analyse minerals, bio and apex. Research plating, lens and piercer. Fit plating, lens and piercer.
- Movement: `go` to a cache, wreck and far hexes. `move`, `climb` (ridge), `flank` was listed.
- Items: searched 3 caches (boiler, surge, trap). Played surge. Placed steam traps. Salvaged 2 wrecks.
- Combat: basic `attack`, `jab`, `harpoon`, `play aim`, `play brace`, `play patch` (not played, no damage taken in time).
- Mutation: chose bonuses for all 3 units (eye, claw, plates, hide, heart offers).
- Illegal inputs: `move 5 5` (not adjacent, rejected). `fit lens 2` with no minerals (rejected).
- Ended turns with AP left, and with `end_turn` batched after `go`.
- Not tried: `repair`, `play patch`, Brask's ridge climb attack, buying rampart or ripper.

## What worked

- Batch actions stopped at the right moments (turn end, HP loss, new mutation level, apex sighted).
- The threat lines were accurate. Blightling and apex hit chances matched the rolls.
- Steam trap: Brask's trap at (-4, 4) hit the Brassback for 6 damage. The text said so, and it ended the apex's move.
- Surge gave 2 AP. Cog used it for two attacks in round 7.
- Harpoon ignores carapace. Ada's and Brask's mutation reduced carapace to 0.
- Salvage gave +2 minerals each. Mines gave +1.
- Ship messages were clear. Lost pilots were replaced with the start mech, and the message said so.

## Problems

1. **Confusing carapace text.** Ada's attack message reads: "3 damage, carapace 1: no effect (Ada has mutation level 1; each level ignores 1 carapace point)". The damage still applied (25/28 after the hit). "No effect" suggests the opposite. Use a clearer phrase, such as "carapace 1: ignored by mutation".
2. **Boiler perk text is hard to read.** It says "+1 max AP from the next turn of the unit on and -2 speed from the next round on (speed sets only the turn order)". Ada's speed fell from 5 to 3 for the rest of the run. The text does not say that movement range also changes. Also, the AP line shows "-/4" but no note explains the speed cost in the unit list.
3. **Salvage discards the whole hand.** Ada lost her `aim, aim` in round 3 and her `patch, patch` in round 5. The action list states this, but the cost is high. Show the discard in the action line before the player chooses.
4. **Repeated "BATCH STOPPED" text.** After each unit's last AP, the batch always stops with "Not run: end_turn". This is correct, but it appears in almost every call. A shorter note would help.
5. **Hand note gaps.** Brask's `play aim` line says "[no target in range now: aim ends with this turn]". The rule is not explained. The HAND NOTE also says "discarded" when a card is still legal. This is unclear.
6. **Hidden enemies never appeared.** Five of six Blightlings never came into sight in 12 rounds. Only Blightling e and the apex fought. The "SIGNS" lines did not help find them.
7. **Blight and mutation rise without kills.** Ada's mutation went from 0 to 6 by round 11 without a kill. The UI shows "turns in N rounds without kills", but not the rate of rise. Players cannot plan for it.
8. **Ship: free recruit names.** "Tilda" and "Orrin" get the same ids (1 and 3). This is documented, but the roster view does not mark them as new.

## Balance

- **Too weak: jab.** Jab does 1 damage. Two jabs cost 2 AP and deal less than one basic attack. Brask used jab only to finish the apex.
- **Too strong: steam trap.** 6 damage, no AP cost in the enemy turn. The apex walked onto it.
- **Too strong: harpoon.** 4 damage, ignores carapace, reaches 3 hexes. It was the best attack against the apex.
- **Too strong: enemy hits on mechs.** A Blightling hits 4 at 75%. The tinker (10 HP) died after two hits. The apex hits 5 to 6 at 75 to 85%. Ada (13 HP) died after two apex hits.
- **Never used:** ripper, rampart, piston, lens fit on a unit that died, `play patch`, `repair`.
- **Brask (bulwark, 10 HP) was strong.** It took no damage in 12 rounds. Thick Hide added +4 HP.

## Fun

- Round 5 to 9: the Blightling and Cog duel. Cog reached 2 HP and every hit mattered.
- Round 8: the surge decision (4 AP for attack, jab and brace in one turn) was a good choice.
- Round 9: the trap at the apex's next hex. It changed the fight.
- Round 11 to 12: three units lowered the apex from 10 HP to 0 with attacks and jabs. The final jab kill was tense.
- Slow part: rounds 1 to 4 had no enemy contact. Units walked to caches and wrecks. This took about 40% of the calls.
- Slow part: each unit moved 3 to 4 hexes per turn. Several turns ended with 1 to 2 AP lost.