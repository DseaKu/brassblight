<!-- player 4 | seed 996524485 | ok true | agent turns 35 | 51 s -->
## Result
- Played through Rounds 1 to 4, stopping at the tool-call limit with Brask still active in Round 4 (3 AP unspent, no action taken).
- Killed Blightling a (round 2) and Blightling c (round 3). Blightling b was left at 1/8 HP.
- Squad status at the stop: Ada 8/10, Brask 10/10, Cog 4/10. No rejected inputs besides one deliberate off-map test. The game did not end and no SESSION OVER message appeared.

## What I tried
- Attacks, jabs, moves, and aim (Ada, Cog, Brask), including the attack and jab options on the same target.
- Illegal input: `move 5 5` (off the map). It was rejected with a clear message and the legal list.
- Moving through an ally: Ada tried to reach a hex on the far side of Brask and Cog. The move list only offered free hexes, so allies block movement.
- Using aim before an attack (Cog, round 3).
- Leaving AP unspent on purpose (Ada, round 3) when no legal action fit.

## What worked
- Hit-chance text is clear and shows the modifiers used in each roll (for example "95% to hit (base 75, flank +20)" and "50% to hit (base 75, cover -25)").
- Flank and cover applied correctly in the events.
- The legal-action list correctly excluded attacks on enemies that were not adjacent.
- Turn order was shown each round, and defeated enemies were removed from it.
- Enemies moved and attacked on their own turns, and their events appeared in the log.

## Problems
- **Ada, round 3:** After attacking Blightling c (1/8 HP left), Ada had 1 AP and only aim and brace in hand. Neither could finish the kill, so 1 AP was lost. Nothing in the state warns that the hand cannot finish the target.
- **Cards and AP at the turn start:** Each unit draws 2 cards, but the hands showed as "brace" or "aim" alone for several turns. The draw pile count dropped, but I could not tell whether draws were random or whether discards were being reshuffled. The state does not say when a reshuffle happens.
- **Cards kept after use:** Cog's `aim` was spent on an attack in round 3, but the discard count shown in the state did not visibly match the card played. This is hard to check from the text alone.
- **Enemy AP:** The enemy turn events list "AP left: 1" and "1 AP unused, lost" for Blightling b and c, but the enemies have no visible card or action set. It is unclear what the leftover AP was meant for.
- **Turn order text:** The header says "Turn order this round" but does not say when a unit killed mid-round is removed from it. It was correct, but the rule is not stated.

## Balance
- **Attacks vs jabs:** A 2 AP attack for 3 damage was clearly better than jab (1 AP, 1 damage) per AP. Jabs only made sense to finish off a unit with 1 to 2 HP.
- **Flank:** +20 from an adjacent ally turned many 75% attacks into 95% hits. Positioning two squad units on one target was the strongest play in this session.
- **Cover:** Blightling b hit Cog on scrub at 50% and hit Ada on plain at 95% (flank). Cover was felt, but the flank bonus was larger.
- **Enemies:** Each blightling did 2 damage per hit and had 8 HP. The enemies were weak against three squad units. Blightling b landed 2 hits on Cog, leaving Cog at 4/10. It was the only enemy to hit reliably.
- **Aim:** Aim (1 AP) plus attack (2 AP) gave 95% for 3 damage, but it missed on a 95% roll. Aim is only good in the same turn, so it is cheap but narrow.
- **Brace:** Brace was never tested because no enemy target made it useful.

## Fun
- The flank bonus made positioning matter. When Ada and Cog stood side by side, each hit felt like a plan working.
- The kill on Blightling a (round 2) took three different attacks from two units. That gave a satisfying sequence.
- Ridges and climbing were not reached. Nothing in this session tested high ground, so I cannot judge that part of the game.
- The dull moments were the long walks. Units could not pass through allies, so moving to the far side of a group cost several turns.