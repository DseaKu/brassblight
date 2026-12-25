<!-- player 2 | seed 360280872 | ok true | agent turns 42 | 107 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 12. The Brassback was destroyed in round 11. All three units extracted.
- I ran about 50 of the 80 tool calls. I played one expedition and made one ship purchase (research and fit). I did not test buy, hire, or other ship actions.
- No tool errors came from the game. Four illegal inputs were rejected with clear messages (see What I tried).

## What I tried

- **Ship:** `analyse minerals; research plating; fit plating 1; launch` in one call. It worked.
- **Illegal inputs:** `move 5 5` (not adjacent), `attack 10` at distance 7, `play aim` with no aim card, and `attack 10` at distance 5 with no free AP. Each one was rejected and the batch stopped.
- **Movement and terrain:** walked over scrub and rock. `mine` broke a rock into scrub and gave +1 mineral (Cog in round 1, Brask in round 7).
- **Supply caches:**
  - Ada searched the perk barrel. It gave +1 range (4 to 5).
  - Brask searched a surge cache. It gave 3 uses of `play surge`.
  - `play surge` cost 1 AP and gave 2 AP.
- **Cards:** `play aim` (round 3 on a dormant Blightling, round 5 missed the apex, round 8 and 9 on the apex), `play brace`, `play jab` on the apex and a Blightling, and `attack`.
- **Flank:** `flank 0 5` (Cog, round 9) and `flank 2 5` (listed, not used).
- **Attack sequences:** `attack 10; play jab 10` and `play surge; play aim; attack 10; play jab 10` in one call.
- **Mutations:** all offers. Ada took hide, then claw. Brask took hide, then regrow. Cog took regrow.
- **Apex fight:** the apex hunted from round 6. Ada, Brask and Cog hit it over rounds 7 to 11.
- **Extraction:** Cog and Brask extracted with 0 AP on the landing zone (`go` then `extract`). Ada then extracted and won.

## What worked

- The rejection messages name the cause. Example: "Brassback [10] is not adjacent (distance 7)." and "Ada has no 'aim' card in hand."
- The batch stops at useful points. It stopped when the apex started hunting and when it came into sight.
- The attack line shows the hit chance and the modifiers. Example: "85% to hit (base 75, flank +10)."
- The HAND NOTE warns before cards are discarded at end of turn.
- `RETURN:` in the state gives the nearest landing hex and the exact call to extract.
- Mutation bonuses are clear. Their effects appear in the attack text. Example: "carapace 1 ignored: Ada has mutation level 2."
- The apex sign moved with the apex and showed its direction and distance.

## Problems

1. **Search needs the unit on the cache hex.** When a cache was adjacent (round 1, Ada at (-3,3) and the cache at (-3,4)), the actions list did not show `search`. The unit had to move onto the hex first. The list should say so, or show `move onto <q r>, then search`.
2. **Mutation counter is the same as the BLIGHT counter.** In round 6 each unit showed "mutation 1/15" and the header showed "BLIGHT 1/15". The two values look like one value. Their meaning is unclear.
3. **Brask's offer was not clear at first.** In round 6 Brask had "1 bonus to choose", but the offer did not appear until round 8. The unit showed "mutation 3/15" with no offer, then later showed one. The round when an offer opens should be clear.
4. **Mutation HP is lost at the roster.** After the victory, Ada showed "max HP 13". Her +4 from Thick Hide was gone. This matches the rules text, but the ship text does not say it. A note at extraction would help.
5. **Ranged hit chance is very low.** The attack line showed "distance -40". At distance 5, the hit chance was 20% to 40%. The reason was not explained in the state. A short list of the modifiers would help.
6. **Apex "roaming" and "hunting" state.** The apex turned to hunting by walking within 4 hexes. The message "starts hunting (out of sight)" was useful. But the APEX line did not show the distance band while hunting. I had to read the SIGN line.
7. **Dead end for `play aim` with no target.** Cog's `play aim` (round 3) was allowed with no target. The line said "aim ends with this turn", so the card was wasted. The action should be refused, as `play aim` is for an enemy in sight.
8. **Dormant Blightling and the wake range.** The message "[wakes Blightling c]" appeared on moves at distance 4. The rule text says "within 4 hexes". This is consistent, but it is hard to see where the wake range starts.

## Balance

- **Apex too strong at range 1.** Brassback hit Ada for 6 in rounds 7 and 9 (50% and 60% to hit). Ada dropped to 1 HP in round 11. The squad only won because of luck and three units hitting in one round.
- **Apex weak at range.** Attacks from range 5 had 35% to hit (round 5). The damage penalty at range is too high for a long-range mech.
- **Few enemies.** In 12 rounds I saw only two Blightlings and the apex. Six were listed as "unknown". The squad was idle for rounds 1 to 5. This is slow, not hard.
- **Brace is strong.** Brace on Ada (-20 to hit) moved the apex to Brask in round 10. This changed its target choice and was a real choice.
- **Surge is useful.** It gave one extra action in round 9. That turn dealt 4 damage to the apex.
- **Never used:** `repair`, `escape`, `play leap`, `play trap`, `play harpoon`, `salvage`, the wrecks.
- **Mutation bonuses:** Lens Eye, Steam Heart and Scale Plates were not chosen. Thick Hide and Brass Claw were chosen. Brass Claw (+1 damage) gave the kill in round 11 (attack 4 plus jab 1 = 5 damage).

## Fun

- **Interesting:** round 11. The apex had 5 HP. Ada used `mutate claw`, then `attack 10` (4 damage), then `play jab 10` (1 damage). The apex died. The new mutation made the kill possible.
- **Interesting:** round 9 and 10. Brask used `play surge` and `play aim` to add damage. The turn order and the card choices felt tight.
- **Interesting:** the brace choice in round 10. It moved the apex's target from Ada to Brask.
- **Boring:** rounds 1 to 5. Cog and Brask ended turns with unused AP. Nothing was in sight. The map was large and empty.
- **Boring:** the cache and mine steps early on. They gave small rewards for many calls.