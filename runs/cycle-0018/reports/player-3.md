<!-- player 3 | seed 23976896 | ok true | agent turns 35 | 56 s -->
## Result
- Rounds played: 7 (stopped early, not a SESSION OVER).
- Kills: 1 of 3 needed (Blightling b, killed in round 5). 5 enemies remain. No squad unit lost, no extraction done.
- About 41 of 50 tool calls used. The last state was round 7, Ada active with 3 AP, Blightling e dormant at (1,7).
- No game errors or crashes. Rejected inputs gave clear messages.

## What I tried
- Illegal move `move 3 3` (not adjacent): rejected with the reason and the legal list.
- `go` multi-step moves for all three units (3 steps each, stopping on AP or on enemy sight).
- `extract` on a non-landing hex: rejected, and it reported the distance to the nearest L.
- Cards: `play aim` with no enemy in sight, `play brace` twice on Brask, and `play jab 5` and `attack 5` on Blightling b.
- Focus fire on Blightling b (12 HP) from Ada, Cog and Brask using flank bonuses and jabs. It woke in round 2 when Ada came within 4 hexes.
- Waited with the squad and let the dormant Blightling e stay asleep.

## What worked
- The flank bonus is clear. In the round 4-5 kill, the hit chance rose to 85% once a second unit stood next to the target, and the THREATS line and the attack list showed the odds before each choice.
- The hit-chance breakdown in each attack line (base, height, distance, aim, flank) made the math easy to check.
- The enemy's move-then-attack is shown in THREATS. Brask's brace raised the expected hit against it from 75% to 55%, which was visible in the listed odds.
- The `go` command moves a unit along the path and stops on sight, which kept me from walking into fog blindly.
- Cards kept with no enemy in sight carried over to the next turn, as the rules say.

## Problems
- **Hand discard is easy to miss.** When an enemy is in sight, unplayed cards are discarded at turn end. I lost aim and jab several times. The end-turn line warns about this, but a unit with AP left and cards in hand is easy to end by accident. Consider a confirmation or a clearer warning in the action list.
- **Brace does not stack, and the message is only in the error text.** `play brace` on an already braced unit was rejected with "already braced". The card stayed in hand and was then discarded. The rules text does not say this.
- **Aim card effect with no enemy.** Brask played aim in round 1 with no enemy in sight. It sits as status "aimed" with no clear expiry, and it was not used. The rules say "this turn", so it should have expired at turn end. I did not verify whether the status persisted into round 2 (Brask's status showed "none" in round 2, so it appears to have cleared).
- **Discard pile size and the shuffle message.** "Brask shuffles 5 discarded cards into a new draw pile" appears only when the draw pile is empty. It is fine, but Brask's draw pile count showed 0 while the discard count stayed at 6 at one point. That is consistent with the rules, but a bit confusing.
- **Dormant enemies show as in sight from a distance.** Blightling e (1,7) was listed in UNITS as in sight with a "dormant" status when Cog was 5 hexes away. The vision rule says 5 hexes, so this is correct, but the state gives no hint that it can be shot now without waking it. The attack option was not offered with 1 AP.
- **Unknown enemies in the turn order.** Round 2's turn order listed several "unknown enemy" entries between squad units. It is not clear that these are dormant hidden units that do nothing. A short note would help.
- **Ada's `go 3 1` path.** It went around via (4,-2) and (3,-1) to (3,0), not the straight line. That is fine, but the stop at (3,0) with 0 AP was not what I expected from the target.

## Balance
- **Blightling b** (12 HP, 3 dmg) took 7 hits and 1 miss total across three units. It was tanky but did not kill anyone. Its counter-attack hit Brask once (10→7 HP). Overall it felt fair.
- **Jab** (1 dmg, 1 AP) was the most useful finisher. Attack (3 dmg, 2 AP) was better per AP when the target had more than 3 HP.
- **Aim** (+20) was often wasted. I played it when the attack would be already at 85%, which clamped at 95%, and once when no enemy was in sight.
- **Brace** on the squad is only worth it when an enemy is already adjacent and targeting that unit.
- **Speed 3 (Brask)** felt slow. Brask needed a full turn to close 4 hexes.

## Fun
- The round 3-5 focus-fire on Blightling b was the best moment. Three units rotated flank bonuses and finishers, and each choice was visible in the odds line.
- Waking the Blightling by walking in range (round 2) was a tense moment. The ambush-by-sight rule makes exploration risky.
- Fog and SIGNS made the map feel empty and tense. The direction-only sense for hidden enemies worked well.
- Idle turns with no enemy in sight were dull. Walking 3 hexes per unit per turn with nothing to see took many calls.
- The turn cadence was slow for a small squad: each round had roughly 6 tool calls, so the 50-call budget covered only about 7 rounds.