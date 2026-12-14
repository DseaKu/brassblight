<!-- player 4 | seed 620550580 | ok true | agent turns 39 | 111 s -->
## Result

- Rounds played: 11 (the session ended before round 11 finished; I stopped near my tool limit).
- Kills: 2 of 3 needed. The third kill was not reached.
- Actions: about 46 tool calls. Moves, attacks, cards, mines, climbs, and extract tests were used.
- Errors: several rejected inputs. These were correct rejections, and their messages were clear.
- End state: Ada at 4/10 HP on a ridge at (-5,5). Cog 7/10, Brask 10/10. Blight at 8/12. Four enemies remain hidden.

## What I tried

- Scouting with `go` across the map. Ada, Cog, and Brask moved in rounds 1 to 2.
- `move` to an off-map hex (9 9). Rejected with a clear message.
- `play brace` on Brask and Cog. Brace status showed on the unit and in the discard pile.
- `attack` with aim (+20), with flank (+10), and from height (+15). Hit chances showed each modifier.
- `play jab` as a 1 AP follow-up after `attack` (round 4, round 10, round 11).
- `mine` on rocks adjacent to the squad (Cog round 4, Brask round 5). Minerals rose.
- `climb` onto a ridge (Ada round 8). The height bonus changed the enemy hit chance to 60%.
- `go` toward an unseen hex (-2,8). Rejected with a clear message.
- A batch of `brace` for Ada when the card was not in her hand. Rejected correctly.
- Batches of `go ...; end_turn` and `move ...; play brace; end_turn`. These tested the turn chain.
- Ada climbed and then jabbed Blightling a at 1 HP. The kill came in round 11.

## What worked

- The hit chance text in `attack` shows each modifier. This made choices easy.
- Flank and height bonuses were applied as the rules state (for example Cog round 3: 85%, flank +10).
- Enemy wake and hunt behaviour was clear. The THREATS line showed the next attack before each enemy turn.
- SIGNS gave useful direction and distance. Round 2 SE and SW signs matched the enemy that came later.
- Hand notes warned before cards were discarded.
- Kill count and BLIGHT counter were always visible on the first line.
- Blightling a attacked, then hunted, as stated in the rules.

## Problems

1. **Batch `end_turn` ends the next unit's turn.** Round 5: `go -4 7; end_turn`. Ada used all 3 AP, so her turn ended automatically. The extra `end_turn` then ended Cog's turn. Cog lost 3 AP with no order from me. The same happened with a batch end after an automatic end.
2. **Wake rule looked inconsistent.** Round 7: Ada moved to (-4,5). The distance to Blightling a at (-8,5) was 4. The action list tagged that move `[wakes Blightling a]`. Ada's move ran, but the event log did not show a wake. Blightling a only woke in round 8, when Ada climbed to (-5,5). I could not confirm the exact trigger.
3. **Jab cards discarded with no target.** Round 8: Cog held `jab, jab`. Cog moved three hexes and had no adjacent enemy. The cards were discarded at turn end. The HAND NOTE warned about this, but the player had no way to keep them.
4. **Turn order text is hard to read.** The line `(done: ...)` lists units that already acted in the round. It is not clear which units are still to act.
5. **Hidden enemy count.** The ENEMIES line shows "5 remain" while only "? 4 more enemies out of sight" is listed. The two numbers differ by one when an enemy is in sight, which is confusing.
6. **Path choice for `go` is not visible.** Round 8: `go -3 6` took a path through (-1,4) and (-2,4). I expected a path through (-1,5). The chosen path is not shown before the move.

## Balance

- **Enemy damage is high.** Each Blightling hit deals 3 of 10 HP. Ada took 6 damage in four hits. Ada was reduced to 4/10 by round 11.
- **Enemy HP is high.** A 12 HP Blightling needed 4 to 5 attacks. Jab deals only 1 damage and is weak alone.
- **Cover and height matter.** Enemy hit chance fell to 60% against Ada on a ridge. Brask on scrub had 50%.
- **Aim is strong but short.** Aim gave +20 for one attack. It was discarded at turn end when unused.
- **Walking is slow.** Brask needed three rounds to reach the front. Most rounds were spent moving, not fighting.
- **Blight pressure is slow.** It reached 8/12 by round 11. Four more rounds remain before losses start. Each round of delay costs HP.

## Fun

- The first kill (round 4) was satisfying. It used flank and aim in a clear sequence.
- The climb to a ridge (round 8) felt like a real choice. It changed the enemy hit chance and let Ada jab safely.
- The SIGNS line made scouting feel like a hunt. Direction and distance bands were useful clues.
- Waiting for enemies to come into sight was tense. Ada's HP dropped with every enemy turn.
- Boring moments: long walks with no enemy in sight (rounds 2, 5, 7). Several turns had no choice at all. Cards were kept or discarded with no decision.