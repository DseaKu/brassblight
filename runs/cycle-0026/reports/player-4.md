<!-- player 4 | seed 118735649 | ok true | agent turns 34 | 81 s -->
## Result

- The run ended in DEFEAT in round 13. Cog and Brask were destroyed. Ada turned into an enemy (Turned Ada [1]).
- The Brassback was never found or fought.
- Kills: 2 Blightlings (Blightling d and Blightling f), plus Blightling a, for a total of 3 kills. Minerals: 1.
- No tool errors. Illegal inputs (`move 5 5`, `attack 7` at range 5) were rejected with clear messages.
- I used about 42 of the 80 tool calls.

## What I tried

- Moved the squad east from the landing zone and scouted toward Blightlings d, a, and f.
- Tested the rejected inputs: a non-adjacent move, and an attack out of range.
- Tested `go` to a far hex, `go` to a wreck, `mine` on a rock, `flank`, and `end_turn`.
- Used Brace, Aim, Jab, Harpoon, and Salvage.
- Salvaged the harpoon wreck at (3, 3) with Brask.
- Used Ada's mutation offers (hide, claw, plates).
- Let a kill push Ada to mutation 15. This tested the turning rule.

## What worked

- The `[wakes Blightling ...]` warning on `move` and `go` is useful. It shows before the unit moves.
- The attack preview shows each modifier (cover, height, distance, aim, flank). This made the choices clear.
- `go` stops at each new enemy sighting. This is a safe way to scout.
- The THREATS block gave a correct prediction of each enemy's next attack in most rounds.
- SIGNS and FAR SIGN told me where hidden enemies were, without exact positions.
- The mutation offers appeared at the right levels (3, 6, 9).
- Aim plus attack gave a clear gain: 50% became 70% or 80%.
- The turn-end discard rule worked as written in most cases.

## Problems

1. **Kill rule is harsh and easy to miss.** Ada had mutation 13 after two kills. Her third kill (Blightling f, round 12) raised her to 15. She turned at the start of round 13. The game ended at once because she was the last unit. The rule text says this, but the state gives no early warning before the kill. Better: show "this kill turns the unit next turn" in the attack preview.
2. **Hand preview did not match the result.** In round 2, Ada's end-turn note said "unplayed cards discarded: jab, brace". The actual event said "keeps the unplayed hand". The rule explains why, but the preview and the result disagree.
3. **Harpoon wording is unclear.** The card text says "only from a wreck". It means "from the hex of the wreck", not "from an unsalvaged wreck". Brask could play harpoon only while standing on (3, 3). I did not see that in time. In round 3 I used a 2 AP attack when a 1 AP harpoon was available.
4. **Harpoon cards are lost at turn end.** Brask drew two harpoons in round 3 and discarded them at turn end. Harpoon needs the wreck hex, so the cards were wasted.
5. **Aim is listed with no target.** In round 2, `actions` listed `play aim` for Brask with the note "[no target in range now: aim ends with this turn]". This is a wasteful option.
6. **No healing except Patch.** Cog and Brask took damage and had no way to recover. The only heal is Patch, from a wreck at (-8, 7). Cog (6 HP) and Brask (6 HP) died in rounds 5 and 6.
7. **Apex sign is hard to use.** The sign changed between "10-12" and "13+" as the nearest unit changed. The Brassback was never reached, so I cannot judge its hunt.
8. **Drawn cards and reshuffle.** Brask's draw pile reached 0 in round 4, and the shuffle happened in the next round. The timing is correct, but the state does not show when the shuffle happens.

## Balance

- **Blightlings are too strong for three squad units.** Each Blightling has 12 HP and 4 damage. Flanked, they hit at 85%. Each one took 2 to 3 squad hits to kill.
- **Squad hits are weak on height and range.** Ada at range 4 hit at 30% against a unit on a ridge. The distance penalty is -10 per hex.
- **Aim is good value.** It adds 20% for 1 AP. Aim plus a 2 AP attack was my best action each round.
- **Jab is weak.** 1 damage for 1 AP. It only helped to finish a 1 HP unit.
- **Harpoon is strong.** 4 damage, 75% base, 1 AP. It is better than a 2 AP attack. It was never used by choice, only after I made the error above.
- **Brace is hard to use well.** It lowers enemy hits by 20%. It was useful once, but the card is discarded at turn end if I do not use it.
- **Regrowth and Steam Heart were not tested.** I did not choose them.
- **Mutation pace.** Kills raise mutation by 2 each. With blight at 1 to 2 in early rounds, a single squad unit can reach the turn limit by round 12 or 13 after three kills.

## Fun

- **Interesting:** the choice between killing a Blightling for mutation and the risk of turning. Ada's kills gave strength, then doomed her.
- **Interesting:** the flank and aim choices. Moving one unit next to an enemy gave +10%, and aim then gave +20%.
- **Interesting:** the Salvage choice. Taking two harpoons on Brask felt rewarding.
- **Boring:** the middle rounds (4 to 6). Each unit mostly attacked the same target at 40 to 50%. I had little choice.
- **Frustrating:** the first losses came fast. Cog went from full HP to 0 in three rounds, and no unit could heal.
- **Frustrating:** the Brassback never came into view. The whole run was against the small enemies.