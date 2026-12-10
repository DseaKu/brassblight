<!-- player 2 | seed 159560383 | ok true | agent turns 41 | 63 s -->
## Result
- Reached round 4 and won: all three Blightlings were destroyed (a in round 2, c in round 4, b in round 4). The game reported VICTORY.
- About 40 tool calls used. No tool errors or rejected actions.
- Squad losses: none. Final HP: Ada 6/10, Brask 6/10, Cog 10/10.

## What I tried
- **Aim then attack** (Ada, R1 and R2): `play aim` then `attack 4`. Hit chance went from 70% to 90%, and both hit.
- **Move then jab** (Cog, R1): moved two hexes, then `play jab 4`. It missed at 70%.
- **Jab twice** (Brask, R1): moved one hex, then two jabs on Blightling b for 1 damage each.
- **Full attack** (Cog, R2 and R3; Brask, R2 and R4): `attack` for 2 AP, 3 damage.
- **Brace** (Brask, R2; Cog, R3): checked the -20 in the enemy's attack line.
- **Movement with no card**: walked units across the map to reach an enemy.
- **Ending turns with AP left**: the end_turn text warned that AP would be lost.
- **Not tried**: illegal inputs (moving into occupied hexes, attacking non-adjacent targets, bad card names), and I did not reach the card reshuffle.

## What worked
- The hit chance line shows its modifiers (base, cover, flank, aim, brace), so the numbers are easy to check.
- Aim and brace apply and expire as the rules say. The brace status on Brask cleared at the start of Brask's next turn. The enemy attack line showed "brace -20" correctly.
- Enemy turns run automatically, with each move and attack printed in the events.
- Turn order updated when a unit died, and the dead unit was removed from the list.
- Cards show their draw and discard counts.

## Problems
- **"Flank +20" is never explained.** It appeared on almost every attack from my squad (e.g. R1 Cog jab on Blightling a: "cover -25, flank +20"). The rules text does not say what flanking is or how to get it, so the player cannot plan around it.
- **Jab vs. attack is not clear to the player.** Jab is 1 AP for 1 damage; attack is 2 AP for 3 damage. I used two jabs in R1 with Brask (2 damage for 2 AP), when a move plus attack would have done 3 damage for the same 3 AP. The state does not make this trade-off visible.
- **Draw pile behavior is unknown.** Brask reached draw pile 0 with 4 discards in R4. The state does not say whether the discard pile reshuffles or whether the unit simply stops drawing.
- **Speed has no visible effect on AP.** Blightling c (speed 2) moved 3 hexes per turn, the same as the others. Speed only seems to set the turn order. The state does not say this.
- **Enemy idle behavior is not shown.** Blightling a ended R1 with 0 AP after moving, so it did not attack in R1. Blightling b walked three hexes to (3, 0) and stopped out of reach. Neither the state nor the events explain the enemy's targeting.
- **Ada's hand had an unused "aim" in R1.** She drew two aims, and the second one was never played, so I could not tell whether a card's remaining copies are kept or discarded.

## Balance
- **Too easy**: the squad won in 4 rounds and took only 6 damage. Enemies hit only 75% (or 55% against brace) for 2 damage, and aim plus flank pushed my hit rate to 90–95%.
- **Too strong**: aim (1 AP) for +20 is more than the cost of its benefit. Flank gave +20 on almost every attack I made, so the squad almost never missed.
- **Weak**: jab (1 AP, 1 damage) was rarely the best choice. Brace was used but its value was not measurable in this fight.
- **Never used**: I never played a second brace to test stacking; I never saw a unit reach its card limit.

## Fun
- **Interesting**: the single-hex positioning mattered. Blightling a sat on scrub, and the cover penalty, flank bonus, and aim card combined into a small decision each turn.
- **Interesting**: the enemy attack on Brask while braced, and then its miss, showed the brace system working.
- **Boring**: three Blightlings with the same 2 damage and 75% hit chance made the fight feel like the same turn repeated. Ada, Cog and Brask all ended up doing the same attack. Enemy AI never tried to flank or focus one unit, so there was no pressure to plan around.
- **Boring**: the fight ended before the deck mechanics mattered; by round 4 draw piles were nearly empty.