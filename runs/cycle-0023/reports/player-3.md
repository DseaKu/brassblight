<!-- player 3 | seed 269239745 | ok true | agent turns 46 | 123 s -->
## Result

- Outcome: VICTORY in round 11. Three Blightlings destroyed. Three squad units extracted (Ada, Cog, Brask). 1 mineral carried home.
- About 70 tool calls used. About 60 were `act`. Three `act` calls failed because of my own input errors.
- No game errors occurred. One message was confusing (see Problems).

## What I tried

- Scouted south and east in rounds 1 to 2. Found Blightling c at (9,-4) in round 2.
- Tested `go` (multi-step walking), `move`, `climb 2 2` (ridge), `mine 3 0` (rock to scrub), `end_turn`, and `go` into a ridge hex (rejected).
- Woke Blightling c on purpose with `move 5 -2`. Attacked it at range 4 and range 2 with `attack`.
- Tested `play aim`, `play brace`, and `play jab 9`. Tested `flank 7 -5` (flank bonus +10).
- Chose mutation bonuses: eye, hide, plates, claw. Did not choose heart or regrow.
- Tested extract from the landing zone (L) and the end-of-run flow.
- Illegal inputs tested: `move 5 5` (not adjacent, not seen), `go 2 4` (ridge), `jab 6` (wrong verb, should be `play jab 6`).

## What worked

- Input errors gave clear reasons. The `move 5 5` and `go 2 4` messages named the cause.
- The unknown verb error listed the valid verbs. That helped me fix `jab 6` at once.
- Hit chance text showed each modifier, for example "85% (base 75, flank +10, distance -10, aim +20)". This made choices easy.
- `[wakes Blightling c]` tags on move options warned before a dormant enemy woke.
- The SIGNS line gave a usable direction and band (NE, 4-6 hexes). It led me to c within one round.
- The THREATS line forecast enemy targets and hit chances. It was accurate for most attacks.
- Mutation offers were clear. Each `mutate <key>` changed the bonus at once, with 0 AP.
- Blight warnings were not needed. The blight limit (12) was never reached.

## Problems

1. **Extract after the last AP fails.** Round 10: Cog used `go 2 -1` with its last 3 AP. It reached L (2,-1). The turn passed to Brask at once. My next `extract` failed with: "Brask at (5, -2) is not on the landing zone". The message names Brask, not Cog. The rule is not clear. A unit must extract before its last AP is used, or the next turn is needed.
2. **Mutation offer must be chosen in the same turn.** Brask reached level 3 at the end of its round 9 turn. It only chose at round 11. The offer stayed open. This is correct per the rules, but the state does not say when the choice is needed.
3. **Aim is lost at turn end.** Ada played aim in round 9 with 2 AP left. Aim only applies to an attack in the same turn. The `attack` needed 2 AP, so aim was wasted. The action list shows "[AP after this card: 1; attack costs 2]" only for some cards. Aim was not warned in round 4.
4. **Jab cards are often dead.** Ada and Brask held jab cards several times. Jab needs an adjacent enemy. Each turn the hand was discarded with no use. The HAND NOTE line does warn, but only at the end of the turn.
5. **Threat preview changes after a move.** Round 4: THREATS said c would move to (5,-3) and attack Ada. Cog moved first. c then attacked Cog from its own hex. This is expected, but the preview is easy to misread.
6. **Shared cards are not shared.** Cog's draw pile reached 0 in round 6. The discard pile was then shuffled. This is correct, but the header shows only the pile sizes.

## Balance

- **Enemies were strong on ridges.** Blightling f climbed to (7,-6) in round 6. It then hit Cog and Brask at 90% (height +15). It dealt 3 to 4 damage each hit.
- **Blightling damage was high for 10 HP units.** Cog dropped to 6 HP in round 5 after two hits. Mutation with Thick Hide (hide) helped Cog and Brask survive.
- **Ada's aim and attack were the best combination.** Aim plus attack gave 85% to 95% in the mid rounds. This was the most reliable damage source.
- **Jab was too weak.** It does 1 damage. It was useful only to finish a 1 HP enemy (Cog killed f this way).
- **Never used:** mining (one use, one mineral, nothing to spend it on), Steam Heart, Regrowth, and the claw bonus before round 9. Minerals had no use in this fight.
- **Time was not a limit.** The blight reached only 8 of 12 by the end. The run took 11 rounds.

## Fun

- **Interesting:** the dormant wake rule. Walking near a Blightling woke it. Each wake changed the plan for the whole squad. Blightling a woke on Cog's move in round 5, and I had not expected it.
- **Interesting:** the first kill in round 6 gave a visible mutation rise. Cog reached mutation 5, then level 2, then level 3 with two more kills. The bonus choices made each unit feel different.
- **Interesting:** the flank rule. Two units next to one enemy gave +10 to hit. Brask flanked a from (7,-5) and hit at 85%.
- **Boring:** rounds 1 to 3 had no contact. The squad walked outward with no choices to make.
- **Boring:** the extract step at the end was slow. It needed one unit per turn and extra calls.