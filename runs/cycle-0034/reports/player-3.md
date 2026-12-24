<!-- player 3 | seed 567348576 | ok true | agent turns 43 | 105 s -->
## Result

- Rounds played: 10 on expedition 1 (Rustmoor). Ended as RETREAT: all 3 units extracted, apex alive.
- Ship: 1 analysis, 1 research, 1 fit, then a second fit and one rejected hire. Expedition 2 was not started.
- Actions: about 50 game actions and about 65 tool calls.
- Errors: none caused by the game. All rejected inputs gave clear messages.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`, then a bad unit id (`fit plating 9`).
- Movement: `go` to wrecks and caches, `move`, `climb`, `mine`, `flank` (listed only).
- Cards: `play jab`, `play brace`, `play aim`, `play bore` (listed), `play surge` (not seen).
- Combat: `attack`, `play jab`, and kills on a Blightling with 2–3 units.
- Mutation offers: `mutate claw`, `plates`, `hide`, `eye`, `regrow`, `heart` (listed).
- Cache: `search` (bore cards), `repair` (+4 HP).
- Illegal inputs: wrong unit target, `mutate` for the wrong unit, a climb inside a batch.
- Extraction: `extract; extract; extract` in one call.

## What worked

- Batch stops and rejection texts were clear. Example: "'mutate plates' is not a legal action now: Ada has no bonus to choose now".
- Hit chance breakdown was clear. Example: "attack 7 … 95% to hit (base 75, flank +10, height +15)". Distance penalty showed as "distance -30".
- The `play aim` and `play jab` options showed the AP cost after the card.
- Kill and mutation messages were clear. Example: "Cog gets +2 mutation for the kill".
- Ship roster and RETREAT summary matched the rules. Mutation and Thick Hide were lost at extraction, as the text says.
- The apex sign text ("the Brassback is to the E of Ada [1], 4-6 hexes away") helped planning.

## Problems

1. **Brask deck looks stuck.** From round 5 to round 9, Brask showed "draw pile 0, discard 4" and hand "jab, jab". No reshuffle message appeared. Cog did show "shuffles 5 discarded cards". Brask kept only 2 cards for several rounds.
2. **Hand loss on search is unclear.** Round 7: "Cog discards jab, brace (hand limit 2)". The search text said "the old hand stays". The discard came silently at turn start. The rule (keep the first 2, new cards first) is only in the search tooltip.
3. **Mutation source is not shown.** Ada and Brask went from 0 to 3 mutation with no kills. Cog went from 2 (kill) to 6 without a kill. The state does not explain what adds mutation per round.
4. **Blight counter.** "BLIGHT 5/15" rises each round. The state does not say when a unit turns into an enemy, or how fast that happens per round.
5. **Cache text.** The CACHES line says "2 bore cards" after the cache is searched. It says "searched" only later. Minor.
6. **Apex hunting rule.** The apex only roams. It did not hunt Ada at distance 5. The rule ("starts to hunt within 4 hexes") is in the THREATS line, but I did not test an engagement.
7. **Ridge misread.** `move -2 5` failed because (-2,5) is a ridge. The error said to use `climb`. This is clear, but the map glyph for ridge is easy to misread.

## Balance

- **Blightling (12 HP, 4 damage):** took 4 attacks by 3 units over 2 rounds. Hit chance 75% on plain. It hit Cog once for 4.
- **Brassback (28 HP, carapace 1):** never attacked. It roamed 1 hex per turn. I did not reach a fight.
- **Aim (+20):** strong. Cog went from 75% to 95% with aim plus flank.
- **Brask on ridge (height +15):** strong. Hit chance 95%.
- **Repair (2 AP, +4 HP):** useful when no enemy was in sight.
- **Bore card (from cache):** never played. The apex was never in attack range with 2 AP.
- **Lens upgrade and bio:** not used. The ship had 3 bio after the run, but the research did not matter in this run.

## Fun

- Interesting: the focus kill on the Blightling across rounds 3–5. It needed flank, height and aim to finish safely.
- Interesting: the ridge tile. Brask on ridge hit at 95%.
- Slow: rounds 6–9 had no enemy contact. Units walked to a meeting point, with little to decide.
- Slow: the apex roamed slowly toward the squad. Without a fight, the run felt like waiting. The 3-unit kill plan was never tested.
- Good tension: Cog at 6/10 HP after the Blightling hit. The repair choice felt real.