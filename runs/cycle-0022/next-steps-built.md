# Next step: Slice 6: far sign after the first kill, blight death warning, landing hexes, minerals text

## Why
- Cycle 21 is the first cycle with finished games. The log of each session agrees with its report.
  - p1 won in round 15. The blight killed Ada in round 15.
  - p2 won in round 19. The blight killed Cog in round 18 with 1 HP.
  - p3 retreated in round 17 with 2 of 3 kills. All three units extracted.
  - p4 stopped in round 11 with 1 kill. The agent used 37 of its turns, so the tool-call budget did not end it.
- The slice 5 fixes work. Rejected inputs fell to 2, 2, 7 and 2. The reports no longer mention lost turns from `end_turn` in a batch.
- **Real problem 1: the search after the first fight is blind.**
  - p2, p3 and p4 all call rounds 7–15 the most boring part. p1 calls the long walks boring.
  - Players say the SIGNS line is empty for many rounds. Enemies start 8–10 hexes from the landing zone. `SENSE_RANGE` is 6, so nothing shows.
  - p4 found 1 of 6 enemies in 11 rounds. p3 found 2 of 6 and searched from round 7 to round 14 with no contact.
  - Design section 3.2 says that knowledge of enemy locations is valuable (tracks, signs, sensors).
  - The log shows the effect. In p3 and p4 the `go` and `move` calls of rounds 7–14 produce no event except unit moves.
  - The logs do not store the SIGNS line. The reports are the only source for "SIGNS empty".
- **Real problem 2: the blight kills without warning (p1, p2, p3).**
  - `BLIGHT 12/12` makes each unit lose 1 HP per turn. The state shows the HP and the level, but not the death round.
  - The log of p2 shows `The blight burns` events in rounds 15–18. Cog died on the way home.
  - The RETURN line names the route, but not whether the unit can arrive in time.
- **Real problem 3: minerals look useless (all 4 players).**
  - The state says "no use in this fight yet". The design says minerals are the permanent reward carried to the ship (section 3.2) and a measured result (section 6).
  - The game does not say that minerals are kept when the squad extracts. This is a text gap, not a balance change.
- Smaller gaps that the reports name:
  - A unit on the landing zone hides the `L` on the map (p3).
  - `play aim` is accepted with no target in range, and the card is lost (p4, p1).
  - After `go` uses the last AP, the discard of cards is easy to miss in the result (p1).
- Checked in the log and not a bug (p4, round 3): the HAND NOTE and the event differ because the AP differ.
  - The note is for the current AP. Cog had 2 AP at the note and 1 AP at `end_turn`. `hand_fate` gives Discard at 2 AP and Keep at 1 AP.
  - Only a short text line is needed.
- Not acted on, because the reports disagree or the data is thin:
  - p1 says the Blightling is too strong. p3 says the squad is too strong. Three finished games are not enough for a balance change.
  - No healing. The blight time limit. Jab strength. Ada's range of 4.
  - The `go` route choice (p2).

## Tasks
1. **Far sign after the first kill** (`game/core/src/vision.rs`, `game/core/src/game.rs` `signs`, `signs_text`):
   - Add `FAR_BANDS`: `7-9`, `10-12`, `13+`. Add `vision::far_band(d)`. Keep `SENSE_RANGE` and `distance_band` unchanged.
   - Condition: kills are 1 or more, no normal sign exists for the whole squad, and at least 1 enemy is alive and out of sight.
   - Content: one sign for the enemy that is nearest to any living squad unit. A tie goes to the lowest unit id, then the lowest enemy id.
   - Text: a separate line `FAR SIGN: Cog [3] senses a trace to the SW, 10-12 hexes away` with a newline. Use `vision::direction` for the direction.
   - Do not name the enemy and do not print coordinates. Do not use "Blightling a" followed by a letter in the fixed text (fog tests check this).
   - Add the sign to the JSON state as `far_sign` (null when absent), next to the existing signs field. Keep the existing signs field unchanged.
   - Add one sentence to the rules text and the MCP instructions: "After the first kill, if no sign shows, a far sign shows the nearest hidden enemy."
2. **Blight death warning** (`game.rs`, state text and JSON):
   - First burn round `b` for a unit is the later of round 15 (the round at which the blight reaches 12) and the current round when its turn is still to come. If the unit already had its turn this round, use the next round.
   - A unit with `h` HP dies at the start of its turn in round `b + h - 1`. Use the real constants `MUTATION_LIMIT`, `MUTATION_PER_ROUND_AFTER` and `BLIGHT_BURN`. Do not write 15 in the code.
   - Arrival round: the number of rounds the unit needs to reach the nearest landing hex, with the same path rule as `go`. Include the AP of each turn and the terrain cost.
   - Print `BLIGHT WARNING: Cog [3] 2 HP dies in round 18; needs 3 turns to reach the landing zone (round 19)`. One line for each unit that is on the map and whose arrival round is later than its death round.
   - Also print the line when the unit dies in the current round or the next round, even if it can arrive.
   - Add `blight_warnings` to the JSON state: unit id, HP, death round and arrival round. The list is empty when there is no warning.
   - The text must not name the unit's pronoun. Use the unit label only.
