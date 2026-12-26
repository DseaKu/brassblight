<!-- player 4 | seed 365385763 | ok true | agent turns 47 | 96 s -->
## Result
- Reached round 14 of expedition 1 on Rustmoor, then stopped at about 75 of the 80 tool calls. The session was not over.
- Killed 2 Blightlings: `Blightling d` (round 9) and `Blightling f` (round 13). Collected 4 bio material and 5 minerals.
- Did not find or damage the Brassback. The last tracks were 7-10 rounds old, and the APEX SIGN only gave a direction. No extract, no victory, no retreat.
- Errors: none from the game itself. Several of my own rejected actions were mistakes, and the game's messages explained them.
- Ship phase: only analyse, research, fit and launch were used. Buy, hire, select and the seismograph were not tested.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Moves: `move` (adjacent, illegal far hex), `go` (multi-step, stopped when AP ran out), `march` (whole squad, stopped on new tracks), `march` onto a ridge and a rock (both rejected).
- Attacks: `attack 7` (2 AP), `play jab 7` (1 AP), `play aim` with no target (rejected), `play aim; attack`, `play brace`, `end_turn` with cards in hand.
- Items and terrain: `search` on a cache (trap x3), `play trap` (x4 placements), `mine` a rock (worked; repeat rejected), `absorb` a pod (worked), `climb` (listed, not used).
- Mutations: chose claw, eye, plates, hide, heart (listed, not picked) and regrow (listed, not picked).
- `repair` (2 AP) on Brask twice (+4 HP each time).

## What worked
- The steam trap is clear and satisfying. Round 6: "The trap at (-1, 7) snaps: Blightling d [7] takes 6 damage. HP 6/12", and its turn ended.
- Hit-chance breakdowns in the attack list ("65% to hit (base 75, flank +10, distance -30, mutation +10)") make decisions easy.
- THREATS lines are very useful. "[trap at (3, 4) stops it]" shows an enemy's plan before it happens.
- The "HAND NOTE" and "NOTE: 1 AP left; an attack costs 2" lines appear before a problem and explain it.
- Batches stop at the right moments: "BATCH STOPPED ... Blightling d [7] came into sight", and "the turn of Ada ended; Cog is now active".
- The BLIGHT WARNING lines ("Cog [3] (mutation 14) turns into an enemy in round 15") give a clear timer.
- Mining, absorbing and searching all give the stated results.

## Problems
1. **Hand discard is silent and harsh.** Round 7, Ada ends with 1 AP and "unplayed cards discarded: jab, aim", because a Blightling was in sight. The discard only showed as a line in the end-turn text. Round 8, Ada's brace/jab were discarded the same way. Cards are lost without a clear reason shown to the player when they are made.
2. **Attack costs 2 AP even at range 1 for the strider.** `go -2 5` took 2 AP of Ada's 3, which left 1 AP. Then `attack 7` was rejected ("Ada has 1 AP, an attack needs 2"). The `go` text does not warn that the move will leave too little AP for an attack.
3. **Mutation level text is confusing.** Every mutation level says "its hits now ignore 1 carapace point of the apex". This is the piercer effect, but I did not research piercer. Ada reached level 1 with a message that said this, and it is unclear whether it applies.
4. **Blight clock is very short.** Blight starts round 6. Ada was at mutation 13 at round 13, and the warning said she turns in round 15. The Brassback was still 7-9 hexes away at round 13. Two pod absorbs and two kills were the only big jumps, and every kill or pod is +2 or +3 each. The game does not show how far the apex is, only that it is far. I felt the run would fail on the clock more than on the monster.
5. **March message is inconsistent.** "March toward (2, 5) stopped: ... 0 rounds passed" but the squad moved 2 hexes.
6. **Ship could not be checked with my budget** and not tested beyond analyse/research/fit/launch.

## Balance
- **Too strong:** Lens Eye (mutation, +10 to hit). It gave 85-95% hit chances to Ada, Cog and Brask. The steam trap (6 damage, ends the enemy's turn) was also very good.
- **Too weak:** jab did 1 damage on a 6-HP Blightling (`HIT for 1 damage`). The strider's ranged attack at distance 4 has a -30 penalty, so it hit only 55-65% (Ada missed 4 of 6 shots).
- **Too costly:** `absorb` gives +3 mutation for +1 bio. Ada went from "turns in 19 rounds" to "turns in 13 rounds" after one pod. Cog went from 10 to 4 rounds after two. Bio is cheap, but the time cost is huge.
- **Never used:** escape, springs, piercer, lens, piston, seismograph (not researched), `repair` by the pilot (Brask only), `flank` (never legal), `play leap`.

## Fun
- **Fun:** the trap ambush (round 6) and the Blightling kills. Each kill felt earned, and the enemy's approach was readable through SIGNS and THREATS.
- **Fun:** the mutation choices. Picking "hide" for +4 HP or "eye" for +10 hits made each unit feel different.
- **Boring:** rounds 1-5 with no enemies in sight. Moving three units across the map with a `march` that kept stopping on tracks took many calls.
- **Frustrating:** the 80-call budget ran out before the apex, and the blight timer was already at 13-14 for two units. The fights were fun, but the expedition clock made the end feel rushed.