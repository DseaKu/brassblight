<!-- player 2 | seed 687652982 | ok true | agent turns 36 | 52 s -->
## Result
- Played about 48 of the 50 tool calls, through round 4 and into the enemy phase of round 4. The session was not declared over.
- Killed Blightling a (round 4). Blightling b is at 2/8 HP and Blightling c is at 8/8.
- Squad: Ada 6/10 (1 AP left, unused), Brask 2/10 (braced), Cog 10/10.
- No crashes. Illegal inputs were rejected with clear messages.

## What I tried
- Round 1: Ada played aim, then moved. I tried `move 2 -1` onto a rock hex and got a clear error. Cog moved and played brace. Brask moved three hexes to flank Blightling b.
- Round 2: Ada played aim and attacked Blightling a on a ridge (80%). Cog played aim and attacked Blightling b with the flank bonus (90%). Brask attacked and jabbed Blightling b and missed both times (70%).
- Round 3: Ada played aim and attacked Blightling a (80%). Cog played aim and attacked Blightling b (90%). Brask attacked b again and missed (70%), then played brace.
- Round 4: Ada attacked Blightling a at 60% and killed it. I also tried `attack 99`, which was rejected with "no living unit has id 99".

## What worked
- Hit-chance breakdown in the action list and in the attack output (for example "80% (base 75, height -15, aim +20)") matched the rules text and made the numbers easy to check.
- Flank (+20) and cover (-25) applied correctly. Aim is consumed on the next attack and does not carry to later turns.
- The action list shows only legal moves and cards, and it updates after each action.
- Turn order follows speed, and the round header lists it.
- Hand and draw/discard counts update after every card play.

## Problems
- **Blightling a attacked from a ridge with no cover.** Ada was on plain and Blightling a was on a ridge, so the "-15" for the attacker on plain should have applied to Ada's attacks, but it did not appear as a penalty in the enemy's hit text. Its attacks showed "90% (base 75, height +15)", which is consistent. Not a bug, but the text does not say the enemy got +15 from high ground. Ada attacking up showed -15, so this part is coherent.
- **Brask's brace is cheap but makes it a sitting target.** Brask had 2 braces in hand and used one; its discard pile grew quickly. I could not see any way to draw a second attack card, so its turns were mostly "move, brace, end".
- **Enemy movement looked odd.** In round 1, Blightling b and c moved next to my units and then ended with 1 AP unused, without attacking. Blightling a in round 2 climbed a ridge with 1 AP left and then ended. The AP-unused text ("1 AP unused, lost") does not say why the enemy did not act.
- **Brask's deck.** Brask started with jab and brace and no attack card. The UNITS block does not show each unit's deck contents, only the hand and pile counts, so I could not tell what was left in the draw pile.
- **Card names vs. actions.** "play jab 5" and "attack 5" both exist. The difference (jab costs 1 AP, 1 damage; attack costs 2 AP, 3 damage) is only in the text, so it is easy to misread.
- **Discard shuffle.** Ada's draw pile went from 4 to 1 while discard grew to 3. The shuffle rule ("when the draw pile is empty") was not triggered during my play, so I could not test it.

## Balance
- **Aim is strong.** Aim (+20) plus a 3-damage attack made Ada and Cog kill-threats each turn. Aim was used every turn and never wasted.
- **Brace is weak for the enemy.** Blightling c still hit Brask at 75% with brace active. Brace only cut 20%.
- **Blightling 2 damage hits are frequent.** Enemies hit at 90–95% when they had flank or height. Brask went from 10 to 2 HP in three rounds with no kills.
- **Brask is the weak unit.** No attack card meant it could only deal 1 damage per AP with jab, and it missed both jabs and one attack.

## Fun
- Flank timing was satisfying: moving Brask next to Blightling b in round 1 turned Cog's and Brask's attacks into 90% hits.
- Ridge fights against Blightling a were tense: it stood on high ground and hit Ada twice from above.
- The last-round kill on Blightling a (60% roll, won at 2 HP) was the most interesting moment.
- Watching enemies walk into flank positions felt like the game was reacting to my moves.