<!-- player 1 | seed 872465345 | ok true | agent turns 45 | 115 s -->
## Result
- Played 1 expedition (Rustmoor) to round 14. It ended in a RETREAT: Ada and Cog extracted, Brask died in round 10, and the Brassback survived with 10/28 HP.
- About 55 of 80 tool calls used. No SESSION OVER and no crashes. Several rejected inputs, all with clear messages.
- Ship actions tested: analyse, research, fit, and launch. Ship stock went to 0 minerals and 1 bio.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; analyse bio; research lens; launch`. Later `fit lens 1; research springs`, then a `hire` that I expected to fail for lack of minerals.
- Movement: `go` to caches, `move` to adjacent hexes, `march` (blocked by a dormant enemy), `climb` (listed but not used), `mine` a rock (+1 mineral).
- Items: `search` on a supply cache (surge x3), `play surge` (used once for a kill), `absorb` a blight pod (Cog to mutation 3).
- Mutation: `mutate plates`, `mutate eye`, `mutate regrow`, `mutate hide`, `mutate claw`. Also tried a `mutate` on the wrong unit.
- Combat: `attack` at range 1 and range 4, `play jab`, `play aim`, `play brace`, plus a flee-and-`extract` of Cog from the landing zone.
- Errors: `move 9 9` (off map), `go` to the current hex, `march` with a dormant enemy in sight, `move` to a non-adjacent hex, `move` for a unit that is not active.

## What worked
- Error messages are precise. Examples: "a march needs quiet ground, and an enemy is in sight: Blightling d", "Brask has no bonus to choose now", and "1 AP left; an attack costs 2".
- Hit-chance breakdowns (base, cover, flank, distance, aim, mutation) make combat readable.
- Batch execution stops at the right moments (an enemy wakes, a unit is hurt, a turn ends).
- Extracting a unit from the landing zone when it was about to die worked, and its materials and pilot were kept.
- `extract` on an open turn ("OPEN TURN") was clear.
- Mutation gave real power: Ada's eye (+10 to hit) and claw (+1 damage) and the carapace ignoring at level 1+ were visible in the hit line.

## Problems
1. **Vague mutation text.** The level-up line says "(each mutation level, with any bonus: its hits now ignore 1 carapace point of the apex)". It reads as if the bonus does this, but it is a level effect. Attack lines then say "carapace 1 ignored: Ada has mutation level 1". Clarify.
2. **Dormant enemies block `march`.** The error says "an enemy is in sight" for Blightling d, which was dormant and harmless. Consider "awake enemy" in that message.
3. **Hand handling is hard to read.**
   - Ada held "jab, aim" unplayed for rounds 1–8 with draw pile 4. Nothing said the hand was full (2 cards) and so nothing was drawn.
   - Cards are silently discarded at turn end whenever an awake enemy is within 6 hexes (for example "Ada discards the unplayed hand ... jab, aim"). That discard is the only hint.
   - A hand limit is never stated. Please add one to the header.
4. **Cards that cannot be played.** Ada spent several turns holding "aim" and "jab" with no adjacent target or with 2 AP. The HAND NOTE helps, but the card choice is effectively lost. Cards that cost 1 AP but need adjacency (jab) are not explained in the header.
5. **Blight timer is not explained where it matters.** "BLIGHT rises from round 6" and "turns in N rounds" appear in the unit line, but blight adds to every unit's mutation each round. My three units reached mutation 3–6 by round 8 with no pods or kills. It needs a line that says the total pace of mutation.
6. **Ship text.** "fit lens 1" listed `Locked: the mech of Ada [1] has lens already` only after the fit; the list was long (truncated in the output). The "LOCKED" section of `actions` is long and repeats the same lines every call.
7. **Surge.** "net +1 AP after the cost" is correct but it takes 1 AP to get 2, so it is easy to misread as a free extra action. The text could say "cost 1, gives 2".
8. **Attack range penalty.** At distance 4 the hit chance drops by 30 (strider's range 4). It is shown, but the range value is not explained as the cost of range.

## Balance
- **Brassback is far too strong for the starting squad.** It has 28 HP, carapace 1, and 6 damage. It hit for 5 or 6 in most turns at 75–85%. Brask (10 HP) died after two of its hits. My squad dealt roughly 3–4 damage per turn to it, so it took about 10 turns of fighting while the squad lost units.
- **Jab is weak.** Jab did 1 damage on every use (Cog, Brask, Ada). Attack costs 2 AP for 3 damage. Jab rarely beats a basic attack.
- **Blightling is tough for its tier.** Blightling a (12 HP, 4 damage) took 4 separate hits to kill.
- **Helpful:** Ada's eye mutation (+10 to hit), the aim card (+20), and brace (–20 to incoming hits) all visibly changed hit chances and felt meaningful.
- **Items:** The surge from a cache was useful for one kill, but the boiler and barrel caches were never reached.
- **Never used:** `repair`, `hire` (not affordable), `play trap`, `play leap`, `flank`, `harpoon`, and `climb` were not exercised in this run.

## Fun
- **Interesting:** The Brassback hunting the squad across the map, its tracks, and the "APEX SIGN ... 4-6 hexes away, hidden by rock or ridge" line created real tension. It arrived from the east while the squad was busy with a Blightling.
- **Interesting:** The round-14 decision to extract Ada at 5 HP instead of trading hits. It was a real choice with a clear outcome.
- **Boring:** Long stretches where nothing happened (rounds 2–4) with all units ending their turns. Cards were discarded at the end of those turns.
- **Frustrating:** Several dead turns where units could not act usefully because cards needed adjacency or 3 AP. Brask died in round 10 when I could not move him out of reach in time, partly because each unit acts in its own turn and I could not reorder them.