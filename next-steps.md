# Next step: Slice 25: `go` walks into the fog and around new obstacles, plus three clear warnings

## Why
- **MVP 1 to 4, UI 1 to 3 and slice 24 are complete.** `runs/cycle-0044/build-attempt-1.md` says that the gate passes. Tracks work: all four logs have track events in round 1.
- **`go` stops at a ridge that it did not know about.** In `runs/cycle-0044/sessions/p1/log.jsonl`, line 6, `go 0 -5` does 2 of 6 steps and stops with "(1, -3) is a ridge". The walk to an open site treats unseen hexes as open (`go_path`, `game/core/src/game.rs`), but `go` does not make a new path when the ground comes into sight.
- **Travel into the fog is slow.** `go` rejects an unseen hex that is not a site. The squad gets the apex direction from APEX SIGN and TRACKS, but it must walk into the fog with single `move` actions.
  - All 4 players report empty or long walking rounds.
  - Player 3 says that rounds 6 to 12 had nothing to do. The log shows that Brask and Cog only end their turns, with all AP unused.
- **Aim can be wasted with no warning.** `p2/log.jsonl`, lines 22 and 23: Ada plays Aim, and then the only enemy is out of range.
- **Salvage can waste cards with no warning.** `p3/log.jsonl`, line 35: Cog salvages with the last AP, gets `patch, patch`, and discards both at once.
- **FAR SIGN looks like an apex sign.** Player 3 saw FAR SIGN (NE, 7–9 hexes) and APEX SIGN (NW, 10–12 hexes) and could not tell which one was the apex. Only the long rules text says that FAR SIGN never shows the apex.
- **No balance change.** This cycle has 1 VICTORY, 1 RETREAT and 2 unfinished runs. In one unfinished run, the apex had 4 of 28 HP left.

## Tasks

Do the parts in the order A, B, C.

### A. `go` into the fog (`game/core`)
1. `go <q> <r>` accepts each hex on the map, seen or unseen. It still rejects:
   - a hex off the map
   - the unit's own hex
   - a known rock or ridge
   - a hex with a unit in sight
2. The path search of `go` treats **each** unseen hex as open, not only on the way to a site. It never reads the terrain or the units of an unseen hex.
3. **New path during the walk:** after each step, if the new knowledge blocks a later step of the path, search a new path and continue. Blocks are rock, ridge and a unit in sight.
4. If the target itself turns out to be rock or a ridge, stop and give that reason. If there is no path, stop with the text of `go_blocked_reason`. Remove the branch "the way passes hexes not seen yet", which can no longer occur.
5. All other stop reasons stay the same: enemy in sight, enemy woke, apex starts hunting, out of AP, target reached.
6. The result line says when the route changed, for example `The route changed: new ground came into sight.` Keep `Whole route:` correct: steps done plus steps of the newest path.
7. `GoPreview` gets a flag that says that the path crosses unseen ground.
8. Do **not** change `go_search` for the landing walk, the extract warnings or the walk home. Those still use known hexes only.
9. Update `GO_HELP`, the rules text, `INSTRUCTIONS` and the tool descriptions. Say that `go` can walk into unseen ground, for example toward the APEX SIGN, and that it stops when an enemy comes into sight.

### B. Warnings and FAR SIGN (`game/core`)
10. **Aim:** set `ActionInfo::warning` on `play aim` when no enemy in sight is in the range of this unit. Say that Aim ends with this turn, so the unit must move into range first.
    - Aim stays legal.
    - If a move would leave too few AP for an attack or a jab, do not suggest the move.
11. **Salvage:** set a warning on `salvage` when both conditions are true:
    - The unit has no AP for any of the new cards after the salvage.
    - The hand would be discarded at the end of this turn, by the same rule that `end_turn` uses.
12. **FAR SIGN:** while the apex lives, add `(not the Brassback)` to the line, with the apex name of the planet. The text and the window use `far_sign_line`, so change it there.

### C. Window mode (`game/render`)
13. A click or radial menu on an unseen hex offers `Go`, as on a known hex. The mouse alone must be sufficient. Add no key.
14. When the path crosses unseen ground, the hover or menu text says so, for example `Go: 6 steps, into unseen ground`. The text must not cover the target hex.
15. The new warnings show in the window as the other warnings do.
16. Update the help screen if it says that `go` needs a seen hex. Update `game/render/README.md`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- Change old test expectations only where they depend on the new behaviour or texts. Examples:
  - "has not been seen yet" for `go`, in `game.rs` and in the cache, leap, pod and wreck tests
  - the `go` sentence in the headless instructions test
  - the unseen-hex tests in `render/src/radial.rs` and `session.rs`
  - Rejections of `move` and of other actions stay the same.
- **Core tests to add:**
  - `go` to an unseen hex walks toward it and reveals ground.
  - An unseen ridge or rock on the straight way: `go` takes a new path in the same action and reaches the target.
  - An unseen target that is rock or a ridge: `go` stops with that reason. The unit never stands on it.
  - **Fog safety:** two games that differ only in unseen terrain give the same `go_preview` and the same acceptance or rejection of `go`.
  - `go` still stops when an enemy comes into sight or the apex starts to hunt.
  - The case of p1 (`go` to a site with a hidden ridge on the way) does not stop at the ridge while AP and a path remain.
  - The Aim warning shows with no enemy in range, and not with an enemy in range.
  - The salvage warning shows only when both conditions are true.
  - FAR SIGN has `(not the …)` while the apex lives, and not after it dies.
  - Two runs with the same seed and actions give the same result.
- **Headless test to add:** `act` with `go` to an unseen hex is accepted and the result shows the walk.
- **Render tests to add** (no window):
  - The radial menu on an unseen hex has `Go`.
  - The preview text names unseen ground.
- **Screenshot** at 1280x720: the menu on an unseen hex. Look at it and report what you see.
- **Measure** seeds 1 to 20 on all planets. From the start, the first unit repeats `go` toward the apex spawn hex, and the other units end their turns. Report:
  - how many runs bring the apex into sight by round 8
  - how many `go` actions stop with "no path"
  - This is a report, not a test with ranges. Stop a run when it ends or the unit dies.

## Out of scope
- Balance changes of any kind: squad, enemies, apex, cards, cost of actions, market, blight.
- Travel orders that continue over several turns, or an action that moves the whole squad.
- Changes to the vision range, the sign rules, tracks or the apex AI.
- Changes to the keep and discard rule, or to what Aim and salvage do.
- Text changes about flank, distance, carapace or the boiler. The full rules text and the perk text already explain them.
- New research, cards, enemy types, saved games, animations and sound.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
