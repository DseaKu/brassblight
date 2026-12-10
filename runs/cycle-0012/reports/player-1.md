<!-- player 1 | seed 876100334 | ok true | agent turns 37 | 54 s -->
## Result
- Won in round 4. All three Blightlings (a, b, c) were destroyed and the game reported VICTORY.
- About 50 tool calls used, and no errors or rejected actions. The session ended with victory, not SESSION OVER.
- Actions: 4 rounds, about 40 act calls, with Ada, Cog and Brask each taking turns.

## What I tried
- Ada: aim then attack at range 4 (65% hit, distance -30). Aim then melee attack on an adjacent enemy (95%). Attack at range on a scrub target with no aim (40%, miss). Flank move with no AP left.
- Cog: moved, then jab on an adjacent enemy on scrub (50%). Flank onto a free hex next to an enemy (to kill enemy a). Aim then jab (90%). Tried to attack with only 1 AP left; the attack option was correctly missing from the list.
- Brask: flank from (1,0) to (2,1), then jab. Brace at the end of its turn. Aim then attack on scrub (70%).
- Illegal or unusual inputs: none tried, since the tool budget went to playing to victory.
- Not tried: mine, climb onto a ridge, and any use of minerals.

## What worked
- Hit chance breakdown in each action line (base, cover, flank, distance, aim) matched the rules. Example: round 2, Ada "95% (base 75, aim +20)" on an adjacent enemy, which is 75+20 with aim clamped correctly.
- Aim stacks with the attack of the same turn and is spent once the attack is made.
- Flank: round 2, Cog flanked to (0,1) and the attack showed "95% (base 75, flank +20)". Round 1, Brask's flank to (2,1) gave the jab +20.
- THREATS section was very useful. It showed each enemy's target and hit chance before my moves, and the predictions matched the enemy attacks.
- Brace state showed on the unit and expired at the start of its next turn, as the rule says.
- Unplayed cards were discarded at end of turn; the discard-and-reshuffle happened when the draw pile ran out (round 4 "shuffles 6 discarded cards").
- Enemy death removes it from the turn order at once, and the victory message appeared immediately.

## Problems
- **Enemies get the flank bonus too, with no explanation.** The rules say flank is a squad-only action, but enemies stood next to each other and got +20. Example: round 1, Blightling b "attacks Cog: 70% (base 75, cover -25, flank +20)" when Blightling c was adjacent to Cog. Round 3, Blightlings b and c hit Brask at 95% for the same reason. The HIT CHANCE text says "another unit of the attacker's side", which implies this, but the flank action text suggests otherwise. It needs one clear sentence.
- **Hit chance for enemies on a squad unit at 95%** (round 3) made Brask's losses very fast. Nothing in the state tells you the enemy can get that bonus until the threat line shows it.
- **Turn order text is confusing.** After round 1, Blightling a's turn came before Ada's in every round (it has speed 6), so it always moved first. It is correct, but the state does not warn that enemies with higher speed act before the first squad unit each round.
- **Brace text mismatch.** Brace says "until its next turn starts", and it worked. But a braced unit's status line still shows "braced" during enemy turns and the card is discarded at end of turn. That is fine but should be stated.
- **Mineral counter is never explained as useful.** It stayed at 0 because I never mined. The state says "no use in this fight yet", which is honest, but it is noise for now.
- **Round-end discard message is wordy.** "Ada discards the unplayed hand: jab, jab" is clear, but the same info appears in the legal actions line ("unplayed cards discarded"). Both are fine.

## Balance
- **Too strong:** enemy flank bonus. Blightlings stacked on Brask and Cog at 95% and 70% hit, dealing 2 damage per hit. Brask went from 10 to 4 HP in three rounds.
- **Strong:** aim plus a melee attack gave 90–95% hits and killed enemies quickly. Ada's aim-plus-attack on enemy a (65%) and enemy a at 95% carried the early fight.
- **Weak:** jab does 1 damage, and it was used several times when attack would have been better. Enemies with 8 HP took 3–4 hits each.
- **Never used:** mine, climb (ridge), and the minerals. Ada never got into a position that needed a ridge or a rock. Enemies never reached Ada because Brask and Cog stood in front.
- **Enemy threat:** Blightlings focused the closest squad unit (Brask and Cog), never Ada. Ada took no damage the whole fight.

## Fun
- Interesting: the flank choice. Stepping in next to an enemy that a teammate already touched (round 1 Brask, round 2 Cog killing enemy a at 95%) felt like real tactics.
- Interesting: reading the THREATS line and choosing where to stand.
- Boring: the fight was short (4 rounds) and the enemies never reached Ada, so range 4 did most of the work. Most turns were attack, attack, end.
- Boring: 1-damage jabs with 8-HP enemies took several turns to finish off.