<!-- player 1 | seed 505124635 | ok true | agent turns 34 | 48 s -->
## Result
Won on round 4. All three Blightlings (a, b, c) destroyed, no squad losses (Ada 10/10, Cog 10/10, Brask 6/10). Used about 33 of 50 tool calls. No crashes or error responses.

## What I tried
- Ada: move onto scrub, then aim, then jab (95% hit with aim). Round 2: attack (2 AP) on a. Round 3: attack (2 AP) on c. Also brace.
- Cog: two moves then jab from flank (95%). Round 2 and 3: attack (2 AP) on a and b. Round 4: attack on b.
- Brask: three moves, jab (95%, flank). Round 2: attack on b, brace. Round 4: attack on c for the final kill.
- Checked `actions` before each step, and checked that a jab disappears from the list once it leaves the hand.

## What worked
- Hit chances were shown clearly per action: "95% to hit (base 75, flank +20)", and cover showed up in enemy attack text ("cover -25").
- Turn order, enemy turns and the victory message were all clear.
- Dead enemies drop out of the turn order immediately.
- Hand/draw/discard counts were accurate and easy to follow.

## Problems
- **My own mistake, but a usability issue:** in round 3 I sent two `end_turn` calls in one batch. The first ended Cog's turn, the second ended Brask's turn while Brask still had 3 AP. Brask lost all 3 AP without acting. The game asked no confirmation and the end-turn text does not warn about unused AP for a card-less hand. (Brask's actual loss was the "3 AP unused, lost" line in the output.)
- **Hand carry-over is unclear:** Cog and Brask kept two `aim` (or `brace`) cards for several turns with no way to use them efficiently, and the draw rule ("draws up to 2") makes a full hand with an unplayable card stick around. The rules text does not say whether unused cards are kept or discarded at end of turn.
- **Cards get discarded after use with no visible reshuffle:** Ada's draw pile hit 0 in round 4 with 4 cards in discard, and nothing in the state says when discard returns to draw.
- **Aim is wasted if no attack follows:** Ada played aim in round 2 with no adjacent target left to attack, and it was lost. The UI offered it as a legal play with no warning.
- **Jab vs attack is not explained:** jab costs 1 AP for 1 damage; attack costs 2 AP for 3 damage. The choice looks obvious but the AP trade-off is not stated anywhere.
- **Blightlings never attacked from range or moved intelligently:** in round 1 Blightling a walked into melee with Ada and stayed adjacent. Not a bug, but it suggests enemies have no retreat or focus logic.
- Turn-order text for the enemy's own move ("Blightling b moves to (-2, 4). AP left: 2") is fine, but the scrub cover text on Ada's attack ("cover -25") only appeared on enemy attacks; my own attacks on enemies standing in scrub were never shown with cover, so I could not test whether cover applies to the squad's attacks.

## Balance
- The squad is very strong against this enemy set: flank (+20) made nearly every attack 95%, and every enemy died within 4 rounds without a single squad unit lost.
- Blightlings hit for 2 and missed 2 of 4 attacks, so they never threatened anyone seriously.
- Brace was never tested against a decisive hit, so its value is unknown.
- Aim was used on jabs only (1 damage), so it looked low value on a 3-damage attack.

## Fun
- Flanking and stacking damage with attack + jab on the same target was satisfying.
- Killing enemies in turn order, with the finishing hit in round 4, was clear and quick.
- The lack of a real threat made the fight feel like a checklist; the monsters never forced a decision about position or cards.