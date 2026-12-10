<!-- player 4 | seed 839407585 | ok true | agent turns 33 | 42 s -->
## Result
Won on round 4. All three Blightlings destroyed; the squad lost no units. I made 37 tool calls, with no crashes or rule violations. Two of those calls were deliberate illegal inputs and one was a mistake of mine. Squad HP at the end: Ada 10/10, Brask 8/10, Cog 8/10.

## What I tried
- **Aim + attack (Ada, R1):** played aim, then attacked Blightling a. The hit chance went from 85% to 95%, which shows the +20 clamp at work.
- **Aim + attack (Cog, R1):** same combo, 95% hit.
- **Flank (Brask, R1):** `flank 0 2` through scrub, then attacked a. Flank bonus applied (95%).
- **Flank (Ada, R3):** `flank 1 -2` to reach c, then attacked for 95%.
- **Attacks at long range (Ada, R2):** attacked c at distance 2 (65%, missed) and b at distance 4 (20% in the preview, not taken).
- **Illegal inputs:** `attack 6` with 1 AP (Ada, R2) and `play jab 6` with no jab in hand (Cog, R3). Both were rejected with clear messages and a legal-actions list.
- **Movement (Cog, R2):** two steps toward c, then jab at 75%. Also saw a `mine` option appear for a rock.
- **Brace (Cog, R3):** braced after having no AP to finish c. The threat line then changed from 75% to 55% for Cog.
- **Full deck cycle (Ada, R4):** the draw pile ran out and reshuffled correctly. Killed c with a jab.

## What worked
- Hit-chance breakdown in the action list is very clear. Each modifier is listed, which made decisions easy.
- Flank and aim stack correctly and clamp at 95%.
- The THREATS section updated after every move. It correctly predicted which unit an enemy would hit.
- Error messages for illegal actions are precise and include the legal list.
- Reshuffle message ("shuffles 6 discarded cards into a new draw pile") is clear.

## Problems
- **Unused cards are thrown away silently at turn end.** Ada held `aim, aim` in R3 and had 2 AP left after flanking. The end-turn text says "unplayed cards discarded", but the player has no reason to keep AP for later. Cards that matter (aim) get wasted when AP runs out.
- **Aim is only useful if you have AP for the attack after it.** In R2 Ada had 1 AP after a 2-AP attack and was stuck with `brace, jab` in hand. Hand contents at the start of a turn are random, so this is more frustrating than strategic.
- **Event log lists AP for enemies after they've acted.** E.g. "Blightling b ends the turn (1 AP unused, lost)". It is fine, but enemy AP usage is not shown in the state summary.
- **Round 1 has a confusing turn-order display.** The header lists Blightling a first, but `a` had already acted before Ada's first turn. This is probably correct, but the reader can't tell where the enemy's turn starts.
- **The state text for a dead unit is not the same as the one for an alive unit.** After a dies, the turn order line drops `a`, which is fine, but no "destroyed" note appears in the UNITS list.
- **Hit chance in the actions list uses "aim +20" for the attack as the current aim state, but the same shows up in the jab line too.** It is consistent, but one could expect jab to show "adjacent" distance info.
- **Brace status shows "braced" with no duration.** The rule text says "until its next turn starts", but the state shows only "braced". The player must remember when it expires.
- **The squad can't see enemy AP or hit chance on the enemy's next turn beyond THREATS.** Not a bug, but the threat line only shows the first target, not the full plan.

## Balance
- **Too strong:** Aim (+20) combined with flank (+20) gives 95% almost every time. Nearly every attack hit. Enemies were killed with only 2–3 attacks total in the whole game.
- **Too weak:** Blightlings deal 2 damage and only attacked twice in four rounds. They were mostly walking. Their threat to the squad was minimal. Only one attack from c on Cog (2 damage) and one from b on Brask (2 damage) in the entire game.
- **Never used:** Mine (I saw it but didn't use it; no minerals had any effect). Climb (never tried, but the option was present).
- **Distance penalty:** Ada's long-range attacks at distance 2–4 are much weaker (65%, 20%). Range 4 is effectively only useful at close distance.

## Fun
- **Interesting:** Setting up flank and aim combos to make kills; the feeling of "bait then punish" with Brask's flank.
- **Interesting:** The THREATS line made the enemy AI's choices readable. Watching c switch from Cog to Ada when Cog braced was satisfying.
- **Boring:** Once enemies were at low HP, every turn was the same: aim/flank, attack, end turn. The game is over in four rounds, with little room to make choices.
- **Boring:** Enemies walk into the squad with no ability to hit hard or flank. Enemy turns are nearly passive.