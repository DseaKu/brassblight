<!-- player 1 | seed 155428398 | ok true | agent turns 41 | 96 s -->
## Result

- The run ended at round 16 with RETREAT. Ada and Cog extracted. Brask turned into an enemy at the start of its turn in round 16.
- The Brassback was alive. I never found it in sight.
- Actions done: about 67 tool calls. I made 1 kill (Blightling a) and 1 mineral.
- No crashes. Illegal inputs (`move 9 9`, `play harpoon 2`) gave clear error text.

## What I tried

- Round 1: Ada moved 3 hexes with `go 6 2`. Cog and Brask moved with `go`. Brask woke Blightling a at distance 3.
- Round 2: Ada played `aim`, then `attack 4` (85% to hit). Brask attacked and jabbed (75%).
- Round 3: Brask killed Blightling a with `attack 4`. The kill gave +2 mutation.
- Round 4: Brask chose `mutate hide` (HP 10 to 14). Cog used `mine 1 3` (+1 mineral).
- Round 5: Brask walked to the wreck at (6, 2) and used `salvage`. It gave 2 harpoon cards.
- Rounds 6 to 14: I chose mutations on each offer. I used batched `end_turn` calls. I moved Cog away from the Brassback when it came within 4 to 6 hexes.
- Round 15: Ada moved onto L and used `extract`. Cog used `extract` in round 16.
- Brask was still far from L. It turned into an enemy before it could move.

## What worked

- `go` moved units along the route and stopped when out of AP.
- `play aim` then `attack` gave the expected +20 hit chance.
- `move` onto a hex next to a sleeping Blightling gave a clear `[wakes ...]` warning.
- The THREATS line gave the hit chance and damage for each enemy.
- `mutate` and `extract` worked as the rules say.
- Batched `end_turn; end_turn` lines worked across units. They stopped on mutation events.
- The mutation offers and bonus text were clear.

## Problems

1. **Blight warning is unclear.** In round 15 it said Brask "turns in round 16; needs 2 turns to reach the landing zone". In round 16 it said "needs 1 turn". Brask then turned at the start of its turn, before it moved. The text does not say that the unit turns before it can act.
2. **Brask turned before the squad could save it.** Brask reached mutation 15 at the end of round 15 after its own kill and the blight rise. The squad had no warning that the unit would turn before it could reach L.
3. **Wrong state label.** At mutation 9 the state said "level 3, highest level". Mutation 15 is the real limit. The label is misleading.
4. **Regrow choice was wasted.** Brask took `mutate regrow` at mutation 11. At mutation 12 the bonus turned off. The offer text does not warn about this when you choose.
5. **Harpoon text is unclear.** The card says "1 AP, only from a wreck". I never found out whether this means the card must be drawn from a wreck, or that the unit must stand on a wreck. The two harpoon cards stayed in hand for 11 rounds. I never had an enemy in sight to test them.
6. **Cards stay in hand forever when no enemy is near.** Unplayed cards are kept when no awake enemy is within 6 hexes. The hand stayed at `jab, brace` or `harpoon, harpoon` from round 5 to round 16. The draw and discard piles did not change. The squad never drew new cards.
7. **Brassback could not be found.** The APEX SIGN gave direction and distance. But sight is 5 hexes, and rock blocks sight. The Brassback stayed out of sight the whole run, even at 4 to 6 hexes. There was no way to attack it.
8. **Squad sight and speed.** Ada moved 3 hexes per turn. The squad spread out. Cog walked alone toward the Brassback in round 5 and had to pull back in round 6.

## Balance

- **Brassback:** I never fought it, so I cannot judge its strength. Finding it took more than 15 rounds in this run.
- **Blightlings:** Only one Blightling met the squad in 16 rounds. Six stayed hidden. Blightling a had 12 HP and needed 4 hits.
- **Blight pace:** Brask turned in round 16 after one kill. The 15-round clock is short for a squad that moves slowly and finds few enemies.
- **Aim:** +20 hit chance is strong. Ada hit 3 of 3 shots with aim.
- **Harpoon:** Never played. I could not test it.
- **Brask:** Brask took 0 damage in the whole run. Blightling a missed its only attack.

## Fun

- **Interesting:** The first kill with two attacks and a jab. The mutation offers gave real choices.
- **Interesting:** The Brassback sign moved and changed band. It felt like a real hunt.
- **Boring:** Rounds 7 to 14 had nothing to do. The squad moved 1 hex at a time and waited. The batched `end_turn` lines were the only fast part.
- **Boring:** The map showed very few enemies. A search with no sight of an enemy for many rounds felt empty.