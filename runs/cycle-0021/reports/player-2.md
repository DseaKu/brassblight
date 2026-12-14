<!-- player 2 | seed 137597827 | ok true | agent turns 54 | 160 s -->
## Result

- Rounds played: 19. The run ended in VICTORY at round 19.
- Kills: 3 of 3 required. Blightlings b, d, and f were destroyed.
- Extracted: Brask (round 10, 1 HP) and Ada (round 19, 5 HP).
- Lost: Cog. It was destroyed by the blight in round 18 with 1 HP, before it could reach the landing zone.
- Tool calls used: about 54 of 80. I did not call observe again after the first call. I used the act results for the state.
- Errors: two rejected inputs. Both gave clear messages.

## What I tried

- Scouting with Ada, Brask, and Cog toward the south and east, then the south-west.
- Attacks with Ada, Brask, and Cog. Combinations of aim plus attack, flank plus attack, and attack plus jab.
- Use of brace on Brask (round 4 and round 7) to reduce enemy hit chance.
- Climbing a ridge with Cog (round 4). The height bonus gave Cog 95% against Blightling b in round 5.
- Mining a rock with Ada (round 3). It gave 1 squad mineral.
- Walking Brask to the landing zone and using extract (round 10).
- Illegal inputs: `move 9 9` (off the map) and `go 0 6` (a ridge; go does not climb).
- Waking a dormant Blightling on purpose with `move -6 9`.
- Letting cards discard at end of turn (Cog in rounds 3, 6, 7, and 14).

## What worked

- The action list shows the exact hit chance for each attack. It lists each modifier, for example `flank +10, distance -30`.
- The `[wakes Blightling f]` tag on a move was clear. It warned before a dormant enemy woke.
- The batch stop messages were clear. They stopped when an enemy came into sight or a unit lost HP.
- The HAND NOTE and the discard warnings matched what happened at the end of each turn.
- The RETURN hint in the state gave the nearest landing hex and the order of the extract calls.
- Ridge height and scrub cover changed the hit chances as the rules said.

## Problems

1. **Blind search.** After round 9, the SIGNS line was empty for most turns. The squad walked about 10 rounds to find the last Blightlings. The state gave no hint of where the hidden enemies were.
2. **Blight timing hides the danger.** At 12, each unit loses 1 HP per turn. Cog was at 2 HP when it still had about 7 hexes to walk. No warning said it would die before it arrived. The RETURN hint gives only the route, not the turns left.
3. **Wasted cards and AP.** Aim played with 1 AP left has no use. Aim lasts only "in this turn". Cards in hand are discarded at end of turn when an awake enemy is in sight. This pushes the player to spend AP on cards that cannot help.
4. **Minerals have no use.** The state says "no use in this fight yet". Mining costs 1 AP and gives 1 mineral. The player has no reason to mine.
5. **Stale-looking SIGNS.** In round 5, the SIGNS line still showed "SW, 4-6 hexes" after the unit moved. It was not clear whether the sign was new or old.
6. **Path choice of go.** `go 2 4` from (2, 0) took a route through (1, -1) and (2, -1), not the direct route. This is valid but not obvious.
7. **Draw pile empty messages.** Several turns showed "piles: draw 0". The reshuffle message appeared only when the next draw happened. This is correct but easy to miss.

## Balance

- **Blightling attacks are strong.** Enemies hit 75% for 3 damage. Brask fell from 10 to 1 HP in about four enemy turns.
- **Blightling HP is high.** A 12 HP enemy needs four hits from a 3-damage unit. Most kills took 3 to 4 attacks.
- **Aim plus attack is the best action.** It costs 3 AP and gives 80% to 95%. Ada used it on almost every turn.
- **Jab is weak.** It does 1 damage. It was used only to finish a target or add damage with 1 AP left.
- **Brace is useful.** It reduced enemy hit chance from 75% to 55% on Brask in round 7.
- **Never used:** climb by Ada, and the flank card alone without an attack.

## Fun

- **Fun:** the ridge kill in round 5. Cog on a ridge hit Blightling b at 95% for the kill. The height rule felt clear and rewarding.
- **Fun:** the flank in round 14. Ada moved to a second side of Blightling f and gained +10. The combined hit chance made the choice matter.
- **Tense:** the blight at 12. Each HP loss forced a choice between finishing an enemy and getting a unit home.
- **Boring:** rounds 8 to 13. The squad walked to find hidden enemies with no sign. Few choices were made in these turns.
- **Boring:** the long walk home for Ada from the south-west. It took 3 turns with no attack possible.