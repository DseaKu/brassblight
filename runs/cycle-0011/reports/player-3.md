<!-- player 3 | seed 987696908 | ok true | agent turns 40 | 46 s -->
## Result
- Won: all three Blightlings destroyed in round 5, with all three squad units alive (Ada 10/10, Brask 8/10, Cog 6/10).
- About 48 tool calls used. Actions: 1 illegal attack (1 AP, not enough), 1 illegal jab from 1 AP, 1 illegal jab by Brask (no jab card), plus roughly 30 legal attacks, moves, cards, climbs and end_turns.
- No crashes or hung states.

## What I tried
- Ada: attack at range 4 (R1 attack on Blightling a at 85% with flank), aim then attack (R2 on c, 75%), aim then attack (R4 on b, 80%), and aim then attack to finish b (R5, 80%).
- Cog: attack + jab combo to 4 total damage (R1), a move-then-attack (R2, missed at 75%), brace while adjacent to b (R3), attack + jab (R4).
- Brask: jab to finish a (R1, 95% with flank), move-then-attack using flank (R2, 95%), and a climb to ridge (-1,2) next to b (R4).
- Illegal inputs: `attack 4` with 1 AP, `play jab 4` at distance 2, `play jab 5` when Brask held only aim/brace.
- Read the actions list, THREATS and HIT CHANCE breakdowns after each step.

## What worked
- Hit-chance breakdowns in every attack line (base, flank, distance, cover, aim, height) made the odds easy to check.
- Flank options were offered and applied correctly: the Brask flank on c and Brask's own flank option on b.
- THREATS lines were accurate. The brace check showed "55% (brace -20)" as expected.
- Illegal actions returned clear errors with the legal action list.
- The discard/reshuffle cycle worked: "Ada shuffles 6 discarded cards into a new draw pile" in R4.

## Problems
- **Ada's aim vs. her turn:** Round 1, Ada had 1 AP and a hand of jab and aim. Both were discarded at end of turn with nothing done. That is a dead turn with no clear way to use the cards. Probably intended, but there is no hint.
- **Attack AP is quiet:** the flank listing says "flank +20 if another unit ... stands next to", but the attack line for Ada in R4 on b still showed "60% ... flank +20" when Brask was at (-1,2) not adjacent. I could not confirm that flank came from Brask; the breakdown listed flank in the number. Worth checking whether the flank bonus is computed correctly for ranged attacks from non-adjacent allies.
- **Brask's hand after climb:** Brask climbed to the ridge (-1,2) and then had 1 AP with aim/brace in hand. Nothing else could be used. The planner shows `climb` at 2 AP but no note that a 3-AP turn is needed to attack after a climb.
- **Card draw timing:** Cog, Ada and Brask each draw 2 at the start of their turn. A unit with an empty hand at the start of its turn (e.g. Brask R1 showed "draw jab, aim") is fine, but there is no visible draw pile size for hidden cards. The observe output shows counts only.
- **"Cog's turn" after end_turn:** Cog ended R1 with unused AP and the log says "(all AP used)" even when AP was 0 after jab. Harmless, but the wording could say "3 AP spent" instead.
- **Blightling AP:** enemies show "AP left: 1" or "AP left: 2" in logs with "(1 AP unused, lost)". Fine, but the enemy AP is never used for anything. Enemies use 2 AP per attack but the log shows movement chains; reading the log is slow.
- **Missing info:** the THREATS section does not show the enemy's flank or its movement target when it "walks toward the nearest squad unit". For b in R2 the state said it "walks toward" but it then climbed onto a ridge. Could show the planned path.

## Balance
- Blightlings are weak: 8 HP and 2 damage. The squad never lost HP beyond 4 total across the whole fight.
- Cog took the most damage (4 HP lost to b and c). Brask and Ada were barely hit.
- Brace on Cog in R3 lowered b's hit chance from 75% to 55%. Useful, but b still hit for 2 next turn anyway.
- Aim is strong: +20 is worth 1 AP. Used it three times for kills.
- Jab (1 dmg) was useful for finishing blows only.
- Mineral and mining never mattered; I never mined a rock. Nothing spends minerals yet.
- Climb (2 AP) is rarely worth it in a 3-AP turn. Only Brask used it, and the ridge gave no immediate payoff.

## Fun
- Flanking felt rewarding: Brask stepping next to a target Cog already engaged, turning 75% into 95%.
- Round 2, the Cog miss at 75% followed by the Brask flank kill set up a satisfying chain.
- Pursuing b across scrub (50% hit at cover) was the dullest stretch. Long walks to a single low-speed enemy took several turns with little choice.
- The game is short (5 rounds). The apex monster and bigger threats are not in this prototype yet, so the decisions are light.