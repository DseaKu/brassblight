<!-- player 2 | seed 333261153 | ok true | agent turns 35 | 48 s -->
## Result
- Won in round 4: all three Blightlings destroyed, no squad unit lost. The game reported "VICTORY" and no further actions were possible.
- About 35 of the 50 tool calls used. No crashes or internal errors. Two rejected inputs (one illegal move, one off-map move) returned clear messages.
- Actions done: 22 attacks, jabs, and aims across 4 rounds, plus moves, one brace on each of Brask and Ada, and 4 end_turn calls per round.

## What I tried
- Round 1: Ada played aim then attacked Blightling a at range 4 (65% to hit, hit for 3). Cog moved twice and jabbed a. Brask attacked b with a flank (95%) and played brace.
- Round 2: Ada attacked b (95%) and braced. Cog attacked and jabbed a to kill it. Brask attacked b to kill it, then moved with its last AP.
- Round 3: Ada attacked c on a ridge (80% with flank, -15 height) and jabbed it. Cog moved three hexes toward c. Brask attacked and jabbed c.
- Round 4: Ada attacked c to finish it.
- Illegal inputs: `move 5 5` (off the map) was rejected with a clear error. I did not test an attack on an out-of-range target or a move with no AP left.

## What worked
- The HIT CHANCE breakdown in each attack line (base, flank, height, distance, aim) made every roll easy to follow.
- The THREATS section showed each enemy's target and hit chance (e.g. "Blightling c will attack Ada: 90% (height +15)"), which made the choice of target clear.
- Flank was offered only when it was legal, and its text named the other unit already adjacent.
- Flank (+20) on a melee attack made nearly every attack a 95% hit.

## Problems
- **Unplayed cards are discarded even when the unit has no AP left.** Brask was dealt aim and jab in round 2, spent its AP on a move, and the cards were thrown away. Cog discarded brace and aim in round 3 for the same reason. Drawing cards you cannot afford is a dead draw.
- **Minerals have no use.** The state says "no use in this fight yet", and I never mined. A mine costs 1 AP for a mineral that gives nothing. Either the minerals should do something or the mine action should show a reason to use it.
- **Brace is kept until the unit's next turn, but aim is wasted if the attack misses or is not taken.** After Ada played aim in round 1 and attacked, aim was used up. The card text is clear, but the play order (play then attack) is a commitment that needs planning.
- **No way to see a card's effect after it's played.** The hand list still showed "aim" after it was played (before it was discarded). That looked wrong at first.
- **Enemy AP is shown as "AP left: 1 unused, lost"** after an enemy finished its turn. That is clear, but enemies seem to stop early and this is not explained anywhere.
- **Dead-zone of undefined tie rule:** THREATS said Blightling b would attack Ada (10 HP, lowest id) even though Brask had the same HP. The rule is stated, so this is only a note for balance.

## Balance
- Too easy. All 3 enemies (8 HP, 2 damage) died in 4 rounds. The squad took 2 damage in total (Cog 10 to 8, Ada 10 to 8). No squad unit was in real danger.
- Flank (+20) made almost every hit a 95% hit after the first turn. Flank is the strongest tool in the prototype.
- Enemies on a ridge gained +15 to hit, so Blightling c hit Ada 90% of the time. That was the only real threat I saw, and it was only one attack.
- Aim (+20) at range 4 turned 45% into 65%, a good trade for 1 AP.
- Brace was useful when I played it with AP left over, because it stays until the unit's next turn.
- Mine and climb were never used. Climb was not needed, and mining had no payoff.

## Fun
- Most fun: round 3, when Blightling c climbed onto a ridge and I had to decide whether to hit it from Ada's position, Brask's flank, or Cog's approach. The +15/-15 height swing and flank choices made that turn interesting.
- Flanking with Brask in round 1 was satisfying: the flank option appeared, I took it, and the hit went from 75% to 95%.
- Boring: the rounds where Cog walked three hexes to reach an enemy with no attack available. The move-only turns felt slow.
- Boring: the fights ended quickly. A four-round game with no squad losses left little tension.