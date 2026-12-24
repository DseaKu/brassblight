<!-- player 1 | seed 691210270 | ok true | agent turns 28 | 61 s -->
## Result

- Rounds played: 7 in expedition 1 (Rustmoor). Expedition 2 did not start.
- Result: RETREAT in round 7. Three units extracted. The Brassback was still alive.
- Actions: about 30 tool calls. I did about 25 game actions, including 2 rejected inputs.
- Errors: no crash or hang. The rejected inputs gave clear messages.
- Kills: 1 Blightling. Brassback was not damaged in a way that counted.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Illegal input: `move 9 9` (off the map). Rejected with a clear message.
- Illegal input: `play aim` with no enemy in sight. Rejected, and the message said why.
- Movement: `go` to a cache, a wreck and a boiler cache. Movement stopped when AP ran out or an enemy came into sight.
- `flank 2 2` then `attack 8`. The flank gave +10 to hit.
- `search` on the perk boiler cache (Cog).
- `play aim`, `play jab`, `play brace` on the matching units.
- Combined batches such as `attack 8; play jab 8` and `move -1 2; move 0 1; extract`.
- `mine 1 3` (rock to scrub, +1 mineral).
- Mutation choice (`mutate plates`) for Brask at mutation level 1.
- Extraction of Cog, Brask and Ada at the landing zone. The expedition ended as RETREAT.
- I did not test the steam trap, `repair`, `salvage` or the Fume Fen and Iron Reach planets.

## What worked

- The action list was clear. Each action showed its AP cost and its hit chance.
- Hit chance breakdowns were exact. Example: `80% to hit (base 75, cover -25, flank +10, aim +20)`.
- Batch actions ran in order and stopped on the right events. Example: the batch stopped at "an enemy died".
- The threat lines were useful. They showed which unit each enemy would attack and when a hit would be lethal.
- Extraction worked at 0 AP. A unit that moved onto L with AP left could extract in the same turn.
- Materials came home after RETREAT: minerals 1, bio material 1.
- The ship showed the stock, the roster and the next expedition clearly.

## Problems

1. **Boiler speed penalty is applied at once.** Cog searched the boiler cache in round 2. The text said "-2 speed from the next round on". The state showed speed 2 in the same round.
2. **Enemy hit chance shows "flank +10" with no squad flank.** Example: round 3, `Blightling c will attack Cog: 85% to hit (base 75, flank +10)`. The enemy had no flank. The reason is not explained.
3. **Brassback carapace and jab text is unclear.** The text says "carapace 1: no effect (minimum 1 damage)" for a jab. Attacks show "damage -1". The rule for jabs against carapace is not clear.
4. **Draw pile shows 0 with discards waiting.** Ada had draw 0 and discard 4 in round 4. It shuffled only at the start of round 5. The player cannot see when the shuffle happens.
5. **Hand discard rule depends on enemies in sight.** When an awake enemy was in sight, unplayed cards were discarded. When no enemy was in sight, cards were kept. The actions text says this, but it is easy to miss during play.
6. **Brask's mutation offer waits for the unit's turn.** The state said "1 bonus to choose" in round 6. The choice worked only in Brask's turn. The text should say this.
7. **Cog's AP shows as "-/4" when not active.** The max AP is correct, but the player cannot tell that the boiler added it.
8. **Blightling mutation is not visible before a kill.** Brask gained +2 mutation for a kill and reached level 1 later. The state shows the number, but the level-up timing is not clear.

## Balance

- **Brassback is too strong for this squad.** It has 28 HP and carapace 1. Our hits did 2 damage. The unit that could do the most damage needed 14 or more hits. Our hit chance on it was 45 to 75 percent. In 7 rounds we did only 2 damage to it.
- **Blightlings hit hard and often.** They hit at 75 to 85 percent. Brask went from 10 to 2 HP in two hits. Cog went from 10 to 6 HP in one hit.
- **Blightling health is high relative to our damage.** Blightling e (12 HP) took 6 attacks over 5 rounds, with 5 hits.
- **Cards feel weak.** Jab did 1 damage. Aim gave +20 to hit. Brace cut enemy hit chance by 20. Aim was the only card that changed the outcome.
- **Boiler is strong but costs speed.** Cog gained 1 AP. Its speed dropped from 4 to 2. Cog was then caught by enemies at speed 2.
- **Never used:** steam trap, surge, `repair`, `salvage`, and the Sabeth and Agna pilots. I did not test them in this run.

## Fun

- **Interesting:** The turn order made the enemies act between our units. A Blightling came from the side and hit Brask. Cog was caught between two enemies.
- **Interesting:** The flank move (`flank 2 2`) gave a real choice. Ada moved past an enemy to get the +10 bonus.
- **Interesting:** Extraction under threat. Cog and Brask got out at low HP. The rest of the squad stayed to fight.
- **Boring:** Many turns of one unit attacking the same Blightling at 60 to 80 percent, with small damage. Most turns felt the same.
- **Boring:** Brassback was too slow to kill and too strong to ignore. With our damage it felt like a wall. The expedition ended as a retreat, not a fight.
- **Confusing moment:** Hand discards at the end of a turn. Some unplayed cards were lost and some were kept, depending on enemies in sight. The reason was hard to see during play.