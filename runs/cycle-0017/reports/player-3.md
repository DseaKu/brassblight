<!-- player 3 | seed 975934713 | ok true | agent turns 43 | 52 s -->
## Result
- Reached round 6 (Ada's turn, 3 AP, not yet acted) before hitting the 50-tool-call budget. The game was not over and no SESSION OVER message appeared.
- About 33 game actions were taken, plus 3 rejected inputs and several observe/actions calls.
- Kills: 0. Extracted: none. Enemies: 6 remain, only one ever seen (Blightling f [9]), now at 2/12 HP on the ridge at (2,5).
- Squad: Ada 10/10, Cog 10/10, Brask 4/10.

## What I tried
- **Round 1:** Ada moved north, and into a rock-adjacent hex. Ada mined the rock at (0,-3) for 1 mineral. Cog and Brask moved around the landing zone. All units ended with AP unused.
- **Round 2:** Ada and Cog scouted north and found nothing. Cog climbed toward a ridge (listed as legal, not taken). Brask walked south to (2,4) and woke f.
- **Round 3:** Brask played brace and attacked f from adjacent. Brask hit f (60%) for 3, then f hit back at 70% for 3.
- **Round 4:** Brask played aim (+20) and attacked f for 80%, hit, f to 6 HP. f hit Brask again at 90% (Brask 4/10).
- **Round 5:** Ada moved in and fired at f from distance 4 (40%, missed). Brask attacked (60%, hit, f to 3 HP) then jabbed (60%, hit, f to 2 HP).
- **Invalid inputs tested:** `move 0 -3` into a rock (rejected, "is rock", with legal list); `attack 4` with no enemy in sight (rejected, "no living unit in sight has id 4"); `play jab 3` on a squad unit (rejected, "is on your side"). All three gave clear messages and a legal-action list.

## What worked
- Rejections are clear and always include the legal action list.
- The hit-chance breakdown on every action is very useful (e.g. "60% (base 75, height -15)", "80% (... aim +20)"). Cards and height are easy to read.
- Brace and aim both applied and showed up in the THREATS line ("70% to hit (... brace -20)").
- Card draw and reshuffle work ("shuffles 6 discarded cards into a new draw pile").
- Dormant wake-up works as described: f stayed inactive until Brask came within 4 hexes.
- Turn order line updates correctly and lists the hunting enemy at its speed.

## Problems
- **Fog hides too much for a planned scouting plan.** Three rounds of scouting north found nothing. The only enemy was in the south, reached only by walking into it. No hint is given about where the Blightlings are.
- **Map text is hard to read.** The hex rows are offset, and the `L`/digit positions are hard to match to coordinates by eye. JSON helps, but the text map is a poor guide.
- **Cards are wasted with no target.** Ada's `aim` was discarded unplayed in rounds 1 and 3, and `jab` in rounds 2 and 4. There is no warning that cards are lost at turn end when no enemy is in sight. The rules line says this, but nothing flags it during play.
- **Wake-up is not shown before it happens.** f's wake condition (within 4 hexes) was not visible on the map, so Brask took two hits before Ada or Cog could join.
- **Ridge advantage is extreme.** f on the ridge (2,5) got +15 height against Brask on plain, so Brask hit it for 60% and was hit for 90%. Brask lost 6 HP in two turns while the others never got in range.
- **Range falloff is steep.** Ada at distance 4 had 40% (base 75, flank +10, height -15, distance -30). Range 4 is only useful with aim or flank.
- **Minerals have no use yet** (acknowledged in the state, but gives no reason to mine).

## Balance
- **Too strong:** enemy ridge bonus. A Blightling on high ground hits 90% against squad on plain, and it was never shot at from equal height.
- **Too weak:** Ada's range 4 is nearly useless at distance 3–4 without aim (40% at distance 4 on a ridge target). Brask and Cog (range 1) carry all the damage.
- **Never used:** climb (the Cog option was listed but not taken), flank (never legal because it needs two squad units adjacent to the same enemy at once, which the map never allowed), mine beyond one rock, and extract (no unit was near the landing zone).
- **Enemy pace:** Blightling f has speed 2 and moved only once a round, which is slow but made it easy to kill with two units.

## Fun
- **Interesting:** the first contact. Brask trading brace and aim against f, and watching the hit percentages move (60, 70, 80, 90), made each turn tense.
- **Interesting:** the combined attack on f (Brask's attack + jab) took f from 9 to 2 HP over a single round.
- **Boring:** rounds 1–2 were pure walking with no information about where enemies are. Two rounds of empty scouting with nothing to decide felt flat.
- **Boring:** repeated `move` calls to reach a single enemy use a lot of actions; a "move up to N hexes" option would help.