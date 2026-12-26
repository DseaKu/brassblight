<!-- player 1 | seed 266646747 | ok true | agent turns 42 | 95 s -->
## Result
- Expedition 1 on Rustmoor, still in progress when I stopped at about 60 of 80 tool calls. Rounds 1 to 16 were played.
- Actions: about 45 act calls, with 3 rejected inputs (an off-map move, and two batches stopped by the batch rules).
- Outcome so far: Brask extracted in round 8. Three Blightlings killed (f, c, a). Ada is at mutation 13 and will turn into an enemy within about 2 rounds. The Brassback was never reached, and I did not finish the expedition. No errors from the game. No SESSION OVER message.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch` as the suggested opening. Also tried an illegal `move 9 9`.
- Movement: `go` to caches and wrecks, batched `end_turn` calls, and a `march`-free walk toward the apex signs.
- Searching the surge and boiler caches; salvaging the harpoon wreck.
- Harpoons, aim+attack, brace, jab, flank availability, and a surge play.
- Mutation offers (hide, eye, claw, plates, regrow, heart) on all three units.
- Extracting a unit at 2 HP on the landing zone to save it.
- `repair` was offered but was not legal while enemies were awake nearby.

## What worked
- The batch syntax is clear. A batch stops with a readable reason, such as "turn ended" or "enemy came into sight".
- Hit-chance breakdowns are very useful: "45% (base 75, distance -30, aim +20)". Aim+attack was a reliable way to finish a kill.
- Kill and absorb warnings (for example "a kill gives Cog mutation 12") and the HAND NOTE lines helped me decide.
- Extracting a low-HP unit on L works as intended. The stock was kept for the ship.
- Salvage and cache search gave clear results (cards, +2 minerals, a perk, and a one-use item).
- Surge math is right: 3 AP, then play surge, gives 4 AP.

## Problems
1. **SIGNS disagree with sight.** Round 4: "Ada senses movement to the E, 1-3 hexes away" with no enemy in sight. The vision rule (5 hexes, no rock in between) should have shown an enemy that close. Either the hidden enemy is not explained, or the sign is wrong.
2. **Apex direction flips with the unit.** In round 14 the APEX SIGN said "E of Ada" and in round 13 "NE of Cog" for the same Brassback. This is expected per unit, but the state does not say which unit the sign refers to on the first line, so it is easy to misread.
3. **Mutation timing is hard to read.** Ada's line said "turns in 19 rounds" at the start and "turns in 2 rounds" by round 16. The text does not tell you that each kill cuts 2 rounds and that the blight is shared. A kill at mutation 13 makes the unit unstable right away, and the game does not warn you before the attack that a kill would make a unit unstable. Only the "[a kill gives ...]" warning on attack actions does that, and it is easy to miss.
4. **Brask's brace is removed at the start of its own turn, not the end of its previous turn.** Its card text says "until its next turn starts", so this is consistent. It still caused me to think brace had expired early.
5. **Cog's boiler lowers speed to 2.** After searching the boiler cache, Cog acted last in the round and never reached the Blightlings in time. The speed drop is in the state, but the perk text does not say that the turn order changes in the next round only.
6. **`go` path surprises.** `go 0 -4` from (2,1) walked south and around through (4,1), (3,1), (2,1). The stated rule is "shortest path around known rock", but the 10-step route was far longer than the 5-hex straight distance, and this was not explained in the output.
7. **Materials mismatch.** "Brask extracts... Materials" was not shown. The stock only updates when the run ends, so mid-run I could not confirm the stock.
8. **Brask's extraction reduces the squad to a point where a RETREAT is likely.** No warning says that losing a unit this early makes a VICTORY harder to reach, or what the expedition will still pay.

## Balance
- **Blightlings** are dangerous at 4 damage with flank. A lone Brask at 10 HP took 4 + 4 + 4 damage in rounds 6 to 8, so a bulwark with brace is not enough against two of them.
- **Harpoon** is strong: 4 damage with no carapace check, but it is only 1 AP, and the card is only available from wrecks.
- **Aim** (+20) is good value at 1 AP, but it costs 3 AP in total with an attack.
- **Mutation bonuses** are powerful. Eye (+10) and claw (+1) were picked often, and kills stacked mutation fast.
- **Blight timer** is the key pressure. Units reached mutation 12 around round 15, while the apex was still not found. Hunting the Brassback (28 HP, carapace 1) seems unlikely to fit the timer unless the apex is found within about round 10.
- **Never used**: `repair`, `trap`, `leap`, `absorb`, `escape`, `flank` (only shown, not played), `climb` (shown, not used), `mine` (used twice, +1 mineral each).

## Fun
- The fights with Blightlings were the most interesting part: finishing a 2 HP enemy with a 95% aim-plus-attack, and choosing mutation bonuses under pressure.
- The clock is tense. Each mutation level is a real choice, and the blight rising every round makes scouting feel costly.
- Sitting on the landing zone with 0 AP and an "open turn" was confusing. The OPEN TURN line helps, but the game does not make it clear that a unit with 0 AP on L can still act or wait for `extract`.
- The apex hunt was the least fun part: 10 rounds of walking with signs and tracks, and the Brassback was still not in sight when the blight timer got close to the limit.