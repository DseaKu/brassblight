<!-- player 3 | seed 394983385 | ok true | agent turns 34 | 59 s -->
## Result
- Victory in round 6. All three Blightlings (a, b, c) destroyed. Ada was lost in round 3.
- About 42 of 50 tool calls used. No errors or rejected actions, and no SESSION OVER.
- Actions done: ~30 attacks, jabs, flanks, moves, mines, aim and brace cards.

## What I tried
- Aim + attack (Ada, round 1): aim raised the hit chance from 30% to 50% on a scrub target at distance 3.
- Mining (Cog, round 1): mined two rocks for 2 minerals, then ended the turn with 1 AP unused.
- Flank (Brask, round 1 and round 4): dashed through a free hex next to Blightling b and c, and the flank bonus showed up in later hit chances.
- Attack + jab in one turn (Ada and Brask, rounds 2 and 6).
- Retreat (Ada, round 3, 4 HP): moved one hex away from c to (-1,1).
- Brace on self (Cog, round 5): hit chance on Cog dropped from 75% to 55%.
- Brask attacked from range 1 only; I did not try an illegal move or an out-of-range attack.

## What worked
- Hit-chance breakdown in each action line (base, cover, flank, aim, distance) made every roll easy to check.
- The THREATS section named the target and hit chance for each enemy, and it was accurate every time (e.g., "will move to (0, 0), then attack Cog 85%" matched the enemy's real move).
- Flank bonus was reliable: +10 showed up whenever another squad unit was adjacent to the target.
- Legal-action lists were complete and matched what I could do.
- Victory detection and the end-of-game state were clear.

## Problems
- **Low-HP unit has no visible warning.** Ada went from 10 to 4 to 1 to 0 HP across rounds 2–3. The threat list kept showing her as a target, but nothing flagged her as "will die next hit". Blightling b and c both focused her in round 3 while I was out of AP.
- **Retreat did not work.** Ada moved one hex to (-1,1) at 4 HP. In round 3 Blightling b moved one hex and still hit her for 3 (1 HP left), then c killed her. The THREATS list did show b "will move to (-1,2), then attack Ada", but the retreat was not enough to avoid being targeted.
- **Mine wording mismatch.** The mine result text said "breaks into rubble (scrub...)", while the map and state call the same tile scrub. Minor, but confusing.
- **Deck exhaustion.** Ada's draw pile hit 0 by round 3 (6-card deck, 2 draws per turn). Cog reshuffled in round 4 and Brask in round 4. Nothing in the state tells you how many turns until reshuffle.
- **Unused AP is silently lost.** Several turns ended with 1–2 AP unused, with no prompt that I was throwing it away (e.g., Cog round 1, Blightling a round 2).
- **Card hand discard is easy to miss.** Cards are discarded at turn end (e.g., Brask's brace and jab in round 1, Ada's brace in round 1). The "unplayed cards discarded" message is shown, but it's easy to skip.
- **Enemy AI never retreats.** Blightling a stayed adjacent at 2 HP and attacked again instead of withdrawing.

## Balance
- **Blightlings are fairly weak on their own.** They have 12 HP and deal 3, and they usually went down in 2–3 squad hits.
- **Focus fire on the lowest HP unit is strong.** Enemies targeted Ada (lowest HP, reachable) repeatedly. That is a real threat, but the AI rule means a squad unit with low HP becomes the only target.
- **Flank +10 and aim +20 are very strong.** Flank + aim made most of my attacks 85–95%. Aim on a squad unit attacking an enemy in cover was the best value.
- **Brace is weak as used.** It reduced incoming hits by 20 points for a full enemy turn, but I only used it once.
- **Jab (1 dmg) rarely mattered.** It was useful only for finishing 1–2 HP enemies.
- **Mining** gave minerals with no use yet (no mineral sink in this prototype).

## Fun
- **Flank setup.** Dashing a squad unit next to an enemy so the next attacker gets +10 felt like real tactics.
- **Aim then attack.** Aim-attack combos were good turns, and the 95% hit on the last Blightling was satisfying.
- **Focus on a single enemy.** Round 2 was the most fun: Ada, Cog and Brask all hit Blightling a and b in one round.
- **Boring part:** the mid-game wait for enemies to walk into range. Rounds 4–6 were a few units hitting one 12-HP enemy each.