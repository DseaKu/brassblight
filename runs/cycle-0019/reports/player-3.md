<!-- player 3 | seed 186654672 | ok true | agent turns 50 | 133 s -->
## Result

- Rounds played: 10. The session stopped at the 50-call limit, not at a game end. The run is not finished.
- Kills: 2 of 3 needed. Four Blightlings remain on the map.
- Extracted: Ada (round 10, at 1 HP). Brask (10/10 HP) and Cog (10/10 HP) are still on the map.
- Game actions: about 40 moves, attacks, cards, and end-turns.
- Errors: one. `move 9 9` was rejected as off the map. The message was clear and listed the legal actions.

## What I tried

- Scouting with `go`, which stopped when an enemy came into sight.
- A climb onto a ridge (round 2, Ada, 2 AP).
- Dormant wake-up: Brask walked within 4 hexes of Blightling b (round 3). It woke and hunted.
- Attacks at range 4 (Ada, 45%), range 2 (Ada, 75%), and adjacent (Brask, Cog).
- Flank moves (Cog, round 5 and round 7). Flank bonus shown as +10.
- Cards: aim (several times, +20), brace (several times, -20 on the unit), jab (hit, miss, and discarded unused).
- Move-then-attack in one turn (Brask: move 1 AP, attack 2 AP).
- Extract at 0 AP on an L hex (Ada, round 10).
- Illegal input: off-map move.
- Ended turns with cards in hand, both with and without an enemy in sight.

## What worked

- The state text was clear. The THREATS line and the hit-chance breakdown (for example "75% (base 75, flank +10, distance -10)") made decisions easy.
- Hit-chance math matched the displayed values in every attack I checked.
- Flank and aim stacked as shown (for example 95% = base 75, flank +10, distance -10, aim +20).
- Dormant wake-up and hunting worked as documented.
- The HAND NOTE line warned before cards would be lost.
- Extract at 0 AP worked. The unit left the map and the kill count stayed visible.
- The illegal-move error text was specific.

## Problems

1. **Cards lost at end of turn, even when the enemy was not adjacent.** Round 3, Brask: "Brask ends the turn... discards the unplayed hand: jab, jab." Brask had no enemy in reach. Cog in round 3 also lost jab and aim. The rule text says "if an enemy is in sight", but the player cannot tell that an enemy far away is enough. Suggest a clearer note in the actions header.
2. **Jab is almost useless as a card.** It needs an adjacent enemy and deals 1 damage. In my game it was played twice and missed once (85%). Its discard cost was often higher than its value.
3. **Ada's move was not what I expected.** Round 2, "go 0 6" moved Ada 3 steps to (0,2). The move text said "3 steps", which was correct. This is fine, but the destination reached is unclear until the result is read.
4. **Unit order after a kill is unclear.** Round 5 turn order showed "Blightling c [6]" in the middle of the squad. It appeared when it climbed out of fog. This is correct, but a new enemy appearing mid-round has no notice in the events.
5. **No information on blight damage timing for squad units.** BLIGHT reached only 7/12 in round 10. The rule says "each squad unit loses 1 HP at the start of each of its turns" at 12. The state shows no countdown or warning before 12.
6. **Mine and minerals have no use.** The state says "no use in this fight yet." I never used mine. The prototype gives no reason to mine.
7. **Ridge height was never used in an attack.** I climbed once. The hit-chance bonus (+15) never appeared in a fight. Unclear how often ridges matter on this map.

## Balance

- **Blightling too strong for a 10 HP squad.** Blightling c hit Ada on 3 of 4 attacks at 75%. Ada went from 10 to 1 HP in rounds 6–8. Blightlings hit with 3 damage per attack. Many squad units cannot survive two hits.
- **Blightling HP is high for the damage the squad deals.** Blightling b needed 5 attacks. Blightling c needed about 6 attacks, including 4 misses, to die.
- **Squad attacks are strong at short range.** Hit chances of 75–95% were common with flank and aim.
- **Aim is the best card.** It gives +20 and is used before the attack. Brace is good for defence.
- **Jab is too weak.** 1 damage for 1 AP, and it is discarded often.
- **Mine never used.** No benefit shown.
- **Blight barely matters early.** At round 10 it was only 7/12, so the clock did not change any choice.

## Fun

- **Interesting:** the dormant wake-up. Brask moved toward a sleeping Blightling, it woke and hunted the squad. This created real tension.
- **Interesting:** flank plus aim turned a 60% attack into 80–95%. Choosing which unit to flank with was a real choice.
- **Interesting:** the enemy focused the lowest-HP unit in reach, so Ada was attacked every round. This forced retreat decisions.
- **Boring:** rounds 1–3 had almost no decisions. Scouting with `go` and end-turns with nothing in sight took many calls.
- **Boring:** repeated end-turns discarded jab cards with no value. Some turns felt like wasted cards.