<!-- player 2 | seed 893920028 | ok true | agent turns 54 | 142 s -->
## Result

- The run ended on round 17 with RETREAT. Three units extracted with 2 of 3 required kills.
- Ada, Cog and Brask all extracted. Minerals carried home: 1.
- About 70 tool calls were used. No errors from the game itself. Rejected inputs gave clear messages.
- Four Blightlings were never seen. They stayed hidden for the whole run.

## What I tried

- Scouted south with Ada (`go 0 5`) and Cog (`go 1 4`). Cog stopped when Blightling f came into sight.
- Used Ada's aim card before attacks. Used Cog's and Brask's brace cards.
- Killed Blightling f (12 HP) in round 4. Used Ada attack and jab, then Cog jab. Brask flanked it first.
- Killed Blightling b (12 HP) in round 9. Used attacks at 85% with flank, then Cog jab for the last 1 HP.
- Tested `mine` on a rock (Brask, round 4). It gave +1 mineral.
- Tested `climb` onto a ridge (Brask, round 12). Tested `flank` twice.
- Tested `go` to known and unknown hexes. Tested `move` into rock (rejected). Tested `extract` off the landing zone (rejected).
- Extracted Ada in round 11, Cog in round 16, and Brask in round 17.

## What worked

- The hit chance text shows each modifier. Example: round 3, Ada hit 95% (base 75, flank +10, distance -10, aim +20).
- The `flank` option lists the unit that makes the flank. It also shows the flank bonus.
- The `[wakes Blightling ...]` tag appears in the action list before a wake. This helped me plan.
- `go` stops when an enemy comes into sight. This worked well for scouting.
- The THREATS line gave the enemy's next target and hit chance each turn.
- The HAND NOTE warned about card discards at the end of a turn.
- The rejection of `extract` off L named the nearest landing hex and its distance.
- The `climb` and `mine` actions worked as the text described.

## Problems

1. **Enemy speed text conflicts with the rules.** UNITS shows "speed 5" for Blightling b and "speed 2" for Blightling f. The RULES say an enemy moves up to 3 hexes per turn. In round 7, b moved 3 hexes. In round 2, f moved 3 hexes. The speed value does not match the movement.
2. **Aim card wasted with no target.** Round 2: Ada played aim with no enemy in range. The card went to discard. The warning "aim ends with this turn" appeared, but the game still allowed it.
3. **FAR SIGN direction changes with the nearest unit.** Round 10: "Brask senses a trace to the W". Round 12: "Cog senses a trace to the NW". Round 13: "Brask ... W" again. The text does not say which unit is nearest. The player cannot easily track the four hidden enemies.
4. **Hidden enemies are hard to find.** After round 9 the squad never saw the last four Blightlings. Signs were vague (bands of 7 to 9 hexes). Three units with speed 3 to 5 could not sweep the map in time.
5. **Blight timer is tight.** The blight reached 12 in round 15. Units then lost 1 HP per turn. Our units needed 3 to 4 turns to return to L. The limit of 14 rounds leaves little time to search.
6. **Hand cards are lost in some turns.** Jab cards are useless without an adjacent enemy. They were discarded at turn end (round 3, Brask and round 8, Ada). The text warns about this, but the card design makes jab weak at range.
7. **No healing.** Ada took 6 damage in rounds 3 and 8. She stayed at 4 HP for the rest of the run. Nothing restores HP except the rules of the blight.

## Balance

- **Too strong:** Aim (+20) plus flank (+10) made most attacks 85% to 95% hit. Kills were fast when the squad stayed together.
- **Too weak:** Jab does 1 damage. It needs an adjacent enemy and costs 1 AP. Its value was low. Brask used jab once and Cog used it twice.
- **Enemy hit chance:** Blightling f hit Ada at 75% in round 3. Enemies hit hard with no counter except brace, which only gives -20.
- **Never used:** Climb (ridge) was used once for vision only. Mining was used twice for +1 mineral each. Minerals had no effect on the fight.

## Fun

- **Interesting:** Round 3 to 4 focus-fire on Blightling f. Ada, Cog, and Brask all attacked. The flank bonus made each hit count. It felt like a real tactic.
- **Interesting:** Round 7 to 9 fight with Blightling b. It woke up near Ada at 7 HP. The group had to decide who to expose.
- **Boring:** Rounds 10 to 16 were mostly walking. Units scouted empty hexes and found nothing. The blight timer made the search feel rushed.
- **Boring:** Once two kills were done, the last kill was hard to reach. The game gave no clear hint where the remaining four were.