<!-- player 4 | seed 720708183 | ok true | agent turns 25 | 71 s -->
## Result

- The run ended in RETREAT in round 7. Brask, Cog and Ada extracted. The Brassback stayed alive.
- I used 27 of 80 tool calls. No tool error came from the game engine.
- Units: 3 squad units at start. None were lost. No Blightling was seen or killed.
- Final state: 0 kills, 0 minerals, mutation 1 (Ada) and 0 (Brask, Cog).

## What I tried

- Round 1: Ada moved 3 hexes west with `go -5 -1`. Cog ended its turn. Brask moved 3 hexes SE with `go 2 5`.
- Round 2: Ada moved to the patch wreck at (-5,-1). Cog moved 3 hexes SE toward the harpoon wreck. The Brassback started hunting. Brask ended its turn.
- Round 3: Ada salvaged the patch wreck. Cog retreated toward the landing zone. The Brassback came into sight at (0,5). Brask retreated.
- Round 4: Brask used `flank 1 2` next to the Brassback. The flank worked. Then `play jab 10` failed because Brask had no jab card. Brask retreated.
- Round 5: Cog played `brace` and then `play jab 10`. Brask was hit to 4 HP. Brask extracted from (2,0).
- Round 6: Ada played `aim`, then `attack 10` at distance 4. The hit did 1 damage. Cog extracted from (0,1).
- Round 7: Ada moved to (0,-1) and extracted. The run ended in RETREAT.
- Illegal inputs tested: `play aim` with no enemy in sight (rejected). `go` onto an occupied hex (rejected). `play jab` with no jab in hand (rejected). `salvage` was not tested while the unit had AP left.
- Not tested: `repair`, `harpoon`, `mine`, `climb`, the mutation offers, and the two harpoon wrecks at (2,5) and (6,-8).

## What worked

- The THREATS line gave the hit chance and damage for each enemy. Brace (-20) showed in the hit chance (75% to 55%).
- The flank bonus (+10) and the distance penalty (-10 per hex) appeared in the hit chance text.
- Extraction worked as stated. Extracting one unit did not end the run. The run ended only when no squad unit was left on the map.
- Hand discard rules matched the HAND NOTE. Unplayed cards were discarded when an awake enemy was within 6 hexes.
- The wreck salvage text showed which cards were discarded and which were gained.
- The `go` command walked up to the AP limit and stopped with a clear reason.

## Problems

1. **Apex movement is hidden.** Round 2 to 3: the Brassback moved while out of sight. The events did not log it. The player only learns its position when it comes into sight. The SIGNS line gave only a band (for example "1-3 hexes"). It was hard to plan a safe route.
2. **Hunt trigger is easy to hit by accident.** Cog moved toward a harpoon wreck with `go 2 5`. The route passed within 4 hexes of the Brassback. The event "The Brassback starts hunting." came only after the move. The route did not warn about the trigger range.
3. **Apex can block the landing zone.** From round 4 the Brassback stood on landing hexes (0,2) and (1,1). The extract rule needs the unit on an L hex. The state gave no warning about blocked L hexes.
4. **Flank moves a unit off the landing zone.** Brask used `flank 1 2` from (2,0) and ended at (1,2). That hex was next to the Brassback. The action text did not warn that the unit was now in danger.
5. **Turn-end text is unclear for Ada.** In round 5, Ada's text said "2 AP unused, lost" after a short move. The hand was then discarded. The rule about keeping cards is spread over several lines. It is easy to miss.
6. **Blight warnings were not shown.** Blight rose from 0 to 2 by round 7. No BLIGHT WARNING line appeared. The rule was not tested against a real turn-out.
7. **Patch cards were unused.** Ada salvaged two patch cards in round 3. Nothing needed healing. The discard at turn end removed them without any use.

## Balance

- **Too strong:** The Brassback at mutation 0. It does 6 damage at 75% to hit. It killed 10 HP in two hits. A squad at mutation 0 cannot damage it. Each attack does 1 damage after carapace. Round 5 Brask fell to 4 HP in one hit.
- **Too weak:** Squad damage against the Brassback. Even with aim, flank and brace, one hit did 1 damage. The 26 HP boss needs many turns of hits. The blight clock runs out first.
- **Never used:** The Blightlings. I never found one. Scouting covered about 7 hexes in 3 rounds. The mutation path (kills) was closed to me.
- **Never used:** Harpoon cards. No wreck was reached. Harpoon ignores carapace, so it may be the only real damage source.

## Fun

- Round 2 to 5 was tense. The Brassback sat next to the landing zone. Each choice (retreat, brace, flank) had a visible hit chance.
- The brace card changed the outcome clearly. The hit chance went from 75% to 55%. Cog then survived to extract.
- Extracting a hurt unit from the landing zone while the boss stood next to it felt like a real choice.
- Round 1 and round 2 were slow. Walking three hexes per turn with no enemy in sight gave little to decide.