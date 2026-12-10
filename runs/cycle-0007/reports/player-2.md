<!-- player 2 | seed 906046488 | ok true | agent turns 48 | 69 s -->
## Result
- Won on round 5 with all three squad units alive. All three Blightlings were destroyed (a in round 2, c in round 4, b in round 5).
- About 48 of the 50 tool calls were used. No errors or rejected actions.
- I did not use `log` or any extra `observe` calls after the first one.

## What I tried
- Ada: aim then attack at range 3 and range 2. Also brace, and a move with 1 AP left over.
- Cog: move plus attack, move plus jab, aim plus attack, and a 1-AP jab with 1 AP left.
- Brask: moves to flank, attacks and jabs against a unit on a ridge, and brace.
- Checked hit-chance output on several attacks. The predicted values matched the rolls.
- Checked turn order across rounds 1 to 5. Enemies acted in their listed slot each round.
- Did not try illegal inputs. I ran out of the call budget first.

## What worked
- The hit-chance breakdown in each attack line (e.g. `95% (base 75, flank +20, distance -20, aim +20)`) makes the modifiers easy to read. The prediction matched every roll.
- Flanking was clear and rewarding. Ada's 95% shot on a 2-HP enemy after Brask stood next to it was a good example.
- `legal actions` lists only what is possible. Brask's jab did not appear when no enemy was adjacent.
- Cards show up in the hand and get discarded when played, with the draw and discard counts visible.
- Victory fired right after the last enemy died, and the game stopped cleanly.

## Problems
- **Ridge height is not explained at the point of use.** Blightling b on a ridge hit Brask for 90% in round 3 (`height +15`). Brask's own attacks against it were at 60% (`height -15`). The rule is in HIT CHANCE, but nothing in the attack line says that the height is why the odds are worse.
- **Hand contents aren't visible when you're deciding.** Brask spent its last AP on `play brace` in round 4 because its hand was `brace, brace` and no jab was available. Nothing warned me before the end of the turn that a 1-AP action was going to be wasted.
- **Dead cards in the hand.** `brace` cards pile up because nothing in the current squad needs them. Cards that don't change the outcome are a mild annoyance.
- **No "cards left in deck" warning.** Ada's draw pile went from 4 to 1 across the fight. I only noticed that because I tracked it.
- **Blightling a stayed in place on round 1.** It moved to (-2,3) but never attacked until round 2. That looks like it was simply out of reach, so it isn't a bug, but the AI's choice wasn't visible in the output.
- **Move-onto-ridge rule is easy to miss.** `climb` costs 2 AP, but several moves into ridge hexes were never listed as `move` options. That was consistent with the rules text, but it cost me a planning step.

## Balance
- **Ada is too strong.** Range 4 with aim and flank gave 85–95% hits. She killed or set up most kills.
- **Blightlings are too weak against a flanked squad.** They rarely pressed the attack. Their 2 damage hits were occasional, and their HP (8) fell fast under focus fire.
- **Brask is weak.** Range 1 with 3 damage meant it rarely hit, especially against a unit on a ridge (60%). Its contribution was mostly positioning and the final kill.
- **Cog's aim/jab hand felt underused.** Its jab did 1 damage. The better use was `aim` + `attack`, which is 2 AP plus a card.

## Fun
- **Interesting:** setting up a flank and then a high-chance shot. A combo such as Brask adjacent, then Ada's aim-boosted shot at 95%, felt good.
- **Interesting:** the ridge turned a fight into a real positional question. Blightling b on the ridge hit hard and was hard to hit back.
- **Boring:** round 4 was a long sequence of single-target chip damage on b. Two misses in a row against 60–80% chances made it drag.
- **Boring:** the end-game was mostly spending AP on the same attack each round, with little to decide.