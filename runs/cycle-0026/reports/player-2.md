<!-- player 2 | seed 809864153 | ok true | agent turns 43 | 119 s -->
## Result

- Outcome: VICTORY in round 13. The Brassback died, and Ada extracted. Minerals carried home: 1.
- Rounds played: 13. Kills: 2 (Blightling a in round 5, the Brassback in round 13).
- Squad losses: Cog destroyed in round 7 (Brassback hit, 0/14 HP). Brask destroyed in round 7 (Blightling f hit, 0/10 HP).
- Actions: about 45 game actions. About 50 tool calls in total.
- Errors: one rejected action, `salvage` on a hex with no wreck. The text explained the rejection clearly.

## What I tried

- Scouting with `go` toward wrecks (-2, 5) and (5, 1), and the batch stop on enemy sight.
- `mine` on a rock (0, 3), which gave +1 mineral.
- `attack` at range 4 from a plain hex, with the hit chance shown first.
- `play aim` followed by `attack`, `play aim` followed by `jab`, and `play brace` followed by `attack`.
- `play harpoon` twice on the Brassback from a salvaged wreck.
- `play patch` on the unit itself, and `salvage` on two wrecks.
- Mutation choices: eye, hide, plates, regrow.
- Attack, jab, and `attack` followed by `play jab` in one batch.
- `move` into a dormant enemy's range, to see the wake warning.
- `move` onto a landing-zone hex, followed by `extract`, to win.
- `end_turn` with AP left, to see the card discard.
- An invalid `salvage` action, away from a wreck.

## What worked

- The action list shows the hit chance, the cover and height modifiers, and the flank bonus. The numbers matched the results in every attack I made.
- The THREATS line predicted each enemy attack correctly. Examples: "Brassback will attack Cog: 50% to hit, 6 damage" (round 6), and "Blightling f will attack Brask: 55%, 4 damage" (round 6).
- `go` stops when an enemy comes into sight. The `[wakes Blightling a]` tag warned before each move into a dormant enemy's range.
- The BLIGHT WARNING line and the RETURN line told me exactly when Ada would turn and how to reach the landing zone. The final `move -1 2; extract` won the run.
- Mutation offers appeared at the right moments, and `mutate <key>` worked at 0 AP.
- Patch on Brask (round 6) healed from 2 to 6 HP as described.
- Regrowth healed Brask by +1 at the start of its turn (round 7), as described.
- Salvage text warns that the hand is discarded. The preview lists the new cards before you confirm.

## Problems

1. **Hunting enemy did not move, with no event.** In round 2, Blightling a was hunting. The THREATS line said "walks toward the nearest squad unit". Its enemy turn logged no move, and it stayed at (-4, 8). It moved in round 3. A move with no log line is hard to follow.
2. **Hand discard is harsh.** Ada's `aim` and `brace` were lost on several turns (round 4: "Ada discards the unplayed hand: brace"; round 7: "Ada discards the unplayed hand: brace"). Each time an enemy was within 6 hexes. The rule text explains it, but the cards are lost before the unit can use them.
3. **Salvage discards the whole hand.** In round 2, Brask lost two `brace` cards when it salvaged. The text shows this in the action preview, but a player may not expect it.
4. **Brassback fight is slow.** Ada needed rounds 6 to 13 to kill the Brassback alone. The carapace and the 3 damage per hit made each round a small step. Nothing on the screen shows the expected number of turns to win.
5. **Kill timing trap.** After the final kill, Ada's mutation was 14. The BLIGHT WARNING said she would turn in round 14. That was useful, but I only escaped because the landing zone was one hex away. The win depended on luck in position.
6. **Hidden threat before the Brassback starts hunting.** Cog moved to (-2, 5) to salvage. That was within 4 hexes of the Brassback. The hunt started at once and Cog had no way to escape. The state did not warn that the move would start the hunt. The `[wakes ...]` tag only covers Blightlings.
7. **Pending offers on other units.** Brask and Cog kept pending mutation offers while not active. The state shows them, but the player cannot choose them until each unit's turn. This is correct, but it is easy to miss.

## Balance

- **Too strong:** The Brassback. It hit for 6 on 10–14 HP units. It killed Cog at 6 HP in one hit. A 1-hex fight with it removed one squad unit per turn.
- **Too strong:** Blightling f. It hit for 4 on three turns in a row against Brask. Its hit chance was 75% without brace.
- **Strong:** Aim (+20) and Lens Eye (+10). Aim plus attack reached 95% hit chance and was used almost every turn.
- **Strong:** Brace (-20) cut enemy hits to 30–55%. It saved Cog once in round 7 (30%, but the hit still landed).
- **Weak:** The harpoon from wrecks. At distance 2 with cover, it hit 40%. One of two shots missed in round 6.
- **Weak:** Jab (1 damage). It only mattered as the final point of damage on the Brassback in round 13.
- **Never used:** Mutation bonuses plates and hide were taken only once each. Steam Heart and the Regrowth route were not tested in depth.

## Fun

- **Interesting:** The round 13 finish. Ada had 2 AP and the Brassback had 1 HP. I killed it with a jab and stepped onto the landing zone for the extraction. The choice was tense and the timing mattered.
- **Interesting:** The round 5 salvage. The Brassback began hunting while I salvaged. I had to choose between the harpoon and a retreat.
- **Interesting:** Turn-by-turn sign tracking. The SIGNS and APEX lines made the fog feel real.
- **Boring:** Long solo rounds 8 to 12. Ada alone attacked the Brassback each turn and the rounds looked the same.
- **Boring:** Blightling a and f fought at range 1 for many turns. Both sides traded small hits with little choice.