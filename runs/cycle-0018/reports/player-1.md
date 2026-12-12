<!-- player 1 | seed 715105400 | ok true | agent turns 32 | 62 s -->
## Result
- Reached round 7 with 35 of 50 tool calls used. Session not over.
- Kills: 1 of 3 needed (Blightling c, id 6, killed in round 5 by Ada, Cog, and Brask in sequence). 5 enemies remain, none extracted.
- No crashes. Two rejected inputs (`go` onto a ridge, `go` onto a ridge hex) returned clear errors.
- Squad: Ada 10/10 HP, Cog 10/10, Brask 4/10 after taking 6 damage from the Blightling.

## What I tried
- Round 1: Ada `go -4 0` (3 steps, stopped on AP). Cog and Brask ended turns with AP unused.
- Round 2: Ada `go -8 0` onto an unseen ridge (rejected). Then `go -4 4`, `go 0 5` (Cog stopped at AP limit, Blightling woke and moved), `go 0 3` for Brask.
- Round 3: Ada ended turn without attacking. Cog `go -2 6` to become adjacent to the hunting Blightling, then `play brace`. The enemy attacked, missed at 55%.
- Round 4: Ada `play aim` then `attack 6` (50%, hit). Cog aim + attack (80%, miss). Brask attack (hit), then `play jab 6` (hit).
- Round 5: Ada aim + attack (miss). Cog aim + attack (hit, 2 HP left). Brask aim + attack killed the Blightling.
- Round 6: Cog `mine -1 6` (+1 mineral, rock became scrub). Brask `mine -4 6` (+1 mineral).
- Round 7: Ada `go -7 3` into the west, where the SIGNS line pointed.

## What worked
- `go` moves multiple steps, stops at AP limits, and stops on arrival.
- Hit-chance breakdown in the attack prompt is clear (base, cover, flank, distance, aim, brace).
- Aim + attack, and brace, behaved as the rules say. Flank bonus appeared when a second squad unit was adjacent.
- Dormant-to-hunting wake-up happened as described when Cog came within 4 hexes.
- Mining gives +1 mineral and turns rock into passable scrub, with a clear message.
- Hunting enemy's THREATS line predicted its target and hit chance correctly (75% then 55% with brace, 75% after brace expired).

## Problems
- **Duplicate sign lines:** round 1 SIGNS showed "Ada senses movement to the NW, 7-9 hexes away" twice, and again in round 7 with a different band. Unclear whether these are two hidden enemies or a bug.
- **Cards discarded with no use:** when an enemy is in sight, unplayed cards are discarded at end of turn. Brask's `brace` and Cog's second `brace` were lost this way. With Cog at 10/10 HP and no real reason to brace, this felt like a forced waste.
- **Aim is wasted on a turn that ends without attacking:** `aim` only lasts the current turn, so one cannot save it. Fine as a rule, but the card text says "next attack in this turn", which should be explicit in the card text too.
- **Brask hand/draw info:** after reshuffling in round 5, draw pile shown as 4 then 0 with discard 6; the shuffle message appeared once, which was clear.
- **"Stopped early when enemy sighted" never triggered** in my runs, so I could not verify that `go` stops for a newly seen enemy.
- **Enemy move order is hard to read:** the Turn order line lists "unknown enemy" entries whose count changes. Hard to tell which hidden enemies act when.
- **Nothing scouts the far side:** my squad never saw a second enemy in 7 rounds. Hard to know if the sign bands are accurate; the W/NW signs did not produce an enemy in sight after Ada moved 3 hexes toward them.

## Balance
- **Hit rates are low at range:** Ada's range-4 shot on a scrub target was 20% at distance 4 before aim, 30% at distance 4 after flank. Ada spent 3 AP for 50% of 3 damage. Rounds 4–5 needed 7 attacks to kill one 12-HP enemy.
- **Blightling hits hard:** it hit Brask for 3 twice in two rounds at 75%. Brask fell to 4/10 after one fight. No healing found.
- **Enemy HP 12 vs damage 3:** four hits needed, so a single unit cannot kill quickly. Combined with low hit rates, fights are slow.
- **Brace was effective** (55% vs 75%) but the enemy still hit.
- **Cards not used:** jab was played only twice (Brask). Aim was used by every unit every turn, so it is the only card that matters now.

## Fun
- Interesting moment: the Blightling walked into the squad and the adjacent-flank/aim combos gave a tactical decision each turn.
- Round 4–5 kill sequence (three units taking turns to wear the enemy from 12 to 0) felt like teamwork.
- Boring moments: long empty rounds where `go` walked the squad and nothing happened; several rounds where units did nothing and ended turn with AP unused (2–3 AP lost each time).
- The forced card discard and AP loss made end-of-turn feel punishing.