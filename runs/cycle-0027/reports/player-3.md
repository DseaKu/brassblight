<!-- player 3 | seed 66272428 | ok true | agent turns 17 | 50 s -->
## Result

- Rounds played: 4. Outcome: RETREAT. Brask extracted in round 3. Ada and Cog were destroyed. The Brassback was alive (26/26 HP, or 25/26 after one hit).
- Actions done: about 20 successful actions (moves, go, mine, play aim, play brace, attack, jab test, extract). Two rejected inputs: `attack 2` with no enemy in sight, and `move -2 -3` from a hex 2 steps away.
- Errors: none from the game. The run ended by game rules.
- Tool calls used: about 27 of 80.

## What I tried

- Round 1: Ada moved 3 hexes toward the wreck at (-1, -6). Cog moved toward the patch wreck at (-5, 6). Brask played brace and ended its turn.
- Round 2: Ada mined the rock at (-1, -2) and moved to (-1, -4). The Brassback started hunting. Cog moved to (-1, 1).
- Round 3: Ada played aim, then attacked Blightling c (3 damage, 95% to hit). Blightling c and the Brassback both attacked Ada. Ada was destroyed. Brask walked to the landing zone and extracted.
- Round 4: Cog moved next to the Brassback and attacked it (1 damage). Blightling c and the Brassback attacked Cog. Cog was destroyed. The run ended.

## What worked

- The THREATS line showed the exact hit chance and damage before each enemy turn. Its values matched the results (for example 95% for 6 damage on Ada).
- The hit chance text for attacks showed each modifier (aim, height, carapace). The carapace line "1 damage (carapace -2)" was clear.
- The mining action gave 1 mineral and turned the rock into scrub, as the text said.
- Extract on the landing zone worked. It removed Brask from the map.
- Card discard text was clear at end of turn ("unplayed cards discarded: aim, aim").
- The "go" command walked the correct path and stopped when out of AP.

## Problems

1. **Hunt start is not clear before a move.** In round 2, Ada moved toward a wreck. The APEX sign changed from "4-6 hexes" to "1-3 hexes". The Brassback was not in sight, because rock blocked the line of sight. The player cannot see the danger before the hunt starts. The `go` command kept walking after "The Brassback starts hunting." It did not stop.
2. **Hidden Brassback position.** The APEX SIGN gives a band only. It never shows where the Brassback stands on the map. A player can end a move next to it without knowing it.
3. **The rules say a squad unit can be destroyed in one enemy turn with no warning.** Ada had 10 HP. The Blightling hit for 4 at 85%. The Brassback hit for 6 at 95%. Both attacks came in one round. Ada had no AP left to move away after her attack.
4. **Height and flank values are high.** The Brassback stood on a ridge. This gave +15 height, and the squad was flanked. The result was 95% to hit. The rule text explains this, but the player has little time to react.
5. **Hand discard during combat.** Ada's second aim card was discarded at the end of round 3. The reason was an enemy in sight within 6 hexes. The end_turn text said "unplayed cards kept" in a different state. The two messages are close, which can confuse a player.
6. **Repair never became legal.** Repair needs no awake enemy within 6 hexes. Every squad unit had enemies near it after round 2. The HP never recovered.
7. **Turn stays open at 0 AP.** After Cog used all its AP in the `go` command, the state still showed "active" with only end_turn. The event log said the turn ended only on the next action. This is minor but unclear.

## Balance

- **Too strong:** the Brassback. It hits for 6. It has 26 HP. The carapace reduces a squad hit to 1 damage at mutation 0. A squad needs kills before it can damage the Brassback well. In round 2 the squad had 0 kills.
- **Too strong:** the Blightlings. Blightling c hit for 4 at 85% with flank.
- **Too weak:** the squad. A 10 HP unit dies in two enemy hits. Repair is blocked near enemies.
- **Never used:** the wreck cards (harpoon and patch). No squad unit reached a wreck. Mutation bonuses were never reached (no kills).
- **Never used:** Steam Heart, Thick Hide, and all mutation offers.

## Fun

- **Interesting:** the first contact with the Brassback. The APEX sign moved from 4-6 to 1-3 hexes. Then the Brassback appeared next to the squad. This built real tension.
- **Interesting:** the THREATS line. It made the danger clear before each enemy turn.
- **Boring:** round 3 and round 4. The squad had no safe move. Each unit could only walk toward the enemy or away from it.
- **Boring:** the landing zone was far from the wrecks. The first ten rounds of moves were only walking.