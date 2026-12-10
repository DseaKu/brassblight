<!-- player 3 | seed 789001021 | ok true | agent turns 38 | 55 s -->
## Result
- Played through round 5 (about 49 tool calls, close to the 50 limit; I did not reach SESSION OVER).
- Killed Blightling a (round 2) and Blightling b (round 3). Blightling c was left at 2/8 HP at the end of round 5, so the fight is not finished.
- Squad state at the stop: Ada 10/10, Brask 8/10, Cog 6/10. No squad unit was lost.
- No engine errors. One rejected input (`attack 5` with 1 AP left) returned a clear message and the legal list.
- One mistake of mine: in round 3 I sent two `end_turn` calls in one batch, so Cog's turn ended with 3 AP unused without attacking. The log shows it as a normal "ends the turn (3 AP unused, lost)".

## What I tried
- Ada: `play aim` then `attack 4` (3 AP total); `attack 5`, `attack 6` at various ranges; ended turns with 1 AP left.
- Cog: `move` onto scrub next to an enemy, `attack`, `play aim` then `attack` (3 AP), `end_turn` with unused AP.
- Brask: several moves in one turn, `play jab 5`, `play brace` (with 1 AP left, then ended), `attack 5`.
- Checked the illegal input `attack 5` with only 1 AP.
- Did not try: `mine`, `climb`, `play jab` by Ada, or any `move` into rock/ridge terrain.

## What worked
- Aim is clear: the hit chance rises from 55% to 75% and the line says "aim +20".
- Hit-chance breakdowns are readable and match the rules text (e.g. "95% (base 75, flank +20, distance -10, aim +20)").
- Turn order matched the observed sequence in each round.
- Illegal-action errors list the valid actions again, which helps.
- Log output after each action is complete and easy to follow.

## Problems
- **Ambiguous "flank" label:** the enemy's attack on Cog was shown as "70% (base 75, cover -25, flank +20)". The flank came from another enemy next to Cog, but the text does not say so. Players could read "flank" as the attacker's own flank.
- **Cover/flank text is inconsistent:** Blightling c attacking Cog in round 3 showed "50% (base 75, cover -25)" with no flank line, while the round 1 attack showed flank with the same enemy setup. The reason is not visible.
- **Aim does not persist into a new round:** aim played with unused AP is simply discarded from the hand. There is no warning when playing aim with no attack left to use it.
- **Card pool looks small:** Brask ended with `brace, brace` in hand and drew brace repeatedly, with no other cards for its deck (draw pile counts changed but card types did not).
- **Missing state info:** the UNITS list does not show what the squad minerals can buy, and the turn order line does not say when a dead enemy's slot is removed.
- Unused AP is lost every turn with no carry-over, and nothing in the state warns about it before `end_turn`. Ada ended two turns with 1 AP left and Cog ended one with 3 AP.

## Balance
- **Blightlings:** 8 HP and 2 damage with the enemy's first hit usually missing (25% chance) in this seed. They were slow to kill: each one took 3 or more attacks (about 2–3 turns of squad time).
- **Ada:** strongest unit, since range 4 hits from a distance and aim makes a 3-AP attack reliable.
- **Brask:** melee-only and weakest at range, but it was the only unit able to take hits without losing much HP.
- **Cards:** brace was only played once (on Brask, round 2), with an unclear effect on the enemy's hit chance (30% vs cover and brace shown in round 3).
- **Jab:** never really useful; a 1-damage attack at 75% costs 1 AP, which is slightly worse than a 3-damage attack at 75% costs 2 AP.
- **Mine:** never used; no reason was shown to mine instead of fight.
- **Climb:** never used; the ridge at (-1,0) was not worth 2 AP while enemies were close.

## Fun
- The aim-then-attack loop (1 AP for +20 to hit) gave the most satisfying decisions.
- Round 3 was interesting: Brask's brace dropped an enemy's hit chance to 30%, and it was still hit once.
- Positioning to get flank bonuses (squad units next to each other) felt like the most tactical part.
- The fight dragged in rounds 4–5: many misses at 50% and single enemies stuck at low HP made the turns repetitive.