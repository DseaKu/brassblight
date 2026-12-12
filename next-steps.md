# Next step: Expedition slice 2: multi-hex `go`, scouting signs, fog fixes, keep cards when no enemy is in sight

## Why
- Cycle 17 played slice 1. No session ended: 0 Victory, 0 Defeat, and 1 Retreat-by-choice (p1's Brask left at round 2).
  - The sessions stopped at round 4–7 because they hit the 50-tool-call budget.
  - Only 0–5 attacks per session (2, 1, 5 and 1 in the metrics) were played, out of 28–41 actions. Moves were 21–26 per session, about 60–75% of all actions.
  - Players say the same thing:
    - p1: "one-hex-per-action movement means a unit's turn is many tool calls. This ate most of my budget."
    - p3: "a 'move up to N hexes' option would help."
    - p2 and p4: the first three rounds are "pure walking".
- The map and the dormancy work as intended. All four players saw the "notices the squad and starts hunting" line. The THREATS line matched the logs (p1: f hit Cog at 75% in rounds 5, 6 and 7; p2: 75%, then 55% after brace). So do not touch combat or balance.
- Scouting is blind. Three reports (p1, p3, p4) say 3–4 rounds of walking found nothing, and the only contact was a unit walking into an enemy by accident (p3: Brask in the south while Ada and Cog scouted north).
  - Design §3.2 says that knowledge of where the threats are is valuable ("tracks, signs, sensors").
  - Slice 2 therefore adds a cheap, deterministic sign of nearby hidden enemies. It reveals a direction and a distance band, not a position.
- **Real bug (p4, confirmed in the log):** `move 5 5` on an unseen hex answered "(5, 5) is rock".
  - `illegal_reason` (`game/core/src/game.rs:994-1100`) checks `terrain.passable()`, `is_high()`, `unit_at(to)` and others on any hex.
  - It leaks terrain of unseen hexes and the occupant of hidden hexes. This breaks the fog rule that agents see only what a human sees.
- Readability problems reported by p1, p2, p3 and p4:
  - The text map rows are hard to match to coordinates. The `(q a..b)` suffix gives the range of the whole row, not of the first hex that is drawn, so counting two characters per hex from the first glyph gives wrong q values.
  - The remembered glyphs `, ; ~ %` look like punctuation next to `. " ^ #`.
  - The turn-order line is long and repeated, with "unknown enemy" slots that nobody can interpret.
- Four reports (p1, p2, p3, p4) say cards are wasted every turn when no enemy is in sight. "Exploration and battle are the same mode" (pillar 4), so walking turns should not burn the deck.
- Checked and not changed:
  - "Extract has no confirmation" (p1): the action text already states the kill count and the RETREAT warning, and it was the player's choice.
  - "Ridge advantage too strong" and "range 4 too weak": one report each, with no finished game. Retune after games reach their end.
  - Minerals have no use. They stay a counter until the Ship layer.

## Tasks
1. **Fix the fog leak in rejection texts** (`game.rs`, `illegal_reason`):
   - For `Move`, `Climb`, `Mine` and `Flank`, when the target hex is not currently visible, the reasons must not mention its terrain ("is rock", "is a ridge", "is not rock (…)", "is not a ridge (…)") or its occupant ("is occupied by …"). The checks that need no hidden information stay: "not adjacent", AP, "off the map".
   - If the target hex is `unseen`, add the reason "(q, r) has not been seen yet". A remembered hex may still name its remembered terrain.
   - Check the other code paths that return text: the legal-action list, `attack` on a hidden id, the `play` target errors, and the JSON error field. None may name a hidden unit or hidden terrain.
2. **New basic action `go q r`: walk up to the active unit's AP along a known path** (`game.rs` parse and apply, rules text, MCP instructions text):
   - Parse `go <q> <r>`. A round trip must exist like for the other actions. `go` is not added to the legal-action list, which would be too long. The rules text and the header line explain it: `go q r = repeated move toward a known hex, up to your AP`.
   - Path: BFS (fixed neighbour order, so ties are deterministic) over hexes that are `visible` or `remembered`, passable and not a ridge. Hexes occupied by a unit that is in sight are blocked. The destination must be a known hex (`remembered` or `visible`), else reject with "has not been seen yet".
   - Execution: apply the normal `move` for each step along the path, so every step costs `MOVE_AP` and uses the same code, including fog updates, wake-ups and event lines. Stop when any of these happens, and say which one in the result:
     - the destination is reached;
     - AP is 0, or the unit's turn ended;
     - a hostile that was not in sight is now in sight;
     - an enemy woke;
     - the next step is illegal.
   - Reject, with no AP spent, if there is no known path or not even the first step is possible. The reason is a short text such as "no known free path to (q, r)".
   - The log records one `go` action. The replay re-executes it. The events of all steps are returned together in order.
   - Do not touch the `harness/` metrics code. If a new action kind in `action_kinds` would break `harness/`, report it in the final answer.
3. **Signs: a direction hint for hidden enemies** (`game.rs`, `vision.rs`):
   - Constant `SENSE_RANGE = 9`. For each hidden (not in sight), living enemy, find the nearest living squad unit. If the distance is ≤ `SENSE_RANGE`, produce one sign. Sign text: `SIGNS: Ada [1] senses movement to the SE, 7-9 hexes away`.
   - Direction: one of six sectors, `E, W, NE, NW, SE, SW`, matching the text map layout (x = 2q + r, y = √3·r, 60° sectors). Distance band: `1-3`, `4-6` or `7-9`. A sign never contains the position, the id or the dormant/hunting status. Print signs in a sorted, deterministic order. Print no SIGNS line when there are none.
   - JSON snapshot: `signs: [{unit, direction, band}]`, with no position fields.
   - Signs are recomputed on each observe from the current state. They use no randomness and change no game rule.
   - Add a line to the rules text.
4. **Text readability** (`game.rs`):
   - The map row suffix gives the q of the first and the last drawn (non-blank) hex of that row (`(q -3..4 drawn)`), and the glyph row keeps its leading padding. Add one sentence to the legend: "each hex is 2 characters wide; the first glyph of a row is the first q listed".
   - Remembered terrain uses glyphs that are not punctuation-like: use lowercase letters (`p` plain, `s` scrub, `r` ridge, `k` rock) or the same glyph in a distinct set the builder picks. All 4 must differ from `a`..`f`, `L`, `1`..`3`. Update `Terrain::remembered_glyph`, the Fog legend line and the tests that use it. The render crate must not depend on it.
   - Turn order: print `Turn order (next to act first): * Ada [1] > … > unknown enemy > …`. Start the list at the active unit and mark it with `*`, so the units that already acted this round are at the end, in parentheses and prefixed `done:`. One line, with a short note: "unknown enemy = a hidden Blightling acts at this place".
5. **Keep the hand while no enemy is in sight** (`game.rs`, `cards.rs`):
   - At the end of a squad unit's turn, if no enemy is in sight (a visible enemy hex), the unplayed hand is not discarded. At the start of the next turn the unit draws up to `HAND_SIZE`, so the hand never exceeds `HAND_SIZE`.
   - If any enemy is in sight, the old rule applies (discard all unplayed cards). `aimed` and `braced` expire at the end of the turn as before.
   - Update the rules text and the end-of-turn event. The "discards the unplayed hand" line is only logged when a discard happens.
   - Do not change the hit chance, damage or the cards themselves.
6. **Render crate** (`game/render`): it must compile and run with the new JSON. Add a short `signs` list in the side panel if it fits easily. Do not add sprites. Do not run the screenshot this time, except one smoke run if the builder changed render code.
7. Docs: only the rules text in the game, the MCP instruction text, and `game/render/README.md` if the render crate changed. Do not edit `docs/DESIGN.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Unit tests the builder must add (core):
  - Leak: `move`, `climb`, `mine`, `flank` toward a non-visible hex produce a rejection that contains none of "rock", "ridge", "scrub", "plain", "occupied". An unseen hex produces "has not been seen yet". A hidden enemy's name never appears in any rejection text.
  - `go`:
    - It walks 3 hexes in the open with 3 AP and stops with "out of AP".
    - `go` to an adjacent hex equals `move`.
    - It stops when a new enemy comes into sight.
    - It stops when an enemy wakes.
    - It does not path through rock, a ridge, an occupied hex or an unseen hex. It rejects an unseen target with no AP spent. It rejects when there is no known free path.
    - Parse round trip.
    - The replay of a log with `go` is deterministic: same state and text.
  - Signs:
    - There is no sign when the nearest hidden enemy is beyond `SENSE_RANGE`.
    - There is a sign with the right direction for each of the six sectors (place a hidden enemy by the test API).
    - The text and JSON of the sign never contain the position or the id.
    - There is no sign for a visible enemy.
  - Map text: the row suffix gives the q of the first drawn hex. A test finds the glyph of a known hex by counting 2 characters per q from that suffix. The remembered glyphs differ from all full glyphs.
  - Keep hand: with no enemy in sight at the end of a turn the hand is kept and the draw tops up to `HAND_SIZE`. With an enemy in sight the old discard still happens. A hand of 3 stays at most `HAND_SIZE` after the next draw.
  - Turn order text starts at the active unit with `*`.
- Headless MCP: tool names `observe`, `actions`, `act`, `log` are unchanged. `observe` shows the SIGNS line when there is a sign. A scripted session covers `go` toward a known hex and back, then `extract`.
- Measured numbers the builder must report (core test API, no new agent session): for seeds 1..20,
  1. the minimum, median and maximum distance from (0,0) to the nearest enemy;
  2. in how many seeds a sign is present at round 1 from the landing zone (all three units);
  3. in how many seeds a scripted squad that follows the sign direction with `go` wakes the first enemy within 6 rounds. Describe the script in the report.

## Out of scope
- The apex monster, mutation, resources other than minerals, points of interest, traps and other threats (later slices).
- Any change to hit chance, damage, HP, AP, card effects, flank, ridge bonus or range. The ridge and range 4 concerns wait for finished games.
- A use for minerals; extract confirmation; changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- A pathfinding that goes through unseen hexes; a `go` that attacks or climbs; auto-explore.
- New sprites, sound, menus, save games.
