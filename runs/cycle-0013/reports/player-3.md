<!-- player 3 | seed 670948209 | ok true | agent turns 32 | 44 s -->
## Result
- Won in round 4. All three Blightlings (a, b, c) were destroyed, and the game reported VICTORY with no further actions possible.
- About 38 of the 50 tool calls were used. No errors or rejected actions occurred.
- I did not deliberately test illegal or malformed inputs, so that part of the brief is not covered.

## What I tried
- **Aim then attack (Ada, R1):** aim, then attack 4 at distance 2. Hit chance went 70% → 90%. Hit for 3.
- **Attack then jab (Cog, R1):** attack 4 (60%, hit for 3), then jab 4 (60%, missed).
- **Flank then attack (Brask, R1):** flank 0 2, then attack 4 at 80% (flank +20 plus ridge -15). Killed Blightling a.
- **Flank then attack (Cog, R3):** flank -1 0, then attack 5 at 95%.
- **Attack plus jab (Ada R2, Cog R2):** attack 6 at 95% (flank), then jab 6 at 95%, which killed Blightling c's remaining HP over two turns.
- **Mine (Brask, R2 and R3):** mined rock 1 2 for +1 mineral, then mined rock 1 -1 for +1 mineral, then moved into the cleared hex.
- **Movement and ending turns:** multi-step moves, ending a turn with AP unspent, and ending with unplayed cards in hand.
- **Ridge climb:** the legal list offered `climb -1 2` to Cog in R2, but I did not take it.

## What worked
- Hit-chance breakdowns in the action list were accurate. Each modifier (flank, aim, height, cover, distance) matched the figure shown on the attack.
- Flank and aim stacked correctly, for example flank +20 plus aim +20 on Ada's attack from distance 3.
- The deck cycle worked. Ada's draw pile ran out in R3 and the discard pile was reshuffled at the start of R4 with a clear event line.
- The turn order was shown each round, and enemies' moves were visible in the event log.
- Mining gave minerals, and the rock became passable scrub as described.

## Problems
- **Brask's flank does not show the flanking unit's position clearly.** The text says "already next to it: Cog [3]" for a flank that needed Cog adjacent. This works, but it is easy to misread which hex is the flank point.
- **The THREATS line can be stale in round 1.** Blightling a was shown as going to attack Cog at 90%. It did act first in round 1, but the state gave no clue that the enemy would be moving before my turn. A "acts before you" note would help.
- **Enemy AP is wasted.** Blightling b ended round 2 with "1 AP unused, lost" after walking. Its 2-AP attack was out of reach, so no problem there, but the message does not say why it stopped.
- **Brask ended a turn with 1 AP unused and discarded aim and brace.** Nothing in the action list warned that the hand is discarded, so the wasted cards were not obvious until the end of the turn. The end_turn text does say "unplayed cards discarded", which helps only if you read it.
- **Minerals have no use.** The state says "no use in this fight yet" after 2 minerals. Mining is a real choice with no visible payoff.
- **Brask could not reach the fight in time.** Its speed of 3 and the rock/scrub layout kept it out of the first two rounds of combat. The map gives little reason to position it early.

## Balance
- **Enemies are far too weak.** Blightlings do 2 damage and have 8 HP. The squad took 2 damage in total across four rounds. Their hit chance on Ada was 75%, but they rarely got to attack.
- **Enemies never reached Brask or Cog.** Only Ada took damage.
- **Brask's flank-and-attack was the strongest play.** It killed Blightling a in one turn from a standing start.
- **Aim is strong.** It made a 75% attack 95%, which is almost guaranteed. Jab (1 damage) is weak by comparison and was rarely the right choice.
- **Brace was never used.** The enemies never threatened a unit enough to make it worth the card.

## Fun
- **Interesting:** flank-plus-attack decisions. Choosing between flanking and aiming, and seeing the hit chance change, made each turn feel meaningful.
- **Interesting:** the ridge and rock terrain. Blightling a standing on a ridge gave my attacks -15, and I could see the trade-off.
- **Boring:** the fight was short and one-sided. With enemies this weak, the outcome was never in doubt after round 1, and the rounds 3–4 mop-up was just repeated attacks.
- **Boring:** the hand cycle wasted cards. Unused jab and brace were discarded almost every turn, so decisions felt like a lottery of what was drawn.