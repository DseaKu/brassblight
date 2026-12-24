<!-- player 1 | seed 258477073 | ok true | agent turns 38 | 104 s -->
## Result

- Expedition 1 (Rustmoor): RETREAT in round 13. Two squad units extracted. The Brassback stayed alive at 27/28 HP.
- Expedition 2 (Rustmoor): started. It stopped in round 1 when I reached my tool-call limit. It is not finished.
- Kills: 1 Blightling (round 8). Bio material: +1 per kill, 3 in stock at the end.
- Units lost: Brask (round 8, killed by the Brassback).
- No errors from the game. No crash. No SESSION OVER message.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Expedition 1 movement: `go` toward a wreck, a cache and the landing zone.
- `search` on a perk barrel cache: Cog got range 2.
- `end_turn` with AP left: hand kept when no enemy was in sight, discarded when one was.
- Combat: `play aim; attack 4` (95 %), `attack 4; play jab 4`, `play brace`, `attack` at distance 2.
- `extract` at 2 HP (Cog, round 5). `go 2 -1; extract` in one batch (Ada, round 13).
- Mutation choices: `mutate hide`, `mutate plates`, `mutate regrow`.
- Invalid inputs: `move 9 9` (off map, rejected), `play jab 4` at distance 7 (rejected), `repair` at full HP (rejected).
- Expedition 2: `repair` at full HP (rejected), `go` toward a wreck.
- Not tested: harpoon, flank, climb, mine, salvage, patch, surge, bore, lens, piston, piercer, hire, buy, Sabeth.

## What worked

- The threat lines matched the real results. Predicted 75 % hits and 4 damage matched the logged rolls.
- `play aim` gave +20 to hit. The hit chance line updated at once.
- The batch stops and the "lethal" warnings were clear.
- The discard pile reshuffled when the draw pile was empty (Ada, round 6).
- `go` plus `extract` on the landing zone worked with 0 AP left.
- The kill warning "[a kill gives Ada mutation 12 ...]" was useful.
- Mutation offers showed clear effects (for example, hide: +4 max HP and +4 HP).

## Problems

1. Flank is not explained. Threat lines show "flank +10" (round 7, Brask). The rules text does not say what flank means or when it applies.
2. Apex damage text is hard to read. Round 10: "3 damage (carapace 1, mutation level 2 ignores 1: damage -0)". It shows 3 damage and "-0" at the same time. A player cannot tell if the carapace reduced the damage.
3. The `end_turn` note is hard to follow. Round 2: "no awake enemy in sight was within 6 hexes at the start of the turn". It is unclear when cards are kept or discarded.
4. Hunting enemies out of sight disappear from the list. Round 2: Blightling a "starts hunting; it is now out of sight". Only "unknown enemy" remains. The player cannot plan against it.
5. Brask's brace did not protect it. Round 7: brace gave -20, but flank gave +10. Round 8: the Brassback hit for 6 and Brask died (10 HP max).
6. No materials came in during expedition 1. I did not mine or salvage. Stock stayed at 0 minerals, so no research or purchase was possible. The ship offers no other way to get minerals early.
7. The Brassback reached Ada at 5 damage per hit. Its `threat` line showed "(lethal)" only at 1 HP. The warning came too late to change plans.

## Balance

- Too strong: the Brassback (28 HP, 6 damage, speed 4). It killed a 10 HP bulwark in one hit at 65 %. Ada needed about 10 hits of 3 damage to kill it.
- Too strong: Blightlings hit 75 % on plain for 4 damage. Cog lost 8 HP in 2 hits in rounds 3–4.
- Too weak: basic attacks deal 3 damage. A Blightling (12 HP) needs 4 hits. Three units with 3 AP each could not kill one Blightling per turn reliably.
- Strong: aim (+20 to hit). It was the card I played most.
- Weak: brace (-20 to hit). It did not stop the Brassback in round 8.
- Useful: mutation hide (+4 HP). Weak: regrow (+1 HP per turn).
- Never used: harpoon, flank, climb, mine, salvage, repair, patch, surge, bore, and the research upgrades lens, piston, piercer.

## Fun

- Interesting: the Brassback moved toward the squad over several rounds. The "APEX SIGN" line made this easy to follow.
- Interesting: the choice to extract Cog at 2 HP instead of risking it.
- Interesting: the mutation choices gave real options.
- Boring: many turns where a unit walked and ended with 1 to 3 AP unused.
- Boring: rounds 1 to 3 had no contact with the enemies. Most waiting happened there.
- Tense: the last two squad units were at 2 HP and 9 HP with two enemies adjacent. Ada's retreat to the landing zone was a clear decision.