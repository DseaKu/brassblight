<!-- player 1 | seed 705845124 | ok true | agent turns 34 | 70 s -->
## Result

- Expedition 1 on Rustmoor ended in RETREAT in round 9. Three units extracted. The Brassback was still alive.
- Actions done: about 49 tool calls. Ship phase: 1 analysis, 1 research, 1 fit. Expedition: 3 searches, 1 mine, 1 trap placed, 1 surge, 1 repair, 3 extracts, about 15 attacks, jabs, and moves.
- No crash or SESSION OVER. Some rejected inputs gave clear error text.
- The apex was never reached. The session did not finish a victory.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Also `research seismograph` was not tested.
- Illegal inputs: `attack 4` with no enemy in sight, and `go 0 3` onto a ridge.
- Movement: `go` to caches and across the map. Ada, Brask, and Cog each moved toward targets.
- Caches: searched the surge cache (Ada), the barrel cache (Ada), and the trap cache (Brask).
- Items: `play surge` (Ada, round 5), `play trap -2 7` (Brask, round 6).
- Combat: attacks, jabs, and `play aim` with Cog (round 6).
- Mining: `mine 1 -5` (Ada, round 4).
- Repair: `repair` (Cog, round 8, 2 AP, +4 HP).
- Mutations: offers and choices for Cog, Ada, and Brask.
- Extraction: all three units extracted from the landing zone.
- Not tested: escape, flank, leap, harpoon, patch, springs, and the apex fight.

## What worked

- Dormant and hunting enemies behaved as described. The Blightling woke and hunted the nearest unit.
- Hit chance text showed each modifier: cover, flank, aim, and brace.
- The hand discard note warned before the end of each turn.
- The batch stops worked. They stopped on a new enemy, a lost HP, and a new mutation level.
- The `OPEN TURN` note on the landing zone was clear.
- Cache search gave the item or perk and the HP, as described.
- Repair and extract worked as described.
- The retreat summary on the ship listed each unit and the carried materials.

## Problems

1. **Surge text is unclear.** The card text says "2 AP in this turn". The cost is 1 AP. Net gain is only +1 AP. Ada had `AP 4/3` after the surge. The text does not state the net gain.
2. **Batch `go` applies to the next unit.** I sent `go 2 -6; go 2 -6; search` to Ada. Ada reached the cache. Then Cog took the second `go` and walked 3 hexes toward the same cache. The rule is documented, but a new player will likely make this mistake. The state does not show a warning.
3. **Mutation offers from the blight alone.** At round 8, Ada and Brask reached mutation level 1 only from the blight counter (blight 3). They had no kills. The text says "reaches mutation level 1" with no reason. Please state that the blight causes it.
4. **Mutation choice timing is unclear.** Cog got its offer during its kill. It could choose only in its own turn. The message "Cog chooses in the turn of Cog" is correct but easy to miss. A `mutate` call from another unit's turn is rejected with a clear message.
5. **Cog stood on a cache hex.** After `go -1 6`, Cog ended on the trap cache. The cache line still said "one-use item trap x3, Cog stands on it". This is correct, but `search` was not offered in the action list until Cog moved away. I did not confirm this. Please check the action list for this case.
6. **Hand text is confusing.** After `play jab 6` I expected a jab card. Cog had `aim, brace`. The hand had changed at the start of the turn, and my batch failed. The error text names the real hand, which helped.
7. **Early-round sign is hard to use.** The SIGNS line showed "senses movement to the E, 4-6 hexes away" for many rounds. Only one enemy was visible. It is hard to plan a route from this.
8. **Blight timer pressure.** The blight starts at round 6 and rises by 1 each round. Units with no kills reached mutation 3 to 5 by round 8. The apex was still 7 to 9 hexes away. Turns were slow because of hit chances near 50 to 60%.

## Balance

- **Too weak: jab.** Jab does 1 damage. Brask used a jab for 1 damage and used 1 AP. A basic attack did 3 damage for 2 AP. Jab was rarely worth the card.
- **Too strong: traps and caches.** Caches gave three uses. The trap was not tested against an enemy.
- **Blightling.** 12 HP and 4 damage. It needed about 5 attacks from three units to kill it. It hit Cog for 4 once. That is fair.
- **Cache HP.** A search gave +4 HP. Most units were already at full HP, so the HP part was often wasted.
- **Never used:** escape, leap, springs, lens, piston, and the seismograph were not used. The research list was not used by me because there were not enough minerals.

## Fun

- Interesting: the Blightling hunt. Three units worked together to trap it. Each hit changed the hit chances.
- Interesting: the choice of cache. Surge, trap, and barrel gave different turns.
- Boring: long walks to caches. Ada moved 3 hexes per turn for 3 turns to reach the surge cache.
- Boring: the mutation counter climbed by itself. The blight forced choices I did not plan.
- Tense: the blight limit. The apex was still far when the squad had to leave.