<!-- player 4 | seed 221784324 | ok true | agent turns 52 | 111 s -->
## Result

- Rounds played: 14 of expedition 1 on Rustmoor. The expedition did not end.
- Tool calls used: about 76 of 80. I stopped because of the call budget, not because of the game.
- Ship phase: plating analysed, researched and fitted to Ada. Launched.
- Kills: 3 Blightlings (d, c, e). Cog extracted in round 9. The Brassback was never attacked and is still at 28/28 HP.
- Errors: no crash. Several rejected inputs gave clear messages.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`. Then a rejected repeat `fit plating 1`.
- Movement: `move`, `go` to a cache, `go` to a known hex, `flank`, `mine`, `search` (cache), `repair`, `extract`, `end_turn`.
- Cards: `play aim` (with and without a target), `play brace`, `play jab`, `attack`.
- Mutations: `mutate hide`, `claw`, `eye`, `regrow`, `plates`, `heart` choices.
- Illegal inputs: `repair` at full HP, `fit` twice, `play jab` with no jab card, `attack` with 1 AP left.
- Batches: several multi-action calls, including ones that stopped early.

## What worked

- `go` stops when an enemy comes into sight or wakes. The message names the enemy.
- `[wakes Brassback]` and `[wakes Blightling b]` warnings appear on the move options before you move.
- Hit chance text shows each modifier: flank, aim, distance, cover, mutation, brace.
- `flank` gave +10 on Brask's attack (round 3). The chain worked as described.
- `play aim` then `attack` gave 95% against an adjacent Blightling (round 4, Ada). The number matched the roll.
- `extract` on the landing zone removed Cog cleanly (round 9). The expedition kept going.
- Hand notes at end of turn named the cards that would be discarded.
- Mutation offers were clear. Each choice showed its effect.
- The turn order line showed which enemy acts next.

## Problems

1. **`play aim` with no target.** Round 1, Brask. The action is legal and costs 1 AP. The legal-actions text warned "aim ends with this turn". The turn did not end. The card stayed as status "aimed" and was wasted. The warning and the result do not match.
2. **Batch output shows successes inside an error block.** Ship call (first `analyse minerals...` batch): the successful steps were printed under `<error>`. Round 5, `attack 7; play jab 7`: the attack succeeded, the jab was rejected, and the same block showed both. A player can misread this as a failure.
3. **Jab discarded at turn end without a clear reason.** Round 4, Cog. The hand note said "jab needs an adjacent enemy". This was useful. But the card was lost in round 2 when the enemy was out of reach. The note could say which card is lost and why, per card.
4. **Brask became unstable with no kill.** Round 13: mutation 11 went to 12 with only the blight rising. The text now says "turns at 15". There is no estimate of when that happens. A line such as "turns in about N rounds" would help.
5. **Blight timing is short.** Blight reached 9/15 by round 14. Units with kills rise faster. Expedition length is limited by the blight counter. The state does not show when the apex hunt must finish.
6. **Apex moved away.** The Brassback went from 5 hexes (round 6) to 13+ hexes (round 13). The APEX SIGN is only a band. A squad that is damaged cannot reach it in time. This may be intended. The rule text does not say whether it roams toward or away from the squad over time.
7. **`repair` with a roaming apex in sight.** Round 6, Brask repaired while the Brassback was roaming 6+ hexes away. The rule says "awake enemy within 6 hexes". The roaming apex is not counted as awake. The state does not say this. Clarify in the text.
8. **Unclear rounds for the first hunt.** The expedition summary says "round 0" for landing and "round 1" for the first turn. A player may not know when the blight starts. The state shows "rounds_left: 19" in JSON only.
9. **Not tested:** wrecks (`salvage`), `harpoon`, `patch`, `surge`, `bore`, `climb`, `boiler`, Iron Reach, pilots (agna, corvin, sabeth), `buy` of other mechs, `piercer`. I did not reach these.

## Balance

- Blightlings hit 75% for 4 damage. Each one took 4 HP in one hit. Ada fell to 1/13 by round 6. Brask fell to 2/10 by round 5.
- Aim and lens-style bonuses give big gains. Aim plus adjacent gives 95%. Lens Eye (+10) was a strong mutation.
- Repair (+4 HP, 2 AP) and Thick Hide (+4 max HP) kept squad units alive. The HP economy looked tight.
- Cog's perk barrel (+1 range) was taken but I did not measure its value.
- The 3 start mechs felt similar. Bulwark (speed 3) was slow to reach the fight.
- Never used: surge and bore cards (no cache search gave them), harpoon, patch, the ship market after plating.

## Fun

- Interesting: waking a dormant Blightling by walking close (round 1). The warning and the stop made the choice clear.
- Interesting: flank plus attack from a second unit (round 3, Brask).
- Interesting: mutation offers gave real choices (Ada, rounds 8 and 9).
- Interesting: extracting early. It gave a clear choice about risk.
- Boring: long stretches of one-hit trades with low hit chance. Several rounds had one attack and then end turn.
- Boring: round 9 to 12 had little contact. The apex left and the squad had nothing to do.