<!-- player 2 | seed 246046094 | ok true | agent turns 41 | 90 s -->
## Result
- **Expedition 1 (Rustmoor):** RETREAT in round 7. All 3 units extracted, so the materials came home (minerals 1, bio 2). The Brassback was still alive at 24/28 HP. One Blightling was destroyed (round 5, by Brask).
- **Expedition 2:** started on a new map, played rounds 1–2 (moves, a search that was rejected, and a stop when I ran out of budget). Not finished.
- **Ship:** analysed minerals and bio, researched plating, lens and escape. Fitted plating and lens. Two rejected actions, both expected.
- **Errors:** no crashes. Rejected actions gave clear messages. Used about 48 of 80 tool calls.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1`, a rejected `research escape` (no mineral left), `analyse bio; research lens; fit lens 1`, `launch`.
- Illegal inputs: `move 9 9` (off map), `go 1 5` (onto a ridge), `search` on a non-cache hex, `repair` with the apex within 6 hexes, `search` from the wrong unit.
- Movement and turn order: `go` with auto-stop on out of AP, `go` stopped when an enemy came into sight, `end_turn` and automatic turn end.
- Cards: `play aim` then `attack`/`play jab`, `play brace`, `play surge`, `attack` and `play jab` in one batch.
- Items and economy: `search` on two supply caches (trap and surge), `mine` a rock, `absorb` a blight pod, `mutate plates` / `mutate claw`.
- Extraction: Ada fled from 1 HP using `play surge; go -1 2; extract` (4 steps, extracted). Cog and Brask extracted by `go` onto L followed by `extract`.

## What worked
- The batch rules were useful. Batches stopped at the right moments: when an enemy woke, when the apex started hunting, when a unit reached a new mutation level.
- Warnings were clear: `[wakes Blightling d]` on a move, the THREATS line with hit chances and "(lethal)", HAND NOTE before a discard.
- The surge-then-extract escape worked as a way to save a nearly dead unit.
- Extraction of some units on a RETREAT still brought the materials home, as the docs say.
- The "shuffles discarded cards" event and the deck cycling worked as expected.

## Problems
- **Output size:** every expedition action returns the full map, state and action list (several thousand tokens). Rejected batches also dump the full ship action list. This made long play costly.
- **Ambiguous annotation:** `move 2 0  ... [ends the turn: no extract in this turn]` on a hex next to L. It is unclear whether the unit's turn ends or only extraction is blocked.
- **Unclear discard rule:** Cog moved next to a Blightling without attacking (round 3). Its `jab, jab` hand was discarded at end of turn, because jab needs an adjacent enemy at the time of play. The HAND NOTE warned about this, but the rule is easy to miss.
- **Wasted surge:** Ada `search`ed and played `surge` (round 3) and ended with 2 AP unused. The tool does not warn that the surge was not needed.
- **Carapace makes the apex nearly unhittable:** `attack` (3 dmg) does 2 vs carapace 1, and `jab` does a minimum of 1. In round 4–6 the apex lost 4 HP total for about 6 actions. Piercer needs an apex part, which only comes from destroying an apex. So piercer cannot be researched before the first victory, and the state does not say this.
- **Mutation at 3:** Brask got +2 mutation for one kill and reached level 1 straight away (mutation 3 = blight 1 + 2). Cog's `absorb` (+3) jumped it to level 1 at once. Both gave a free bonus choice at once. The pod gain looks strong compared with the time cost shown.
- **No pay on RETREAT:** the first expedition paid nothing. With only 1 mineral mined and no salvage, the ship had 0 minerals to spend afterwards, so the economy was very tight.
- **Repair blocked near the apex:** Brask at 2/10 HP could not `repair`, because the Brassback was 6 hexes away and in sight. The error text was correct but made healing hard in the fight.

## Balance
- **Too strong:** Blightling's 75% hit chance on any unit with no cover. It hit Brask for 4 three times in a row. The Brassback did 6 per hit at 75%, and Ada went from 13 to 1 HP in two hits.
- **Too weak:** starting damage against the apex (2 per hit, 1 per jab, carapace 1). With no piercer, the apex is near-unkillable in the first expedition.
- **Never used:** steam trap (I placed none; I only saw the options), `flank`, `climb`, `escape`, springs/leap, `buy` and `hire`. Not tested.

## Fun
- **Good moments:** Brask killing the Blightling at 3 HP (`play aim; attack 7`). Ada's surge escape from 1 HP to extraction. The batch stop when the apex started hunting, which made the threat feel real.
- **Boring or frustrating:** trading jab/attack for 1–2 damage per turn against the apex with 75% to-hit, with no way to make progress. Repair blocked by the apex. Hands discarded at end of turn when no enemy was adjacent.