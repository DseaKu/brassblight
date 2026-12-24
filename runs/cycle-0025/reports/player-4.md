<!-- player 4 | seed 503543968 | ok true | agent turns 44 | 113 s -->
## Result

- Victory in round 12. The Brassback died in round 11. All three squad units extracted (Cog, Brask, Ada).
- About 45 tool calls used. About 40 game actions done.
- Kills: 3 (Blightling a, Blightling b, Brassback). Four Blightlings stayed hidden and were never found.
- No engine errors. Two rejected inputs gave clear messages: `attack 4` with no unit in sight, and `salvage` off a wreck.

## What I tried

- Walked Ada to the patch wreck and salvaged it (round 2).
- Walked Brask to the harpoon wreck and salvaged it (round 2). The walk stopped when a Blightling came into sight, as designed.
- Attacked Blightling a with Ada from range 2 and range 1. Used attack, jab, and aim.
- Used harpoon and attack in one Brask turn. Used flank for Cog (round 4), which gave 85% to hit.
- Let Cog stand in front as bait. The Brassback attacked Cog (75%) instead of Ada on a ridge (60%).
- Attacked the Brassback at range 4 with Ada. Used aim (80%), then a flank (95%).
- Used patch on Ada at 2 HP (round 6). Used Ada on a ridge to lower incoming hit chance.
- Chose mutation bonuses at levels 1, 2 and 3 for all units.
- Tested `end_turn` with unplayed cards, `go` into fog, and extraction with `go` plus `extract` in one call.

## What worked

- The hit chance line is clear. It lists each modifier (base, cover, height, flank, aim, distance).
- The THREATS line was accurate. Predicted attacks happened as written, including the 60% and 75% values.
- Flank worked as described. Its +10 showed in the hit chance text.
- Harpoon ignored the Brassback carapace. It dealt 4 damage at 75%.
- Batch commands such as `attack 4; play jab 4` ran in order and stopped on the right events.
- Stopping on new sightings (for example `Blightling b [5]` in sight) kept the turn under control.
- `go ... ; extract` on a landing hex worked with 0 AP left.

## Problems

1. **No warning before salvage discards the hand.** Round 2: Ada's two `aim` cards were discarded by `salvage`, with no warning in the act result. The action text says "discard the hand", but the player may miss it.
2. **Unused cards are lost at end of turn.** Brask's `harpoon` (round 3) and `jab` (round 4) were lost. The HAND NOTE appears, but the rule is harsh when no enemy is in reach.
3. **`play aim` is listed when no target is in reach.** Round 4, Cog: the list said "no target in range now: aim ends with this turn". The card should not be offered in that case.
4. **Mutation offers stay open and are easy to miss.** Brask had a level-2 offer from round 7 until its next turn. Cog's offers were shown as "free bonus" only in the MUTATION line. Consider a clearer prompt.
5. **Blightlings are hard to find.** After round 4, four Blightlings never came into sight. The SIGNS and FAR SIGN lines did not help me find them. The Brassback was the only target I could reach.
6. **Wreck tile under a unit.** After a unit salvages or stands on a wreck, the map shows the unit number, not W. This is fine, but the WRECKS line says "salvaged" only after the wreck is used. A small clarity gap.

## Balance

- **Too strong: Blightlings.** A Blightling hit for 4 at 75%. Ada went from 10 HP to 2 HP by round 5 after two hits from Blightling a.
- **Too strong: flank with Lens Eye.** Brask and Cog hit the Brassback at 95% once flanked and with Lens Eye. Only 4 hits were needed after level 2.
- **Too weak: early Brassback fight.** At level 0, Ada did 1 damage per hit (carapace). The fight is only possible after mutation level 2.
- **Too weak: jab.** Jab does 1 damage and costs 1 AP. It was used only for finishing blows. It was rarely the right choice.
- **Strong: harpoon.** 4 damage, range 3, ignores carapace. It was the best card in this run.
- **Strong: patch.** +4 HP saved Ada twice.
- **Never used: brace.** Brace was played only to protect idle units at the end of turn. It did not change any outcome I saw.

## Fun

- **Interesting:** Round 9 Brask flank plus harpoon, and round 10 focus fire on the Brassback from three units. Each unit had a clear job.
- **Interesting:** Baiting the Brassback with Cog. The enemy chose the target with the higher hit chance, so the bait worked as the THREATS line predicted.
- **Interesting:** Ada on a ridge at 2 HP, then a kill at 90% that gave +2 mutation.
- **Boring:** Rounds 4 to 6. Units moved 3 hexes per turn with few choices, and the Blightling fight was slow.
- **Boring:** Rounds 7 to 8. Waiting for the Brassback to approach took several turns without action.