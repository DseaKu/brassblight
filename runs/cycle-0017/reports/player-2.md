<!-- player 2 | seed 321498958 | ok true | agent turns 34 | 39 s -->
## Result
- Played through round 4 of the run and stopped at about 47 of the 50 tool calls. The session was not over: no squad unit died, no extraction happened, and 0 of the 3 required kills were made.
- Actions: about 40 moves/climbs, 4 jabs, 1 attack, and 1 brace card played. No rule-level errors came from the game. The only rejected inputs were my own: `move 0 -5` (not adjacent) and `move 1 -4` (rock), and both were rejected with clear messages.
- Blightling f [9] was hit down to 7/12 HP, and Cog was hit down to 7/10. Ada never got in range of anything.

## What I tried
- Round 1: Ada moved 1 hex, then climbed onto the ridge at (1,-2) to test height. Cog walked south 3 hexes. Brask moved 1 hex.
- Round 2: Ada went north over ridges to (2,-4). Cog ran south to (0,6), which woke Blightling f at distance 4.
- Round 3: Cog stepped to (0,7) and jabbed f twice (both hit, 1 damage each). Brask walked to (0,4). Ada moved toward the fight.
- Round 4: Cog attacked f for 3 damage (hit) and played brace. Ada and Brask moved closer.
- Illegal inputs: out-of-range move and move onto rock. Both were rejected with the legal action list.

## What worked
- Legal-action lists and the THREATS section were accurate. Example: round 3 THREATS said f would attack Cog at 75%, and the attack came as 75% with 3 damage. After brace, THREATS updated to 55% (base 75, brace -20).
- Hit chances matched the stated formula. Attacks on scrub and on ridge were shown with their modifiers.
- Dormancy worked. f woke when Cog came within 4 hexes, and the event log said so ("notices the squad and starts hunting").
- Enemy turns ran automatically after the last AP was spent, and the event log was clear.
- Jab and attack from the same unit both worked, and the card-vs-attack difference (1 AP vs 2 AP) was easy to read.

## Problems
- **Ada's 3 AP spend in round 1 was wasteful.** A climb costs 2 AP and ends the turn for Ada, so the unit simply sat on the ridge doing nothing else. Not a bug, but it is easy to misread.
- **Discard accounting is confusing.** Observe reports "draw 4, discard 0" at the start of a turn, but after a shuffle the numbers jumped (e.g. round 4 for Ada: "shuffles 6 discarded cards"). A player cannot tell from the state when the shuffle happens.
- **Cards are discarded automatically at end of turn**, even unused ones (round 1 Ada: jab and brace lost; round 3 Cog: jab, jab with one unused). There is no way to hold a card, and this is a major source of wasted draws. Expected by design, but the state text does not warn about it until the end.
- **Grid text is hard to read.** Several rows drift in column alignment (e.g. r=-3 row in round 1 vs round 2). The unit "1" appears to shift between rows when I count columns by eye. Using the JSON positions was the only reliable way.
- **No time-limit or round cap is shown.** The header does not say how many rounds the run allows.
- **Enemy speed 2 vs squad speed 3-5** was not stated anywhere in the rules text; I had to infer it from the UNITS line.

## Balance
- Blightling f (12 HP, 3 dmg, 75% hit on the squad) hit hard. It took 3 jabs/attacks from Cog to drop 5 HP, while Cog took 3 damage per enemy turn at 75%. One-on-one, the enemy is ahead in trading.
- Jab (1 dmg for 1 AP) is weak next to an attack (3 dmg for 2 AP). Cards seem poor value. A jab that hits for 1 is hardly worth a card slot.
- Brace (-20 to hit against the unit) reduced the enemy's chance from 75% to 55%. That is a meaningful defense for 1 AP.
- Ada (range 4) had no targets for four rounds. The map is large and enemies are far away, so the ranged unit spends most turns walking.

## Fun
- Boring: most of the four rounds were walking with no enemy in sight. The first enemy appeared only in round 2 and was 9+ hexes from the landing zone.
- Interesting: the dormant wake-up moment (Cog entering range 4 and the Blightling starting to hunt). The brace/to-hit change in THREATS made the choice to brace feel meaningful.
- Interesting: the terrain (scrub cover, ridge height bonus) created real decisions, such as whether to climb for +15 to hit.