<!-- player 1 | seed 400264506 | ok true | agent turns 38 | 87 s -->
## Result
- Expedition 1 on Rustmoor ran 10 rounds. Ada extracted at the landing zone in round 10. Cog died in round 10 and Brask in round 5. The Brassback was never damaged past 1 HP, so the result was a RETREAT, with materials carried home (minerals 7, bio 3).
- Expedition 2 was not played. I ran one ship batch after the retreat.
- About 50 of 80 tool calls used. No tool errors from the game beyond expected rejections of illegal inputs.
- Kills: Blightling d and Blightling a (Ada and Cog). Pods absorbed: 1 (Cog). Cache searched: 1 (Cog, perk barrel).

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch`. Later `analyse bio; research lens; fit lens 1; hire sabeth 2`.
- Illegal inputs: `move 9 9` (rejected, off map, and the batch stopped correctly).
- Movement: `go` to caches, wrecks and pods; `move` into scrub for cover; `climb` was offered but not used.
- Mining rocks with 1 AP for minerals (4 times).
- Cards: `play brace; end_turn`, `play aim; play jab 7`, `play aim; attack 7`, `attack 7; play jab 7`, `salvage; attack 9`.
- Pod absorb (`move -4 6; absorb`) and the mutation offer (`mutate hide`, `mutate plates`, `mutate regrow`, `mutate heart` rejected while it was not that unit's turn).
- Cache search, and extraction with `extract`.

## What worked
- Hit chances in the text were correct and showed each modifier: "70% to hit (base 75, cover -25, aim +20)".
- Threat lines were accurate. For example, "Blightling d will move to (-2,-2), then attack Ada: 50%" came true, and the next turn's hit matched.
- The `[wakes Blightling b]` warning on a move was useful.
- Batches stopped at the right moments (new enemy in sight, a unit's turn ending, an invalid action).
- The hand note on `end_turn` ("these cards would be discarded: jab, aim") gave a clear warning.
- Ship phase: cost lines, locked reasons, and the stock after each action were clear. `hire sabeth` replaced a recruit and kept the mech as described.
- Mining gave a fast mineral economy (each mine is 1 AP for +1 mineral).

## Problems
1. **Route planner stops at ridges without going around.** `go 0 -5` from (0,-2) stopped with "(1,-3) is a ridge: climb onto it (2 AP)", even though a plain path existed. Players will expect `go` to path around.
2. **"flank +10" is never explained.** It appears in hit chances ("85% to hit (base 75, flank +10)") but no rule text says what flank is. Cog and Brask took hits at 85% from this.
3. **Mutation level text is unclear.** The level-up message says "(each mutation level, with any bonus: its hits now ignore 1 carapace point of the apex)". Later the attack line says "carapace 1 ignored: Cog has mutation level 3". The rule is not stated clearly anywhere.
4. **Mutation levels are resolved late.** Cog absorbed a pod in round 4 (mutation 3, level 1 offer). The level-2 offer appeared in round 8. The counter now shows "BLIGHT 3/15" and the pod's +3, which is hard to follow. The bonus choice is also only possible in the unit's own turn, so a level-up mid-enemy-turn waits.
5. **Ada's draw pile sat at 0 with 6 discards** in round 5 with an empty hand. The reshuffle only happened at the start of round 6. Nothing in the state said a reshuffle was pending.
6. **Dormant enemies appear in the turn order** as acting units ("Blightling b [5] ... dormant, does nothing on its turn"). It is clear once read, but it adds noise.
7. **The batch stops before `extract`** when a new enemy comes into sight during a move. This is correct behaviour, but I had to send `extract` in a separate call.
8. **Materials after RETREAT.** The retreat text said "Materials carried home: minerals 7, bio material 3". Pay was "nothing". It is clear, but the summary calls a retreat with an extract a "RETREAT (not a win)", which is easy to misread as a loss.

## Balance
- **Blightlings too strong for 10 HP mechs.** Two Blightlings hitting Brask (10 HP, bulwark) took it from 10 to 0 in two turns (round 4 and round 5, 4 damage each, 85% with flank). Brask had no real way to fight back: 3 dmg per attack at 75% against 12 HP means about 4 attacks per kill.
- **Jab is weak.** 1 damage for 1 AP. In my fights, jab was used only to finish an enemy or fill spare AP.
- **Apex too strong at this stage.** Brassback did 5 to 6 damage per hit, and it hunted the squad from round 5 onward. It never took damage in this run, so I cannot judge its HP.
- **Mining is strong.** At 1 AP for +1 mineral, the stock grew fast without fighting.
- **Pods/mutation.** An absorb gave +3 mutation and +1 bio at once. With blight rising by round 6, the mutation track was close to the level that makes a unit an enemy. It was worth it in this run, but it felt like a free bonus.
- **Never used:** escape (not researched), springs, piston, piercer, seismograph, and the Rampart / Ripper mechs and the Agna / Corvin pilots (not bought).

## Fun
- **Fun:** Ada's aim-plus-attack turns (95% to hit, 3 damage) and the one-AP mine choices. Cog's last stand, with the apex and two Blightlings converging, felt tense.
- **Fun:** the pod absorb as a risk/reward choice (power now, time later).
- **Boring:** long stretches of approaching a single enemy, with few cards in hand and 1-damage jabs. Rounds 1–3 were mostly walking and mining.
- **Confusing:** the squad split up. Brask ran ahead alone to a wreck and was caught by two Blightlings with no support. The pieces were there, but I could not tell the flank rule from the state text.