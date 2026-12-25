<!-- player 2 | seed 492582559 | ok true | agent turns 54 | 115 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 12. The Brassback was destroyed and all 3 units extracted.
- Ship phase: I ran `analyse minerals; research plating; fit plating 1` and then launched.
- About 60 expedition actions were done, mostly moves, attacks, cards, cache searches, salvage and mutations.
- Rejected inputs: `move 5 5`, `research escape` with 0 minerals, `search` on a non-cache hex, `play harpoon 5` at distance 4, and `end_turn` stopped by an open turn.
- I did not start expedition 2.

## What I tried

- Ship: analyse, research, fit, and launch. The batch stopped at the first rejected action, as documented.
- Movement: `move`, `go` to a cache, `go` to a wreck, `climb` (not used), and `flank`.
- Caches: searched the surge cache (Ada) and the boiler cache (Cog). Used `play surge` for +2 AP.
- Wrecks: salvaged the harpoon wreck with Brask.
- Mining: `mine` on rocks by Ada, Cog and Brask.
- Cards: `play brace`, `play aim`, `play jab`, `play harpoon`, and `repair` (Brask, Ada).
- Combat: killed 2 Blightlings and the Brassback. Ada, Brask and Cog took turns attacking.
- Turn order: watched how enemies moved after each unit ended its turn.
- Extraction: extracted Brask, then Cog, then Ada, to reach VICTORY.

## What worked

- Batch actions stop at the right events, such as a waking enemy or a new sight.
- The `[wakes Blightling ...]` tag on moves gave a clear warning before a dormant enemy woke.
- `play surge` gave the expected +2 AP in the same turn.
- Error messages named the exact reason, such as "distance 4, harpoon range 3".
- The THREATS block showed hit chance and damage for each enemy before it acted.
- The RETURN hint gave the nearest landing hex and the extract order.
- The victory pay (3 minerals) and the unlock of Iron Reach were shown clearly.

## Problems

1. **Mutation text is confusing.** At level 1, the message says "its hits now ignore 1 carapace point". At level 2, it says "carapace 1: ignored since level 1". The bonus offer lists (hide, eye, heart) do not say which level gives the carapace effect. Brask's offer at level 3 also showed "carapace 1 ignored" again.
2. **Hand discard rule is hard to read.** `end_turn` text says "unplayed cards kept" in one state and "unplayed cards discarded" in another. The HAND NOTE explains the difference, but only after the card list. Cards were lost in round 4 (Ada) and round 5 (Ada) with no clear warning in the action line.
3. **Salvage removes the whole hand.** Brask's `salvage` discarded brace and aim, then gave two harpoons. The action text says "discard the hand", but it does not say the hand is lost for good. The text does not warn about the card loss in the action list before the salvage.
4. **Empty search text.** The search result says "+0 HP" when the unit is at full HP. The line is correct but adds no value.
5. **Apex hunting trigger unclear.** "The Brassback starts hunting" appeared in round 7 after Ada's kill. No rule in the state says what triggers this. It may be the second kill or the round count. The state should say the trigger.
6. **Boiler cost is hidden in the text.** The search text says "-2 speed at once". Cog moved from speed 4 to speed 2 and went last in the turn order from round 2 onward.
7. **Range 4 penalty is large.** The strider (Ada) at distance 4 had -30 to hit. The 55% chance was shown only in the attack line, not in the actions list before the move.

## Balance

- **Too strong:** Blightlings deal 4 damage with 75% to hit. Brask fell to 2 HP in round 6 from two hits. Lethal threats appeared often for 10 HP units.
- **Too weak:** the Brassback at 28 HP needed about 9 attacks from 3 units across rounds 8 to 11. Its carapace 1 reduced the attacks of units without a mutation.
- **Weak:** Cog's boiler gave +1 AP but cut speed to 2. Cog acted last every round after that.
- **Strong:** the surge item (2 AP in one turn) was the best action in this run. Brask's `harpoon` (1 AP, 4 damage, ignores carapace) was also strong.
- **Never used:** `flank` was used once and was useful. `climb` was never used. The `mutate` choices of `plates` and `regrow` were used. `repair` was used twice. The `escape` device and steam traps were never used.

## Fun

- Interesting: the apex fight in rounds 8 to 11 needed each unit to plan its AP. Brask harpoon plus attack, and Ada surge plus two attacks, were good choices.
- Interesting: the mutation bonus after a kill (Brask's Thick Hide, +4 HP) gave a real choice during a fight.
- Boring: round 2 and round 3 had many misses by Brask and Cog. Several turns ended with 1 to 3 AP lost because no card fit.
- Boring: the ship phase has no choice of planet with a clear reason. Rustmoor and Fume Fen are both easy and both pay 3 minerals.