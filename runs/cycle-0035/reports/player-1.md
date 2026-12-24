<!-- player 1 | seed 310498489 | ok true | agent turns 54 | 105 s -->
## Result

- Rounds played: 14. Expedition 1 on Rustmoor ended in VICTORY in round 14.
- The Brassback died in round 11. All 3 squad units extracted. Kills: 3 (2 Blightlings, 1 apex).
- Ship: materials, pay and the Iron Reach unlock were added as described.
- Errors: 2 rejected inputs (a far move and a search on a non-cache hex). Both gave clear messages. No crashes.
- I used about 62 of the 80 tool calls. I did not play expedition 2.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Illegal moves: `move 5 5` (not adjacent), and `search` off a cache.
- Movement: `move`, `go` to a cache, `go` to a far hex, `flank`, `climb` (listed only), `mine`.
- Cards: `play aim`, `play jab`, `play brace`, `play bore`.
- Combat: `attack`, `play jab`, `flank` plus `attack`, `aim` plus `attack`.
- Items: `search` on a cache (bore x3 for Brask).
- Mutation: chose `claw`, `hide`, `eye`, `regrow`, `plates`.
- `repair` (Cog, twice).
- `end_turn` with cards kept and with cards discarded.
- `extract` (Ada, Cog, Brask), with `go` to the landing zone first.

## What worked

- Illegal input gave clear errors and listed the legal actions again.
- The batch stop worked. It stopped when the Brassback came into sight.
- The flank bonus (+10) and aim bonus (+20) showed in the hit chance text.
- `repair` gave +4 HP and was legal with the apex 5 hexes away.
- `search` on a cache gave the one-use item and the HP text.
- The extract rule worked. Ada extracted alone, then the other two followed.
- The threat lines were correct. Each enemy's next attack matched the actual attack.

## Problems

1. **Carapace text is unclear.** Each hit on the Brassback said "carapace 1: no effect (mutation level 1 ignores it)" or "(mutation level 2 ignores it)". The carapace never reduced damage in this run. It is unclear whether the message means the attacker's level or something else. It also makes `play bore` look useless. Brask kept 3 bore uses unused.
2. **Mutation offers do not match the level text.** Ada showed "mutation 10/15, level 3, all 3 bonus levels reached, 1 bonus to choose". Brask showed the same at mutation 9. The rule for bonus count per level is not clear.
3. **Regrowth stops at mutation 12, with no warning when chosen.** The offer says "works only below mutation 12". Cog chose it at mutation 10. A kill then took it to 12 and the bonus stopped. The state shows "Regrowth is off" only after that.
4. **`go` path is not the shortest.** `go 3 -3` took a 6-step route and stopped at a ridge. `go -2 2` walked through the landing zone. A short note on the route would help.
5. **Turn-order text for hidden enemies.** Several lines say "unknown enemy" with no count. The count is in the ENEMIES line only.
6. **Hand notes differ.** Some end turns said "discards", others said "kept". The rule depends on whether an enemy is in sight. This should be stated once in the state.
7. **Blight rise is not visible until it matters.** The BLIGHT counter rose from 0 to 9 over the expedition. Cog reached mutation 13 with "turns in 2 rounds". No warning appeared before the last 3 rounds.

## Balance

- **Brassback too weak at mutation level 1 or 2.** Carapace did no damage to my units. The apex had 28 HP and died in about 6 squad attacks with 3 units.
- **Brassback hit hard.** It hit Cog for 6 (14 max HP) once. It never killed a unit.
- **Blightlings hit often.** They hit Cog for 4 at 75% several times. Cog fell to 2/10 HP in round 3.
- **Cache items.** Bore was never useful in my run (see problem 1). Surge and perk caches were not used.
- **Mutation gain.** Each kill gave +2 mutation. Cog and Ada reached level 3 by round 13. The mutation bonuses came fast.
- **Pilots and upgrades.** I did not hire a pilot. I did not fit any upgrade except plating. Lens, piston and piercer were never tested.

## Fun

- The Blightling chase in rounds 2 to 4 was tense. Cog at 2/10 HP had to choose between attack and retreat. The kill came from aim, attack and jab in one turn.
- The flank rule made good choices. Brask and Ada used it to set up one more hit.
- The Brassback hunt (rounds 7 to 11) was the best part. Units took turns hitting it. The apex turned from roaming to hunting when we came near.
- The end was quiet. Two Blightlings came back in the last turns and forced a last fight near the landing zone.