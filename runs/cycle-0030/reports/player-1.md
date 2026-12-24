<!-- player 1 | seed 411767588 | ok true | agent turns 57 | 157 s -->
## Result

- One expedition played. It ended in VICTORY in round 14.
- The Brassback died in round 13. Brask and Ada extracted.
- Cog died in round 13 and was lost with its mech.
- Kills: two Blightlings and the Brassback.
- After the victory, I tested ship actions: fit, hire.
- I used about 70 tool calls. No error stopped the game.

## What I tried

- Ship: analyse minerals and bio, research plating and lens, fit plating 1, launch.
- Rejected inputs: `move 9 9` (off map), `fit lens 2` (no stock), `move -1 -2` (not adjacent).
- Moves: `go` to a wreck, single `move`, `flank`, `mine` (4 times), `salvage`.
- Combat: `attack`, `play jab`, `play harpoon`, `play aim`, `play brace`.
- Recovery: `repair` (Brask and Cog, 2 AP each).
- Mutation: `mutate hide`, `eye`, `plates`, `claw`, `regrow`.
- End: `extract` in a batch (`extract; go 0 -1; extract`), `end_turn`.
- Ship after victory: `fit lens 2`, `fit plating 3`, `hire sabeth 2`.
- Not tried: `climb`, `buy` (ripper, rampart), `hire agna` or `corvin`, piston, piercer, a RETREAT or DEFEAT ending.

## What worked

- Threat lines show the next attack, its hit chance and damage. This made turn planning easy.
- `play aim` then `attack` gave 85-90% hits on the Brassback. It was the best action in the game.
- Batch stops gave clear reasons, for example "an enemy died".
- `harpoon` ignores carapace. It did 4 damage to the Brassback each time.
- Salvage of a wreck gave 2 minerals and new cards.
- The FAR SIGN and APEX SIGN lines led the squad to the Brassback.
- Ship fit and hire actions worked and showed the new state.

## Problems

1. **Mutation rose with no kill.** Ada went 5 (round 8), 6 (round 9), 7 (round 10), 8 (round 11). The log shows no kill. The source is not stated.
2. **"Unstable" is not explained.** Brask showed "mutation 12 (unstable, turns at 15, level 3)". The kill warning said "[a kill gives Brask mutation 12: unstable]". The rules do not define this word.
3. **Hire removes a pilot without a clear warning.** `hire sabeth 2` removed Brask. Brask had mutation 12 and three bonuses. The text said only "the old pilot leaves the crew". It did not say that mutation and bonuses are lost.
4. **Batch continued after the turn changed.** In one batch, `move -1 -2` ran for Cog after Ada's turn ended. The error said only "not adjacent to Cog". The cause was my batch, but the message was confusing.
5. **Output size.** Each `act` call returns the full map, the state and the legal list. This is long. A short mode would help.
6. **Hidden enemies.** Three of the six Blightlings never came into sight. The blight counter stayed low (9/15 at the end).

## Balance

- **Too strong:** Lens Eye (+10 to hit) and aim (+20 for 1 AP). Harpoon was also very strong.
- **Too strong (enemy):** Blightlings hit 75% for 4 damage on plain hexes. They brought Cog to 2/10 HP by round 4.
- **Too strong (enemy):** The Brassback hits 75% for 6 damage. It killed Cog in two hits.
- **Too weak:** Jab does 1 damage. It was only used to finish an enemy.
- **Too weak:** Regrowth gives +1 HP per turn. It did not save Cog.
- **Balanced:** Repair costs 2 AP for 4 HP. It was useful, but it cannot be used with an enemy in sight.
- **Balanced:** The Brassback needed about eight hits from three units. The fight was long, but winnable.
- **Never used:** piston, piercer, apex analysis, ripper, rampart, agna, corvin.

## Fun

- **Interesting:** The Brassback duel. Aim, flank and harpoon combined to kill it in round 13.
- **Interesting:** The Blightling chase in rounds 2 to 5. Each hit or miss changed the plan.
- **Boring:** Long walks. A unit with 3 AP often moved only 3 hexes per turn.
- **Boring:** Several turns with no enemy in sight. The squad split up while searching.