3. **Landing hexes on the map** (`game.rs` text map header, `game/render/README.md` if the render output changes):
   - Add one line under the map: `LANDING ZONE: (0, 0) (1, 0) (0, 1)`. Use the real landing hexes from the game.
   - Add a unit list to this line when a unit stands on one: `LANDING ZONE: ...; Ada [1] stands on (0, 0)`.
4. **Aim with no target** (`legal_actions_text`, action description in core):
   - When `play aim` is legal and no enemy in sight is within the attack range from the unit's hex now, append `[no target in range now: aim ends with this turn]`.
   - Do not append it when an enemy (awake or dormant) in sight is in range. Slice 5 already warns about AP. Use one note at most per action. The AP warning has priority.
5. **Discard in the `act` result** (`game/headless/src/main.rs` `act` output):
   - When an action ends the turn by itself (AP are 0) and the unit discards cards, the compact `act` output must show the line `<unit> discards the unplayed hand: <cards>` after the RESULT line. Check first if the line is already there. If it is, add only the test.
   - Add one sentence to the HAND NOTE: `(with fewer than 2 AP left, the cards are kept when no awake enemy was in sight at the start of the turn)`. Show it only when `hand_fate` would give Keep at fewer AP. Use `Action::ATTACK_AP`, not the number 2.
6. **Minerals text** (`game.rs` state text, outcome text):
   - Change "no use in this fight yet" to `kept if the squad extracts: they go to the ship (not used in this fight)`.
   - Add `Minerals carried home: N` to the Victory and Retreat outcome text. Add a `minerals` field to the outcome JSON. A Defeat shows `Minerals lost: N`.
7. **Docs:** only the in-game rules text, the MCP instruction text and `game/render/README.md`. Do not edit `docs/DESIGN.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- Core tests the builder must add:
  - No far sign at 0 kills, even with no normal sign.
  - After 1 kill with no normal sign, the far sign names the nearest hidden enemy: the right unit, direction and band.
  - With a normal sign present, there is no far sign.
  - The far sign text has no coordinates and no enemy name. The `far_sign` JSON is null when absent.
  - Far band edges: distance 7 and 9 give `7-9`. Distance 10 and 12 give `10-12`. Distance 13 gives `13+`. Distance 6 gives none.
  - Blight warning in a 3-unit state at blight 12 and round 16: a unit with 1 HP shows a warning, with the correct death round.
  - A unit with 5 HP and 2 turns from the landing zone shows no warning.
  - A unit that already had its turn this round has a death round one round later than a unit that has not.
  - Blight 8 gives no warning for a healthy unit. The JSON list matches the text lines.
  - The LANDING ZONE line lists the real landing hexes. It names a unit that stands on one.
  - `play aim` with no enemy in range has the target note. With a dormant enemy in range it has none. With 1 AP left after the card, it has the AP warning only.
  - The Victory and Retreat text contains `Minerals carried home: N` with the real number.
  - The HAND NOTE contains the keep sentence only when `hand_fate` at fewer AP gives Keep.
- Headless test: after `go` uses the last AP with 2 unplayed cards in hand and an awake enemy in sight, the `act` output contains the discard line.
- The slice 5 tests still pass. Existing tests that check the old minerals text are updated.
- Measured numbers to report in the commit message:
  1. For seeds 1..20, with the `sign_policy` script: the number of seeds in which the far sign shows right after the first kill.
  2. For the same seeds, the number of rounds between the first kill and the first sight of a second enemy, with and without the far sign. Use a script that walks toward the sign. Report min, median and max.
  3. The number of BLIGHT WARNING lines in a scripted game that reaches round 18 with one unit left far from the landing zone.

## Out of scope
- Any change to hit chance, damage, HP, AP, deck contents, card effects, spawn, flank, ridge bonus, range or the blight constants. Wait for more finished games.
- Healing, a use for minerals in the fight, mutation, levels, an apex monster, other threats.
- A trail or memory of old signs, a map of signs, a scouting item or sensor card.
- Changes to `SENSE_RANGE`, `ALERT_RANGE`, `VISION_RANGE` or `MAP_RADIUS`.
- Changes to the discard rule, the dormant rule, jab targeting or the batch rules.
- A squad-wide `go`, an automatic return, a path preview, enemy reach display, hidden enemy HP display.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`, new sprites, sound, menus, save games.
