<!-- player 3 | seed 14716620 | ok true | agent turns 47 | 116 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 13.
- The Brassback died in round 12, killed by Ada.
- All 3 units extracted: Brask (round 8), Cog (round 12), Ada (round 13).
- Materials carried home: 4 minerals, 1 bio, 2 apex parts. Pay: 3 minerals. Iron Reach opened.
- Ship actions done: 3 (analyse minerals, research plating, fit plating 1), then launch.
- Expedition actions: about 60 tool calls. Rounds played: 13.
- No crashes. Four actions were rejected, all with clear reasons (see Problems).

## What I tried

- Ship: analyse minerals, research plating, fit plating 1. Then tried research escape with 0 minerals and fit plating 1 twice. Both were rejected.
- Movement: go to caches and wrecks, plain move, mine a rock, move onto a wreck and salvage it.
- Searched two caches (surge x3 from Cog, and a repair test).
- Cards: brace, aim, jab, harpoon, surge. Attacks at range 1 and range 2 to 4.
- Apex fight: aim + attack, harpoon x2 + surge + attack, jab after a miss.
- Mutations: chose plates, claw, hide, regrow.
- Extract with `go 2 -1; extract` for each unit.
- Illegal inputs: `move 5 5` (not adjacent, unseen), `fit plating 1` (already fitted), `research escape` (no minerals).
- Not tested: escape, springs and leap, steam trap, flank, climb, patch, sabeth/corvin/agna, rampart/ripper, seismograph, turned pilots.

## What worked

- Ship flow is clear. Costs and locks are shown per action.
- The `go` command walks several steps and stops at the right place.
- Flank bonus (+10) showed in the hit chance text when an ally stood next to the target.
- Hit-chance breakdown lines are very clear, for example `85% (base 75, flank +10, aim +20)`.
- Carapace text is clear: `carapace 1 ignored: Ada has mutation level 2`.
- Harpoon ignored carapace as stated: 4 damage on the apex.
- Wreck salvage gave +2 minerals and 2 harpoon cards at once.
- Cache search gave the item and the expected uses.
- Repair gave +4 HP to Brask, as stated.
- Extraction hint line (`RETURN: ... go 2 -1; extract`) is useful.
- Victory summary and pay lines are correct.

## Problems

1. **Huge output on every rejected action.** A rejected action prints the full ship action list twice, and each `observe` repeats the full rules text. This costs a lot of context.
2. **`play aim` is listed as legal with no target.** Example: Brask, round 2, `play aim  AP 1 ... [no target in range now: aim ends with this turn]`. The wording does not say whether the card is wasted.
3. **`go` to a cache uses all AP.** Cog, round 1: `go -3 4` reached the cache with 0 AP, so `search` was rejected. The action list does not warn that `search` needs 1 AP left.
4. **Wreck cards vanish with no keep option.** Cog, round 3: salvage gave 2 harpoons. No enemy was within 3 hexes, so both were discarded at end of turn (`Cog discards the unplayed hand: harpoon, harpoon`). The HAND NOTE warned, but there is no way to keep them.
5. **Hand discard is harsh.** Ada, round 3: `jab, aim` discarded because a Blightling was 5 hexes away and awake. The rule is correct, but the player has no way to save cards.
6. **Surge used with nothing to do.** Cog, round 2: `play surge` with no enemy in sight, then 3 AP lost at end of turn. The card text does not warn about this.
7. **Blightlings barely engaged.** Six were listed. Only one Blightling came into play (round 1 onwards). The other five never came into sight.
8. **Mutation offer text.** `Brask reaches mutation level 1 ... Brask chooses in the turn of Brask (0 AP)`. This is clear, but the offer shows only in that unit's own turn, so the player must wait. The turn order line does not show the pending choice.

## Balance

- **Brassback (apex) is strong against 10 HP units.** It hit Ada for 6 in round 7, and Cog for 6 in round 10. Its 6 damage can kill a 10 HP unit in one hit.
- **Blightling is strong against the bulwark.** Brask was hit for 4 three times (round 3, round 4). A 75% hit chance is high at the start.
- **Harpoon (4 damage, ignores carapace, 85% with flank) is the best card.** It gave the most damage per AP against the apex.
- **Aim is strong.** +20 to hit made 95% hit chance in several attacks.
- **Mutation bonuses are strong.** Hide (+4 max HP and +4 HP), claw (+1 damage), and level-1 ignore of carapace made Ada and Cog effective.
- **Bulwark (Brask) is weak on damage.** It did 3 damage at range 1. It was useful only as a shield and as a bonus for flank.
- **Surge is strong for the active turn only.** Cog used it to attack twice in round 10, and that won the damage race.

## Fun

- **Fun:** the apex fight. Three units fought the 28 HP apex over rounds 7 to 12. Each turn had a real choice: aim and attack, harpoon, or retreat.
- **Fun:** mutations changed each unit. Ada's level-1 bonus turned the apex fight in her favour.
- **Fun:** the pick-up of wrecks and caches gave a reason to move across the map.
- **Boring:** the long waits. Units walked 3 steps per turn toward caches and wrecks with little happening.
- **Boring:** five hidden Blightlings never appeared.
- **Frustrating:** cards lost at end of turn (wreck harpoons, Ada's jab and aim). The player spent AP to draw them and then lost them.