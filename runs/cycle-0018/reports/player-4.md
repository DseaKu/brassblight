<!-- player 4 | seed 678412651 | ok true | agent turns 42 | 86 s -->
## Result
- Stopped at the 50-tool-call budget in **round 8**. No SESSION OVER message appeared, but I had no calls left. The run was not won or lost.
- Kills: **2 of 3** needed (Blightling e in round 6, Blightling f in round 7). 4 Blightlings remain, one of them (a) in sight.
- Squad at stop: Ada 10/10 (aim + jab in hand, 1 AP left), Cog 7/10, Brask 1/10. Squad minerals: 2. Nobody extracted.
- No engine errors or crashes. One rejected input (`move 1 -2` onto a rock) returned a clear message.

## What I tried
- Round 1: Ada `go -3 -2` (multi-step go), Cog rejected move onto rock, then moved, Brask `end_turn`.
- Round 2: Ada `climb 0 -3` onto a ridge (vision jumped), then moved off it.
- Round 3: Ada `mine -2 -3` and Cog `mine 1 -2` (both +1 mineral), Ada `play brace` with no enemy in sight, Cog `play brace`.
- Round 3: Ada `go -3 -2` stopped early when Blightling e came into sight at distance 5.
- Round 4: Ada moved to distance 4 and woke e ("notices the squad"), then `attack 8` at 45%, HIT.
- Round 4–5: Brask `go -4 -5` into melee with e. e hit Brask for 3.
- Round 5: Cog moved to (0,-6) and woke Blightling a at distance 4. Cog then attacked f.
- Rounds 5–7: focus-fire on e and f. Used `play aim` then `attack` (85–95%), `play jab`, `flank -2 -5`.
- Round 7: Cog `flank`, Brask `attack 4` and `play jab 4` on a (both used).
- Round 8: Ada `attack 4` at 50%, MISS.

## What worked
- `go` is reliable. It stopped exactly when an enemy came into sight and when it ran out of AP.
- Hit-chance text was accurate. Every predicted value matched the roll shown (e.g. 45% at distance 4, 65% with flank, 85% with aim).
- THREATS predictions matched outcomes: "e will attack Brask 75%" happened, and "f will attack Cog 50% (cover)" happened.
- The illegal-move error text is clear: it gives the distance and the terrain reason.
- The flank action text ("already next to it: Cog") explains the bonus well.
- Dormancy works as written: waking happens at distance 4, and damage wakes an enemy.

## Problems
1. **Duplicate SIGNS lines.** Round 1: `SIGNS: Ada [1] senses movement to the NW, 7-9 hexes away` appears three times in one state after a single `go`. Round 3 had the same issue.
2. **Mid-move enemy sighting wastes cards and AP.** Round 3: Ada had 1 AP left and only the `aim`/`brace` cards. An enemy came into sight during `go`. Ada's `end_turn` then discarded the unplayed `aim`. Ada could not attack with 1 AP (attack costs 2). The state never warned me that 1 AP is not enough to use a ranged attack.
3. **Dead cards for ranged units.** Ada (range 4) drew `jab` three times (rounds 5, 6, 7). Jab is adjacent-only, so those cards could only be discarded. No hint is given at draw time.
4. **Minerals have no use.** The state says "no use in this fight yet." I mined 2 rocks and gained nothing else.
5. **Ambiguous draw line.** `draw 2, discard 2` appears in the header while the hand is empty and the draw pile is 0 in UNITS. Reshuffle timing was only visible in the event log ("shuffles 6 discarded cards").
6. **`go` path choice.** Round 2: `go -1 -4` from (0,0) went to (1,-3) via (0,-2). The target distance is equal along that path, so it is not clearly wrong. Still, the player cannot see which path `go` takes.
7. **Leftover AP is lost silently** in many turns (e.g. "1 AP unused, lost" after `play brace`). That is stated, but there is no cheap way to spend 1 AP without a card or a move.

## Balance
- **Too strong: aim.** +20 to hit turned 65–75% attacks into 85–95%. In rounds 6–7 nearly every kill used aim first.
- **Too weak: jab.** 1 damage against 12-HP enemies. Only used when Brask was adjacent and had no better option.
- **Blightlings.** Damage 3 at 75% base. Brask (10 HP) was hit by e in rounds 4, 5, 7 and dropped to 1 HP by round 8. Enemies focus the closest or lowest-HP unit, so Brask was exposed.
- **Squad.** Ada's ranged attacks at distance 3–4 landed only 45–65%. Melee units hit more reliably but get counterattacked.
- **Never used:** mining as a resource (mined but had no sink), `flank` was used once.

## Fun
- **Interesting:** the hunt. Waking a dormant enemy at distance 4 and watching it walk into melee was tense. Two enemies were drawn to my units in the same round.
- **Interesting:** the choice to climb a ridge for vision. It revealed the NW area and changed which signs appeared.
- **Interesting:** focus fire. Using aim + attack to finish a 3-HP enemy was satisfying.
- **Boring:** long stretches where units only moved or ended turns with nothing in sight (rounds 1–2). Playing cards there was pointless because they were kept, not used.
- **Boring:** Ada spent round 5 with 1 AP wasted and jab cards discarded. That felt like a lost turn.
- **Frustrating:** the miss at 50% (round 8) with Brask at 1 HP and no way to retreat. The fight was still close when the budget ended.