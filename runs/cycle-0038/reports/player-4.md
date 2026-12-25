<!-- player 4 | seed 669152375 | ok true | agent turns 42 | 93 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 11. The Brassback was destroyed in round 10.
- All 3 units extracted. Materials carried home: 2 apex parts and 4 minerals. The pay added 3 minerals. Iron Reach opened.
- About 63 tool calls used. No tool errors from the game. Two rejected batch actions were correct behavior (see below).
- Not tested: escape, springs, leap, trap, Sabeth repair, Iron Reach, Fume Fen, pilot hires, and the 6 hidden Blightlings (never engaged).

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Worked.
- Moved all 3 units with `go` toward caches and wreck hexes.
- Searched 3 caches: boiler (Ada), surge x3 (Cog), barrel (Brask).
- Salvaged the wreck at (4, 3) with Brask.
- Mined 2 rocks (Cog at (-2, 4), Ada at (-1, -4)).
- Attacked the Brassback with `play aim; attack 10` (Ada and Cog), `attack 10` (Cog), `play jab 10`, and `play harpoon 10` (Brask).
- Used `play surge; attack 10` (Cog, round 8).
- Chose mutations: eye (Cog, Ada, Brask), hide (Brask, Ada).
- Extracted Cog early at 4 HP (round 9). Extracted Brask and Ada after the kill.
- Illegal inputs: `move 9 9` (off map), `play aim` with no enemy in sight, `search` on a non-cache hex, and a `go` that stopped next to a dormant enemy.

## What worked

- The batch rules worked well. Batches stopped at the right points (turn end, new enemy in sight, mutation level change).
- Rejection messages were clear. Example: `'search' is not a legal action now: Ada at (1, -4) is not on a supply cache`.
- The `HAND NOTE` and `NOTE: 1 AP left; an attack costs 2` lines helped plan each turn.
- The attack preview (hit chance, carapace, mutation bonus) was exact. Example: round 8, Cog `attack 10` showed 85%, "HIT for 3 damage". The result matched.
- Extract on the landing zone with 1 HP worked. Victory triggered correctly after the last extract.
- The kill gave the expected bonus: Brask +2 mutation.

## Problems

1. **APEX SIGN vs. sight.** Round 5, after Ada moved to (-1, 0): the line said "the Brassback is to the SW of Cog [3], 1-3 hexes away". The apex was not in the list of enemies in sight and not on the map. It came back into sight in round 6 at (-2, 2). The state does not explain why it was hidden. Please clarify vision or the sign text.
2. **`play aim` is listed as legal with no target.** Round 2, Cog: the actions list showed `play aim ... [no target in range now: aim ends with this turn]`. The card can be played and then wasted. Round 3 and later: the list showed `play aim` with no note at all. Round 5, Ada: the action was listed as legal, but the act call returned "aim needs an enemy in sight". The list and the rule disagree.
3. **Hand discard warnings differ.** Round 5: Cog's `end_turn` discarded jab and aim because the apex was in sight. Earlier turns with no enemy in sight kept the same cards. The HAND NOTE explained it, which is good. But the rule is not in the header text itself.
4. **`go` to a wreck ends the turn.** Round 3, Brask: `go 4 3; salvage` ran `go`, used all AP on the walk, and then stopped the batch. The `salvage` was not run. This is correct per the rules, but a player may expect salvage to fit the same turn.
5. **Mutation offers differ by level.** Ada at level 1 was offered hide, eye, heart. At level 2 it was offered hide, claw, plates. Brask at level 2 was offered hide, heart, regrow. The rule that sets the offer is not shown.
6. **Ship state after mutation.** Ada gained Thick Hide (+4 max HP) in the expedition. After the victory, the roster showed Ada at max HP 13 (only plating). This matches the docs ("mutation does not go to the next expedition"), but the value is easy to misread.
7. **Brask's card hand.** Round 7, the hand was empty after a turn, but the draw pile still showed 4. Round 9 showed `draw 0, discard 8`. The reshuffle timing is not shown in the state line.
8. **Surge text.** The state says `surge (1 AP): this unit gets 2 AP`. The net gain is +1 AP because the surge itself costs 1 AP. Round 8: AP went 1 → 0 after surge and attack. The wording should say the net gain.

## Balance

- **Brassback (too strong for 10 to 13 HP units).** It hit 4 times in 4 attacks in rounds 7 to 10. Damage taken: Cog 6, Ada 12 (Ada reached 1 HP in round 10). Its 6 damage at 75% can kill a unit in two hits.
- **Carapace 1.** Aim plus attack (Ada) did 2 damage before mutation level 1. Mutation level 1 removed the carapace. The mutation is therefore the main damage source. Lens or piercer would help earlier.
- **Surge.** Strong. It gave 3 damage with 1 extra action when the attack was needed.
- **Harpoon (Brask).** 4 damage that ignores the carapace. It was the finishing hit.
- **Jab.** Weak against the apex: 1 damage, minimum rule. Jab was useful only when AP was left over.
- **Caches.** Each cache gave an item or a perk. The boiler gave +1 AP and -2 speed. The speed loss is large: Ada went from speed 5 to 3.
- **Victory pay.** 3 minerals and 2 apex parts. This was enough to unlock Iron Reach but not enough for a new mech plus a pilot.
- **Never used:** escape, springs, trap, leap, Sabeth.

## Fun

- **Interesting:** the apex fight took 5 rounds. Units had to kite and hit in turns. Cog's 4 HP forced an early extract, which created a real choice.
- **Interesting:** the last round came down to 2 HP left on the apex. Ada's three attacks and Brask's harpoon finished it.
- **Boring:** rounds 1 to 4 were walking to caches and walls of fog. Six enemies were never seen. No Blightling woke except one, and it did nothing.
- **Unclear:** the APEX SIGN and fog (problem 1). It made the apex feel like it cheated the range rule.