<!-- player 1 | seed 636833863 | ok true | agent turns 43 | 111 s -->
## Result

- The run ended in VICTORY in round 12.
- The Brassback died in round 11. All three squad units extracted in round 12.
- I used about 55 of the 80 tool calls.
- I made 2 rejected inputs. Both were my own input errors, and the game rejected them correctly.
- No Blightling was met. The game had 7 hidden enemies, and none showed up. No SIGNS line appeared at any time.

## What I tried

- Scouted south with Ada, Cog and Brask in rounds 1 to 3.
- Mined 3 rocks (Brask, Cog) for minerals.
- Used `go`, `move`, `mine`, `play aim`, `play brace`, `play jab`, `attack`, `flank`, `climb` (listed only), `mutate`, `extract`, and `end_turn`.
- Fought the Brassback from round 5 to round 11. I tested carapace damage, flank bonus, aim, brace, and jab.
- Used all mutation offers at levels 1, 2 and 3.
- Extracted all three units from the landing zone.
- Rejected inputs: `attack 10` at distance 5 (range 4), and `play aim` when no aim card was in hand.

## What worked

- The threat line gave exact hit chances. Example: round 5, "Brassback will attack Cog: 75% to hit, 4 damage."
- Hit-chance breakdowns in the attack line were clear. Example: round 9, "85% (base 75, flank +10, aim +20, mutation +10)."
- The carapace effect was clear. Example: round 5, "1 damage (carapace -2)." At mutation level 1 it became "2 damage (carapace -1)."
- The batch stop on turn change worked. The game stopped the batch and did not run the next action on the wrong unit.
- The RETURN line after the Brassback died told me the extract order.
- The mutation offer excluded bonuses a unit already had.
- Plates and hide both showed in the threat numbers. Example: round 6, "3 damage" after Scale Plates.

## Problems

1. **Aim card lost with no target.** Round 3 and round 4: I played `play aim` with no enemy in range. The card stayed on the unit as "aimed." At turn end it went to the discard pile. The text says "aim ends with this turn," but it does not say the card is spent.
2. **Failed batch did not undo earlier actions.** Round 4: `play aim; attack 10` was sent. The aim was played. Then the attack was rejected (range 5, range 4). The AP and the card were already used. This is correct behaviour, but the batch text does not warn about it.
3. **Hit chance of attack at range is hard to read.** The `attack` line shows "distance 4, 55% to hit (flank +10, distance -30)." The -30 applies at distance 4. The number is correct but the text does not say the base penalty per hex.
4. **Brask's `go` route.** Round 8: `go 0 6` stopped at (1,5). The target was (0,6), which is 1 hex away. The route is not explained. The result was correct but surprising.
5. **No warning on `mine` near the Brassback.** Round 3: Cog mined a rock. The Brassback then moved in and started hunting. The "[wakes ...]" tag only shows on move actions, not on mine actions.
6. **Missing information.** The state never showed where the 6 Blightlings were. After 12 rounds, no SIGNS line appeared. I could not tell if they were far away or if the signs were missing.
7. **Apex sign text changed.** Round 1 said "SW of Cog, 10-12." Round 2 said "SW of Ada, 7-9." Both are correct, but it is not clear that the sign follows the nearest unit.
8. **Blight warnings never appeared.** At blight 9 to 11, no BLIGHT WARNING line showed. This is correct because no unit reached 12 mutation, but I could not test the warning.

## Balance

- **Brassback:** Too strong for a squad at mutation level 0 or 1. At level 0, each hit did 1 damage. It hit Cog 4 times for 3 to 4 damage each. Cog reached 1 HP.
- **Brassback:** Too weak at level 2 or 3. Ada at level 2 with aim hit for 4 damage. The Brassback died after about 5 hits from Ada, Cog and Brask.
- **Aim card:** Very strong. Aim plus attack took the hit chance from 55% to 75%, or 65% to 85%. Most of the damage came from aim.
- **Brace card:** Useful on the defender. It reduced Brassback hits from 75% to 55%.
- **Jab:** Never a good option. Jab did 1 damage, and the Brassback's carapace reduced most attacks to 1 damage.
- **Blightlings:** Never used. No mutation came from kills. Mutation came only from the blight counter.

## Fun

- **Interesting:** Rounds 5 to 10. The Brassback hunted the squad, and every turn was a choice between attack and retreat. Cog's hit points fell to 1 HP and the fight was close.
- **Interesting:** Mutation offers. Choosing between plates, hide and claw changed the next turn.
- **Interesting:** The Brassback's kill gave Ada +2 mutation (8 to 10). That made the apex kill feel rewarding.
- **Boring:** Rounds 1 to 4. The squad walked and found nothing. Without Blightlings, there were no choices except the apex.
- **Boring:** The Brassback stayed at (-1,6) from round 5 to round 10 and attacked the same unit. Positioning had no real effect on the fight.