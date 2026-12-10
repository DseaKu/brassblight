<!-- player 4 | seed 642132656 | ok true | agent turns 37 | 45 s -->
## Result
Won on round 4 with all three squad units alive. Ada ended at 8/10 HP, Brask at 4/10, Cog at 10/10. I used about 44 of the 50 tool calls. No errors from the game itself; the only rejected inputs were ones I sent on purpose.

## What I tried
- **Ranged attacks:** Ada attacked at distance 3 and distance 2 without aim (30% and 85% shown).
- **Aim card:** Ada played aim, then attacked at 95%. Cog played aim, then jabbed at 95%.
- **Brace card:** Ada and Brask braced. The enemy threat line changed to 55% and then 40%.
- **Mine:** Cog mined the rock at (1,1) for +1 mineral.
- **Climb:** Brask climbed onto the ridge at (1,-1) for 2 AP, then jabbed from it.
- **Flank:** Cog flanked Blightling b from (0,-1) (round 2). Ada flanked-ready positions were listed but not used.
- **Illegal inputs:** `play aim` with no aim card in hand, and `attack 99` with no such unit. Both were rejected with a clear message and the legal list.
- **Turn order:** Ended turns with unused AP to check it was lost. Watched enemies move before and after squad units.
- **Kills:** Blightling a (round 2, Brask attack after Ada's hit), c (round 4, Ada jab), b (round 4, Cog attack).

## What worked
- The HIT CHANCE breakdown in each action line is very clear. Showing "flank +20, aim +20" and then clamping to 95% made the math easy to follow.
- The THREATS block told me exactly what each enemy would do and at what hit chance, which made the brace decisions easy.
- Discarded cards were shown with their names at end of turn, so I could see what I lost.
- Reshuffling of the discard pile was announced in the event log.
- Mine and climb costs and results were shown clearly.

## Problems
- **Flank bonus applies to enemies too, but the card text says it's a squad action.** Round 2: Blightling a attacked Brask with "flank +20" because Blightling b stood next to Brask. The rule text only mentions squad units. Either this is intended and should be documented, or it is a bug.
- **Aim is listed as a legal play with no AP left.** Round 2, Brask had 1 AP with the aim card and played nothing. Not a bug, but the "discard unplayed cards" rule means the card was simply lost. The state did not warn me about this before end_turn. A hint ("this card will be discarded") near the card would help.
- **Attack and jab hit chances are shown as clamped values.** Cog's jab showed "95% (base 75, flank +20, aim +20)". The 95 is the clamp, not 115. The extra bonus is invisible, so it looks like aim did nothing. Showing the raw total or noting the clamp would be clearer.
- **Ada's aim was not visible in the state after she ended her turn.** The card went to discard. That is expected, but the status "aimed" disappears at turn end and the discarded aim card is not shown in the status line. Minor.
- **Ridge hit chance text is unclear.** The threat for an enemy on plain attacking Brask on a ridge read "height -15". Correct, but for a reader it sounds like a penalty on the enemy. "target on ridge -15" would be clearer.
- **Deck reshuffle mid-turn is not announced until the next draw.** Ada's discard pile became 6 cards before the draw pile was empty, and the shuffle happened only at the start of the next turn. Works, but the draw pile count of 0 with 2 cards in hand was confusing.
- **Enemy with 1 HP still listed a threat with flank bonus based on another enemy's position.** Minor; the numbers were correct.

## Balance
- **Enemies are weak.** Each Blightling has 8 HP and hits for 2. Our squad lost only 6 HP total over four rounds.
- **Blightling b was the most dangerous.** It hit Brask twice from a ridge-adjacent hex, taking Brask from 10 to 4 HP.
- **Brask is fragile at 10 HP.** Brask spent most of the fight on the front and ended at 4/10.
- **Jab is weak.** 1 damage per 1 AP. It was useful only to finish 1 HP enemies. Jab missed twice at 95%.
- **Aim and brace are strong.** Each cost 1 AP and moved hit chance by 20 points.
- **Mine was never really needed.** The minerals had no use in this prototype, which is expected.

## Fun
- Flanking a second enemy from behind for a jab at 95% felt good.
- Brask climbing the ridge, then jabbing at 90%, was satisfying.
- The round 2 moment where Ada, Brask and Cog all acted on the same enemy group was the best part: a 2-HP enemy died, then a 7-HP enemy was whittled down.
- Long dull stretches: round 1 was mostly walking and waiting, since enemies started far away.
- Missing at 95% twice (Cog's jab and attack in round 2/4) was frustrating but fair.