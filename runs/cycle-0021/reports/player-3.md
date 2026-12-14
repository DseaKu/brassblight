<!-- player 3 | seed 792033582 | ok true | agent turns 64 | 159 s -->
## Result

- The run ended in RETREAT at round 17. Two of the three required kills were made.
- All three squad units extracted: Ada (round 16), Brask (round 16), Cog (round 17).
- Actions taken: about 75 tool calls. Rounds 1 to 17 were played.
- No game errors. Several illegal inputs were rejected with clear messages (see below).
- Four Blightlings were never found.

## What I tried

- Scouted south with Ada, Cog and Brask in rounds 1 to 2. Brask woke Blightling e by moving to (3,1) (round 2).
- Used `climb 4 1` (Brask to a ridge), `mine 4 -1` and `mine 3 6`.
- Fought e and f with `attack`, `play aim`, `play brace`, `play jab`, `flank` and `move` into a flank hex.
- Killed e in round 4 (Ada, after Brask and Cog had hit it). Killed f in round 6 (Ada).
- Scouted for the last four Blightlings from round 7 to round 14. Used `go` and `move` batches.
- Tested illegal inputs. These were rejected with clear messages:
  - `attack 8` out of range (distance 6, range 4).
  - `play aim` with no aim card in hand.
  - `go 2 6` onto rock.
  - `move 5 0` to a hex two steps away.
- Extracted the three units from the landing zone.

## What worked

- The `HIT CHANCE` breakdown in each attack line (base, flank, height, aim, cover, distance) made every roll easy to check.
- The `THREATS` section showed the enemy target and hit chance before each enemy turn.
- The move warning `[wakes Blightling e]` appeared before the wake happened.
- The `HAND NOTE` line warned when cards would be discarded at the end of a turn.
- The `NOTE` line gave the AP needed for an attack.
- `SIGNS` gave a direction and distance band for hidden enemies. For example, "Ada senses movement to the E, 4-6 hexes away" (round 1).
- The end-of-turn discard rule worked as written. Round 3: Ada's second aim card was discarded because an awake enemy was in sight.
- The batch stop messages were clear. For example, "BATCH STOPPED after 1 of 2: enemy woke: Blightling e".

## Problems

- **Batch `go` runs for every unit.** In round 7, `go 0 6; go 0 7; go 0 8` moved Ada, then Cog, then Brask. Each `go` ran for whichever unit was active. The text says this, but it is easy to misread and it moved all three units.
- **Scouting is slow and has no clear target.** From round 7 to round 14, no enemy came into sight. The `SIGNS` line only showed a direction and band. The state gave no hint of where the last four enemies were. Sight is 5 hexes, so a search with three units needs many calls.
- **Landing zone hex under a unit.** When a unit stands on L, the map shows the unit digit, not L. I could not see the zone at once. Only the `landing` flag in the JSON showed it.
- **No healing information.** The rules and state do not say whether HP returns. Brask stayed at 4 HP from round 3 to round 15, so no healing happened.
- **Blight timing is hard to plan.** BLIGHT 12/12 (round 15) costs 1 HP per unit per turn. The state says "limit in N rounds", but not how much HP a unit has left until then.
- **Unused card loss.** Ada's jab cards were discarded in round 5 at end of turn. No adjacent enemy was there to use them. The HAND NOTE warned about it, but the card had no other use.
- **Minerals have no use.** The state says "no use in this fight yet". I collected 2 minerals with `mine` and found no use for them.

## Balance

- **Squad too strong in melee.** Once an enemy was in reach, the squad hit it at 85 to 95% (flank and height bonuses). Two enemies died in about 3 turns each.
- **Enemies too weak on the attack.** Blightling hits on squad units were 50 to 75%. Each enemy hit did 3 damage. Brask took 3 hits in total across the run.
- **Jab too weak.** Jab did 1 damage. It was played only once (Cog, round 4) and was discarded unused in round 5.
- **Brace used once.** Brask played brace (round 3). It cut the enemy hit chance from 70% to 50%. It was useful in that one fight.
- **Aim is the main card.** Ada used aim in rounds 3, 4 and 6. It added +20 and made long-range shots reliable.
- **Finding enemies is the real challenge.** The fights were short. The scouting from round 7 to round 15 was long and found nothing.

## Fun

- **Interesting:** The first fight (rounds 2 to 4). Blightling e woke, and the squad moved into a flank. The enemy hit back at 50%, and two hits from Ada finished it.
- **Interesting:** Ada's attack from range 3 with aim (round 3). The 85% hit chance and the flank bonus made the choice clear.
- **Interesting:** The climb to the ridge (round 2). The enemy hit chance on Brask dropped by 15 from height. The threat line showed it.
- **Boring:** Rounds 7 to 15. Three units walked across the map with no contact. Each turn needed 3 or more moves to see the same empty fog.
- **Boring:** The blight rise in the late rounds. Every unit lost HP each turn, so the run became a race to the landing zone.