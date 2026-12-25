# Next step: Slice 24: apex tracks, so that the squad can follow the apex

## Why
- **MVP 4 is complete.** `runs/cycle-0043/build-attempt-1.md` says that all parts of UI 3 are done and that build, clippy and all tests pass. UI 1 to UI 3 are built, so the postponed slice 24 is next.
- **Tracks are an open part of the design.** §3.2 says: "Knowledge of its location is valuable (tracks, signs, sensors)." The build has signs and the seismograph, but no tracks.
- **Pillar 1 says "track and kill".** At this time, the squad gets only a direction and a distance band.
  - Player 2 ends with RETREAT after 14 rounds. The squad never saw the Brassback, and the Brassback never noticed the squad. `runs/cycle-0043/sessions/p2/log.jsonl` agrees.
  - Player 1 says that the apex location was known only from the sign.
- **The first rounds are empty.** Players 1, 2 and 3 report rounds with only walking and `end_turn`. An old trail near the landing zone gives these rounds a direction.
- **No balance change.** This cycle has 1 VICTORY and 3 RETREAT. Cycle 42 had 3 VICTORY and 1 RETREAT with the same values.
- **No rule bug is confirmed.** One claim is wrong: `salvage` does report the discarded cards. The action text and the event both name them.

## Tasks

Do the parts in the order A, B, C. The gate must pass at the end. If the step is too large, report clearly which parts are open. Do not leave a part half done.

### A. Apex tracks (`game/core`, new module `track.rs`)
1. A track has these values:
   - the hex
   - the direction of the next apex step (use `vision::direction`)
   - the round (0 means "before the landing")
   - a sequence number that gives the order. It does not show in the text.
2. **Old trail at launch:**
   - Make a shortest passable path from a start hex to the apex spawn hex.
   - The start hex is 3 to 4 hexes from (0, 0). If some of these hexes are visible at the start, select only from them.
   - Put a track on each hex of the path, but not on the spawn hex.
   - If there is no such start hex, there is no trail.
3. Use a separate random stream for the trail, as `apex_rng` does. For the same seed, the map, units, items, apex moves and attack rolls do not change.
4. **New tracks:** each change of the apex hex (roam, move, climb) puts a track on the hex that the apex leaves. A new track replaces the old track on the same hex.
5. **Squad knowledge:**
   - The squad learns a track when its hex is visible.
   - The squad keeps the last known data while the hex is not visible.
   - Text, JSON, events and the window never show data that the squad does not know.
6. **Event:** log a line only when the squad finds its first track, or a track that is newer than all known tracks. When several tracks become known at the same time, log only the newest.
   - Example: `The squad finds tracks of the Brassback at (2, -3): it went NE, before the landing.`
   - Do not log it while the apex is in sight.
   - Do not add a batch stop.
7. **Text:** add a `TRACKS:` line after the `APEX SIGN` line, with a maximum of 3 known tracks.
   - Put the newest first.
   - Use these ages: `before the landing`, `this round`, `1 round ago`, `N rounds ago`.
   - Add `(+N more known)` when there are more.
8. **Text map:** show `:` for a known track on plain terrain, if no other glyph uses the hex. Other terrain keeps its glyph. Add `:` to the legend.
9. **JSON:** add a list `tracks` with all known tracks (`pos`, `direction`, `round`).
10. After the apex dies, remove the line, the map marks and the list entries.
11. Update the rules text, the `INSTRUCTIONS` string and the tool descriptions. Say that tracks show where the apex went, and that newer tracks are nearer to it.

### B. Results
12. Add two values to the expedition report (`report.rs`) and to the `game_over` log entry (`game/headless/src/main.rs`):
    - `tracks_found`: the number of known track hexes.
    - `apex_seen_round`: the first round with the apex in sight, or `null`.

### C. Window mode (`game/render`, `game/sprites`)
13. Add a sprite `tracks` and its entry in `assets/manifest.toml` with status `draft`. It must show the direction of the track, for example with a turned sprite or a small arrow. Draw it under units and other objects.
14. Show one short line when the mouse is on a known track hex, or when the radial menu is open on it. Example: `Tracks: the Brassback went NE, 2 rounds ago`.
15. Add the 2 newest tracks to the details panel, near the apex goal and sign. All lines stay visible. Do not make the font smaller.
16. Help screen: add one or two short sentences about signs and tracks.
17. Add a tip `Tracks` for the first known track, only in expedition 1. Example: `Tracks show where the apex went. Follow the newest ones.`
18. Update `game/render/README.md`.

The UI goals of the owner still apply: XCOM from the top, the mouse alone is sufficient, few key bindings. Add no new key.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- Change old test expectations only for the new line, event, glyph, fields and tip.
- **Core tests to add:**
  - For seeds 1 to 20 on all planets, the old trail is connected and passable. It starts 3 to 4 hexes from (0, 0) and ends next to the spawn hex.
  - Each track direction agrees with the next step of the apex.
  - A roaming step and a hunting step each leave a track with the current round.
  - An unknown track is not in the text, the JSON or the events.
  - A remembered track keeps its old data until the hex is visible again.
  - The event shows for the first track and for a newer track, but not for an older track.
  - The `TRACKS:` line has the correct order and a maximum of 3 entries.
  - `:` shows only on plain terrain without another glyph.
  - After the apex dies, no track data shows.
  - `apex_seen_round` is `null` if the squad never sees the apex.
  - Two runs with the same seed and actions give the same result.
- **Headless tests to add:**
  - The `act` result shows the `TRACKS:` line.
  - The `game_over` entry has `tracks_found` and `apex_seen_round`.
- **Render tests to add** (no window):
  - A known track hex gets the sprite. An unknown track hex does not.
  - The hover line and the panel line show the known data.
  - The `Tracks` tip shows one time, and not in expedition 2.
  - The help box still fits at all the tested sizes.
- **Measure** seeds 1 to 20 on all planets. Report how many starts show a track in round 1.
- **Screenshots** at 1920x1080 and 1280x720: a map with tracks, and the help screen. Look at each one and report what you see.

## Out of scope
- Changes to apex movement, apex AI, apex values, the APEX SIGN rules or the seismograph.
- Changes to values of the squad, Blightlings, pods, caches, wrecks, traps, market or blight.
- Changes to the hand size, the keep rule, the decks or the mutation rules.
- Tracks of Blightlings.
- New research, cards, enemy types, saved games, animations and sound.
- A shorter `observe` output.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
