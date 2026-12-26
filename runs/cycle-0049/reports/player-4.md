<!-- player 4 | seed 229953998 | ok true | agent turns 53 | 109 s -->
## Result

- Rounds played: 12 of Rustmoor expedition 1. About 75 of my 80 tool calls were used.
- Actions done: about 60 game actions (moves, go, mine, search, absorb, cards, attacks, mutations, one march, one trap).
- The Brassback was destroyed in round 11 (Brask's attack, after Ada and Cog wore it down). 2 apex parts and 3 kills were recorded.
- The run is not finished. Blightling d (6/12 HP) is still alive next to the squad, and no unit has extracted yet. I ran out of tool calls, so I did not reach the extraction step.
- Errors: a few deliberate illegal inputs (`move 5 5`, `go 3 2` onto rock, a second `play brace`). Each was rejected with a clear message. No crashes or SESSION OVER.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Movement: `move`, `go` (toward a cache, a wreck and a pod), `march`, `flank`, `mine`, `climb` (a ridge).
- Caches: `search` on the boiler cache (gave +1 AP, speed -2) and on the trap cache (gave trap x3).
- Pod: `absorb` on a full blight pod (round 3, mutation 3, mutation level 1 offer). Chose `mutate hide`.
- Cards: `play aim`, `play brace`, `play jab`, `play trap` (6 damage, and it triggered on the Brassback in round 9), `play aim; attack` combos.
- Batches: `attack 4; play brace`, `move 6 -1; attack 10`, and deliberate stop tests.
- Turn order: I watched the enemy and apex moves and the hand discards at end of turn.

## What worked

- The hit-chance line is very clear. For example, "85% to hit (base 75, flank +10, distance -20, aim +20, mutation +10)" let me plan each attack.
- Batch stops are clear: "BATCH STOPPED after 1 of 3: the Brassback came into sight".
- The trap was great: a 6-damage hit on the Brassback, ignoring its carapace, was the turning point.
- The mutation offers explain what each bonus does, and the carapace line shows "carapace 1 ignored: Ada has mutation level 3".
- The HAND NOTE and RETURN lines are helpful for planning the end of a turn.
- The apex sign ("hidden by rock or ridge") and the TRACKS line made the hunt readable.

## Problems

1. **Brace stacking, unclear.** `play brace; play brace` gave "Brask is already braced" and the second brace stayed in hand. The HAND NOTE still said "brace, brace would be discarded". The rule is not stated in the rules text.
2. **Aim cards wasted on a clear turn.** `play aim` with no enemy in range says "aim ends with this turn" and then discards it. Ada's `aim` was discarded at end of turn several times because the attack needed 3 AP and only 1 was left. The legal list shows `play aim` as available even when it cannot be used this turn.
3. **Boiler perk speed.** After the boiler, Ada's speed dropped to 3 and AP rose to 4, but turn order did not change until the next round. The text says so, but it is easy to miss.
4. **Mutation level 12 unstable state.** At mutation 12 Ada shows "unstable, turns at 15, level 3; Regrowth is off". Regrowth stops working silently in the middle of the fight, and it is not clear that choosing Regrowth at mutation 10+ is weak.
5. **Brask's HP at the end.** A 2 HP Brask next to a live Blightling is not clearly flagged as the top threat in the summary. The THREATS line does show "(lethal)", which helps.
6. **Kill warning missing.** Ada at mutation 11 killed nothing this turn, but the kill of Brask's 10th mutation point did not trigger the "[a kill gives ... 12 or more]" warning that the rules text promises. I did not confirm this in a direct test.
7. **Call budget.** The game needs many calls per round (every act prints the full map). With 80 calls, a run of 12 rounds is not finished. A shorter map print or a compact state option would help playtesting.

## Balance

- **Too strong:** Trap (6 damage ignoring the carapace) was decisive. Lens/aim combos (85–95% to hit) made most attacks certain.
- **Too weak / unclear:** Jab (1 damage) is almost never worth 1 AP. Brace (-20 to hit) is good but its end-of-turn discard makes it awkward.
- **Mutation pace:** Blight rose from round 6 and each squad unit reached mutation 12 by round 11. Absorbing a pod at round 3 pushed Ada to level 3 early, which helped the Brassback fight but shortened the time left.
- **Never used:** Repair, patch, harpoon, leap, escape, and the surge item (no one searched the surge cache). Cog's repair was legal at 6/10 HP but I did not use it.

## Fun

- **Interesting:** The trap ambush on the Brassback (round 9, 6 damage, then 3 attacks in a row) felt like real tactics. The race against blight (mutation 12 by round 11) added real pressure.
- **Interesting:** The apex hunt had a clear shape: sign, track, sight, then a fight at the edge of a ridge.
- **Boring:** Long stretches of "end turn" with nothing in sight (rounds 1–3). The Blightlings did not wake until the squad walked close.
- **Frustrating:** Cog dropped to 4 HP on a ridge after the apex hit it at -15 height. A flat-ground Cog would have survived; the ridge bonus is a trade-off the state does show, but it is easy to read the wrong way.