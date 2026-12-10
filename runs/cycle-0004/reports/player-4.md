<!-- player 4 | seed 468431886 | ok true | agent turns 49 | 67 s -->
## Result
- Played through round 5 (partial). Enemies left: Blightling c (8/8 HP) at (2,2). Blightling a and b are destroyed.
- Squad: Ada 4/10 HP, Brask 2/10, Cog 10/10. I did not finish the fight.
- About 50 tool calls used, which was my budget. I did not see a SESSION OVER message.
- No crashes. Several rejected actions returned clear errors.

## What I tried
- Round 1: Ada moved to (0,-1) and played aim with 2 AP left. That left 1 AP, so she could not attack. She ended with 1 AP unused.
- Tried `attack 4` with 1 AP (rejected, the message gave the AP cost), and `move 0 -1` into Ada's occupied hex (rejected, correctly).
- Cog moved toward the front over several turns. Brask moved out to (3,1) as bait, braced twice, and attacked.
- Round 3: Cog moved to (1,-2), then played aim and jab. The jab hit at 95%, with flank and aim listed.
- Round 4: Ada killed Blightling a with a 3-damage attack. Brask killed Blightling b with an attack.
- Round 5: Ada walked toward c and stopped at (1,1), not adjacent to c. Cog advanced to (2,0).

## What worked
- Hit chance is shown before each action and updates correctly with aim (75 → 95%), flank, and brace (75 → 55%).
- Hit-chance modifiers are shown in the legal action text and in the roll result.
- Enemy turns are run in speed order, and dead units drop out of the turn order.
- Rejected actions name the reason (AP too low, hex occupied).
- The card draw and discard counts are easy to follow.

## Problems
- **Aim wasted by AP planning (round 1, Ada):** I spent 1 AP on aim with 2 AP left, then couldn't afford the 2-AP attack. The UI does not warn that a card's cost can make a later attack unaffordable.
- **Aim is spent on nothing when a turn ends:** aim stays in the hand until used, but the 'aimed' status clears at turn end. Ada kept an aim card and played it later, so this seems fine, but the rule text does not say whether it persists across turns.
- **"flank +20" is never explained:** it appears in the hit-chance text, but the rules panel never says how flanking works. The round 2 Brask attack showed "flank +20" with only Blightling b adjacent, so I could not tell which enemy or ally caused it.
- **Brask's brace status persists oddly:** the status shows "braced" in the state after its turn ends, and the rules say it lasts "until its next turn starts". That's a little confusing when Brask is on the enemy's turn.
- **Movement through allies:** `move 0 -1` into Ada was rejected as occupied, so allies block movement. Passing through them is not allowed, and that is not stated in the rules text.
- **Cards drawn at turn start:** Cog's hand showed "empty" mid-turn with 4 cards in the draw pile. This is expected, but it is easy to misread.
- **Missing info:** the state does not show Blightling attack range or movement. I could only infer that enemies attack from adjacent hexes.
- **Lost AP:** Ada and Cog ended several turns with 1–2 AP unused, and nothing in the planning UI prevents this.

## Balance
- **Blightlings:** 2 damage per hit, and they hit often. Ada took 2 hits in a row (10 → 8 → 6 → 4). Brask went from 10 to 2 in about 4 rounds even while braced.
- **Brace:** 55% enemy hit chance is noticeable, but Brask still took damage. It is only useful if it's played every turn.
- **Aim + attack:** very strong. The 95% hit chance made nearly every aim-backed attack land, while unaided attacks missed once at 75%.
- **Jab:** 1 damage for 1 AP is weak. It was only useful to finish an enemy at 1 HP.
- **Squad vs enemies:** the squad is losing HP faster than it deals damage. Two enemies are dead, but the squad has only 16 HP left across three units.

## Fun
- **Interesting:** killing Blightling b with Brask's attack from the bait position, and the enemy turn order changing after a death.
- **Interesting:** the flank and aim bonuses stacking to 95%, which made the decisions feel meaningful.
- **Boring:** long stretches where Cog walked three hexes just to reach an enemy. Movement feels slow relative to the AP cost.
- **Boring:** brace was just "hit chance −20" with no other choice. Playing it each turn felt like the only sensible option.