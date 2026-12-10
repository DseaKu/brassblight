<!-- player 3 | seed 842971032 | ok true | agent turns 38 | 58 s -->
## Result
Victory in round 4. All three Blightlings were destroyed and no squad unit died. I played about 38 tool calls, including the observe and actions reads. I took about 40 game actions (moves, cards, attacks, mine, end_turn). No errors or rejected inputs came up in my play, and I did not get to the planned illegal-input tests.

## What I tried
- **Aim + ranged attack:** Ada, round 1, `play aim` then `attack 4` at distance 3 on a scrub target. Hit chance shown as 50% (base 75, cover -25, distance -20, aim +20). Roll 21, HIT for 3.
- **Cog move + aim + jab:** round 1, `move 1 1`, `play aim`, `play jab 4`. Shown as 70%; HIT for 1.
- **Brask multi-step move + jab with flank:** round 1, `move 0 1`, `move -1 1`, `play jab 5`. Shown as 95% (base 75, flank +20). HIT for 1.
- **Attacks vs. jabs:** round 2, Brask `attack 5` (3 dmg) then `play jab 5` (1 dmg) in the same turn, 3 AP total.
- **Brace as a defensive card:** round 3, Brask `play brace`. The enemy's next attack showed "55% (base 75, brace -20)".
- **Mining:** round 4, Cog `mine -2 3` on an adjacent rock. Result: "breaks into rubble", minerals 0 → 1.
- **Movement into flank position:** round 4, Cog moved to (-2,2) to flank Blightling c, so Brask's next attack showed 95%.
- **Discard check:** I played or ignored cards to see what gets discarded at end of turn; the discard messages were accurate.

## What worked
- The hit chance breakdown in the action list is clear. Each line lists the modifiers, so I could plan around flank and aim.
- Flank bonus and cover were applied as described, and the displayed percentages matched the results.
- Attack range 4 with distance penalty works and is readable.
- The turn order and enemy turns are logged clearly, and reshuffle messages appear when draw piles empty.
- The game ended cleanly with a VICTORY message and no further actions allowed.

## Problems
- **Brace/aim card waste:** Cards are discarded at the end of the turn, and aim lasts only for the current turn. In round 3 Ada had 1 AP left after killing a unit with nothing useful to do, and in round 4 Ada ended with 1 AP unused while holding jab but with no adjacent enemy. There is no hint in the action list that a card can't be used this turn.
- **Hand after reshuffle:** Ada drew "brace, aim" in round 3 with 0 draw pile left, and Brask drew "brace, brace" with no offensive card. Hand composition feels random with a small deck.
- **Attack cost for adjacent units:** An adjacent enemy with 1 HP still costs 2 AP for `attack` while `jab` costs 1 AP and deals 1 dmg. This is by design, but the action text doesn't explain why one would choose attack over jab when the target has low HP.
- **Redundant action text:** "Blightling a" is listed as "Enemy map 'a'", so only the tool text shows names. Fine, but the legend "a = id 4" is only in the legend, not on the unit line.
- **Enemy at 1 HP unreachable:** In round 2, Blightling a stayed at 1 HP for two turns. Cog and Ada both missed or lacked the right range, and the game gives no hint about safe approach hexes.
- **Dead enemies vanish from the state:** After "Blightling b is destroyed", it disappears from the units list entirely, with no "dead" marker. Acceptable, but it makes it harder to track kills.
- **Minerals unused:** The squad gets minerals from mining, but there's no shop or use in this prototype ("no use in this fight yet"), so mining is currently only a side effect.

## Balance
- **Too strong:** Flank (+20) is very strong once two units are adjacent to an enemy. Brask hit 95% most turns. Enemy attacks on squad units ran 75% base, with brace making them 55%.
- **Too weak:** Jab does 1 damage, which is almost never worth an action compared with a 3-damage attack that costs only 1 more AP. Aim costs 1 AP for +20 but the card is discarded if unused.
- **Blightlings:** They hit for 2 at 75% and died fast. They rarely threatened the squad (Ada went to 8/10, Brask to 6/10).
- **Never used:** The climb action and ridges. Cog could climb to (2,1) in round 1 but I never tried it. Mining was used once.

## Fun
- **Interesting:** Setting up flank positions to make a 95% jab or attack. Choosing whether to spend a turn of aim for a 70% shot.
- **Interesting:** Watching enemies move and attack in the log, especially Blightling c stepping next to Brask.
- **Boring:** Long stretches where units had nothing to do, such as Ada in round 3 and Cog's aim/brace cards being wasted in round 4. Enemy turns were quick and predictable, so the fight felt mostly like attack-and-wait.