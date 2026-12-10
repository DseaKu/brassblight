<!-- player 3 | seed 342088730 | ok true | agent turns 35 | 50 s -->
## Result
- Won in round 4 by destroying all three Blightlings (a, b, c). The game reported VICTORY and no more actions were possible.
- About 43 tool calls used, 0 errors from the game itself. Four rejected inputs were my own deliberate tests or mistakes.
- Squad at the end: Ada 10/10, Brask 6/10, Cog 8/10. Nobody was lost.

## What I tried
- Round 1: Ada played aim, then attacked Blightling a (95% hit, 3 damage). Cog moved onto scrub and attacked a with a flank bonus (95%).
- Round 1: Brask had no attack in range, so I moved it twice and ended the turn. I also tried an illegal move onto an occupied hex (rejected).
- Round 2: Ada killed a with a flank attack. Ada tried `attack 5` from two hexes away (rejected). Cog played aim then attacked c (95%). Brask attacked b (75%).
- Round 3: Ada moved two hexes toward b but had only 1 AP left and tried `attack 5` (rejected, correctly). Cog and Brask attacked from flank positions.
- Round 4: Ada killed b (flank, 95%). Cog killed c (75%) for the win.
- I did not use brace or jab on enemies, and I never reached the ridge/climb mechanics.

## What worked
- Hit chance breakdown in the action list was accurate every time: 75 base, 95 with aim or flank, 50 when the target stood on scrub (cover -25).
- Rejections were clear. The error text named the cause (adjacency, AP shortage, occupied hex) and listed legal actions.
- Each enemy's HP was visible after each hit, so combat was easy to track.
- The turn order and event log matched the state, including enemy moves.

## Problems
- **Round 1, Blightling a did not act** after being damaged, and it had no turn event at all in round 1 after my attack. This may be correct (it had already spent its AP), but the log does not say it skipped.
- **Aim is lost after one attack.** Playing aim then attacking a single target is fine, but a unit that cannot reach an enemy this turn keeps the card in hand with no useful way to save the bonus. Not a bug, but worth a note.
- **Cover is shown only on the target**: "cover -25 if target on scrub" was clear. However, Cog stood on scrub during its own attack without any note about whether that matters for defense. Enemy attack on Cog showed "50% to hit (base 75, cover -25)", so defense cover works.
- **Hand display:** after Cog played aim, the hand shows only brace. The discard count rose by 1, and aim was not visible anywhere afterward. This is consistent, but the UI does not show the aim card as "used" for the rest of the turn.
- **Round 3 AP trap:** Ada moved two hexes to a flank spot with 1 AP left, then could not attack. The actions list showed the right options, but I had no way to plan this without trial. A "reachable attack after moves" hint would help.
- **Unit HP display:** Brask's hand showed "brace, brace" in every turn, and draw pile sizes changed without any explanation of the draw rule.

## Balance
- The enemies were weak. Blightlings hit for 2 and missed or landed 2 damage about half the time. The squad never dropped below 6 HP.
- Flank (+20) was the strongest tool. Almost every kill came with a flank bonus.
- Cards (aim, brace) were used once and gave a clear, large effect. Brace was never used, so its value is untested.
- Overall too easy: a 3-vs-3 fight ended in 4 rounds with no squad loss.

## Fun
- The flank mechanic created good choices: Cog moving to scrub next to Ada to set up Ada's hit and its own flank.
- Choosing whether to save AP for next turn versus spend it was tense, mainly in round 3.
- Repeated flank kills felt rote. Enemies with no real threat made the fight feel like cleanup after round 2.
- The map had ridges and rock, but none of the enemies ever reached one. I could not test the height system at all.