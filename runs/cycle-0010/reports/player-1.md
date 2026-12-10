<!-- player 1 | seed 561616042 | ok true | agent turns 39 | 55 s -->
## Result
- Played 4 full rounds (round 4 is still in progress; Brask had 3 AP unused when I stopped).
- About 50 tool calls used, so I stopped at the budget. No SESSION OVER message appeared.
- Squad: Ada 6/10, Cog 4/10, Brask 8/10, all alive. Enemies: Blightling b destroyed; Blightling a 1/8 HP; Blightling c 4/8 HP.
- No errors or rejected actions.

## What I tried
- **Aim and attack (R1, Ada):** `play aim`, then `attack 4` at distance 4. Hit chance showed 40%; the roll (49) missed.
- **Move and jab (R1, Brask):** two moves to reach Blightling b, then `play jab 5` at 75%; hit for 1.
- **Attacks with flank (R2, Ada):** `attack 5` at 75% (flank +20, distance -20); hit for 3.
- **Mine (R2, Ada):** `mine -1 0` with the leftover AP; squad minerals went 0 → 1.
- **Aim plus attack (R2, Cog and Brask):** Cog aim + attack 4 at 70%, hit for 3. Brask aim + attack 5 at 95%, hit for 3.
- **Jab on the last AP (R3, Ada and Cog):** `play jab 6` and `play jab 4`, both hit for 1.
- **Brace (R4, Ada):** `play brace` at 0 AP left, after an attack.
- **Movement chains:** multi-hex moves for Cog and Brask, including one move to an adjacent hex that left Brask with 0 AP and no legal jab.
- **Flank listing (R2, Cog):** checked the `flank -3 4` option and its text.
- Not tried: climb, the `flank` action itself, illegal inputs (out-of-range attacks, moves onto occupied hexes).

## What worked
- The `actions` list is clear: it shows the hit-chance breakdown (base, cover, flank, distance, aim) per target.
- Hit-chance math matched the stated modifiers in every case I checked (for example, 75 base +20 flank -20 distance = 75; 75 base +20 aim = 95).
- Aim plus attack is a clear, readable combo, and the 3-AP cost is shown.
- Enemy turns and the log output are readable and complete.

## Problems
- **Wasted cards at turn end:** unplayed cards are discarded every turn (for example Ada's `aim` in R3 and R4, and Brask's `brace` and `jab` in R3). Hands often hold 2 cards with only 1 AP spare, so one card is lost each turn. This is by design, but there's no hint in the state about it.
- **Flank listing is confusing:** "flank 1 -1" was offered to Brask when Ada already stood next to Blightling c. The flank text says "already next to it: Ada [1]" but still lists the option. It is unclear whether two units next to the target are needed.
- **Cover shown as a hit-chance modifier only:** "attack 4" at distance 4 shows "cover -25" for a target on scrub. But the rule text says the scrub bonus is "-25% to hit a unit on it", and the 40% figure matched that. Fine, but the modifier list in the state (HIT CHANCE) says "cover -25 if the target stands on scrub" with no note that it applies to any attacker.
- **Deck cycling is hidden:** the draw pile reached 0 in R3, and the reshuffle happened at the start of the next draw ("Ada shuffles 6 discarded cards"). The state shows counts, but not that a reshuffle is coming.
- **Attack range vs. adjacency wording:** the `attack` list for melee units (Cog, Brask) says "distance 1", while Ada's shows distances up to 4. This is consistent, just verbose.
- **Enemy first-turn behavior:** Blightling a moved to (-4,2) and then attacked the adjacent Cog in R2, but in R1 it was not yet adjacent. Clear enough.

## Balance
- **Enemies hit hard relative to their HP:** Blightling a and c hit for 2 on almost every roll (75%). Ada went from 10 → 6 HP and Cog from 10 → 4 HP over 3 rounds, with no kills yet on a and c.
- **Ada's range is strong:** range 4 gave her clean shots while squad members closed in.
- **Brask's jab at 75% for 1 damage is weak;** his attack (3 damage) costs 2 AP but he rarely got the chance.
- **Flank bonus (+20) is very strong:** Ada's attack on b at flank 75% (distance 3) was the most efficient move I saw.
- **Aim is the best use of a card:** +20 turned 50% into 70% and 75% into 95%.
- **Never used:** climb (2 AP onto a ridge), the `flank` action on my own initiative (it appeared in lists but I did not take it), and `brace` as a defensive tool (I used it once, too late to matter).

## Fun
- **Interesting:** choosing between aim-then-attack (3 AP, reliable) and two moves to flank. The flank bonus made the squad feel like it coordinated.
- **Interesting:** Blightling b went from 8 HP to 0 over three turns, with Brask's jab, Brask's aim-attack, and Ada's flank attack all contributing. That turn-by-turn progress felt good.
- **Boring:** repeated end-turn with nothing to do after an attack used 2 of 3 AP. Extra AP (1 point) often had no good use, so it was simply lost.
- **Boring:** no environmental pressure. The map has many rocks, rubble and ridges, but in four rounds nothing forced positioning, and climb never came up.