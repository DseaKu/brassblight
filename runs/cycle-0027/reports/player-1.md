<!-- player 1 | seed 757400932 | ok true | agent turns 59 | 141 s -->
## Result

- The run ended in DEFEAT in round 18. All three squad units turned into enemies.
- Rounds played: 18. Tool calls used: about 72 of 80.
- Blightling kills: 3 (c, d, f). Brassback HP: 14 of 26 at its lowest.
- No squad unit reached the landing zone. No unit extracted.
- No tool errors were caused by the game itself. Some rejected inputs were my own mistakes.

## What I tried

- Scouted the map with `go` on Ada, Cog and Brask. Picked up the wreck harpoon at (0, -7) by walking, but did not salvage it.
- Fought Blightlings c, d and f with attacks, jabs, harpoons, aim, and a flank move (Cog to (-4, 5)).
- Used the aim card (+20) against Blightlings and against the Brassback.
- Salvaged the wrecks at (-5, 6) and (4, 4). Used the patch card and the repair action.
- Chose mutation bonuses from offers: hide, claw, eye, plates, regrow, and one offer was left open.
- Tested an illegal `move` (non-adjacent hex) and an illegal `mutate` on an inactive unit. Both were rejected with clear messages.
- Attacked the Brassback twice with Ada (4 damage each) and once with a Cog harpoon (4 damage).

## What worked

- Flank bonus was shown in the hit chance (for example, Cog at 85%, flank +10).
- Aim gave a clear +20 in the hit chance (for example, 75% to 95%).
- Harpoon result said "ignores the carapace" in the text.
- Batch stops were clear. A batch stopped on HP loss, on a new enemy in sight, and on the Brassback starting its hunt.
- The BLIGHT WARNING line gave the turn in which a unit turns.
- Dormant enemies woke with a clear event ("notices the squad and starts hunting").
- Repair and patch worked as the actions list said.

## Problems

1. **Batch second command goes to the next unit.** In round 4 and round 6, `go 4 4; go 4 4` moved Ada on the second line, because Brask had no AP left. This is correct by the rules, but the result is easy to misread.
2. **Active unit at 0 AP without an end event.** Round 2: Cog's `go` used its last AP. The state still showed Cog as active, with only `end_turn` listed. No "ends the turn" event appeared until I sent `end_turn`.
3. **Cards discarded without a warning during `go`.** Round 10: Cog's two harpoons were discarded at the end of its turn. The `go` result gave no hand note. Round 11: Cog's jab and brace were discarded the same way. A harpoon could have hit an adjacent Blightling.
4. **Carapace is not shown in the attack preview.** The rules say each hit on the Brassback loses 2 damage, minus 1 per mutation level. At level 2 or 3, Ada's attack preview still read "4 damage", and the result was 4 damage. The preview does not say whether the carapace applied.
5. **Unclear BLIGHT WARNING text.** Round 17: the warning said a unit "turns into an enemy in round 18" and also "needs 1 turn to reach the landing zone (round 17)". The round in brackets is in the past. It is unclear which round matters.
6. **Hidden Brassback sign with no map mark.** Round 15: "APEX SIGN: the Brassback is to the NE of Ada, 1-3 hexes away." The map showed no A. A rock blocked the line of sight. The sign is correct, but the state does not explain why the apex is hidden at 1 hex.
7. **Brassback climbs a ridge.** Round 15: "Brassback climbs onto the ridge at (1, -7)." The rules say enemies never climb in a one-hex move. This may be a rule gap, or the rule text may be incomplete.
8. **Mutation timer is too fast.** Each kill adds +2 mutation. By round 12, all three squad units had mutation 9 or more. By round 15, all three were at 12, with the BLIGHT at 10. At BLIGHT 13 (round 18), each unit with one kill reached 15 and turned. The Brassback was at 14 of 26 HP.
9. **Unused rule text.** The MUTATION line says the offer "stays until the unit chooses". Cog's and Brask's offers stayed open for many rounds. The state did not show a reminder when a unit was inactive.

## Balance

- **Too fast: the blight timer.** Units with kills reached the turn point by round 18. A squad needs to kill Blightlings to win. Each kill also brings the turn closer. The trade-off is not clear, and it leaves little time for the Brassback.
- **Too strong: Brassback hits.** It hit Ada for 6 damage at 65% in round 17. Ada went from 14 HP to 8 HP in one hit.
- **Too weak: squad damage to the Brassback.** Ada and Cog needed many turns to take 12 HP off the Brassback. Aim and Lens Eye helped, but each hit still did only 4 damage.
- **Good: harpoon.** The harpoon ignores the carapace. It is the best card against the Brassback.
- **Never used: extract.** The run ended before any unit could reach the landing zone.
- **Never used: wreck at (0, -7).** Ada walked near it, but no unit salvaged it.

## Fun

- **Fun: flank and focus fire.** Round 4 and round 11: flanking Blightlings with two squad units worked well. Two or three attacks often killed one Blightling.
- **Fun: aim decisions.** Spending 1 AP on aim, then attacking, felt like a real choice.
- **Fun: the Brassback hunt.** Round 15: the Brassback started hunting when Ada came near. The hit exchange was tense.
- **Boring: long travel.** Many rounds were only `go` across the map with no contact. Some units spent their whole turn walking.
- **Frustrating: the turn point.** The timer ended the run before the Brassback was dead. Players had little room to plan an extract.