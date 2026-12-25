# Next step: Slice 24: add apex tracks, and make three texts clear

## Why
- **Tracks are an open part of the design.** §3.2 says: "Knowledge of its location is valuable (tracks, signs, sensors)."
  - The build has signs and the seismograph.
  - A search of `game/` shows no apex tracks.
- **Pillar 1 says "track and kill".** At this time, the squad cannot follow the apex. It gets only a direction and a distance band.
- **Many rounds are empty.**
  - In `runs/cycle-0039/sessions/p4/log.jsonl`, lines 74–89, expedition 2 has almost only movement and `end_turn`.
  - p4 sees the same APEX SIGN from round 3 to round 5.
  - p1, p2 and p3 also report long walks with few choices.
- **The level-up text looks like a bonus.** p2 and p4 report this.
  - The event shows `(its hits now ignore 1 carapace point)` before the player chooses a bonus.
  - See p2 log, lines 15 and 19.
- **The aim note is not clear.** p1 and p4 do not know if the card is lost.
- **The "keeps the hand" reason is hard to read.** See p2 report, problem 4, and p2 log, line 30.
- **Balance stays as it is.** p2 and p3 win on Rustmoor. p1 and p4 end with RETREAT.
- **The logs do not support two claims from p2. Do not act on them.**
  - `HAND NOTE` is already part of the `act` result, through the legal actions list.
  - The batch stop did not cause the death of Brask. The turn of Brask ended before the stop (p2 log, line 64).

## Tasks

### A. Text fixes (do these first)
1. **Level effect** (`game.rs`, near line 1575): use `(level effect, not a bonus: its hits now ignore 1 carapace point)`. Keep the plural form for 2 or more points.
2. **Aim note:** replace `aim ends with this turn` with `attack in this turn, or aim has no effect`.
3. **Keep reason:** replace `at the start of the turn` with `when this turn started`. Change all places that show this reason.

### B. Apex tracks (new module `game/core/src/track.rs`)
4. A track has three values:
   - The hex.
   - The direction of the next apex step (use `vision::direction`).
   - The round. Round 0 means "before the landing".
5. **Old trail at launch:**
   - Make a shortest passable path from a start hex to the apex spawn hex.
   - The start hex is 3–4 hexes from (0, 0).
   - If some of these hexes are visible at the start, select only from them.
   - Put a track on each hex of the path, but not on the apex spawn hex.
6. Use a separate random stream for the trail. For the same seed, the map, units, items, apex moves and attack rolls do not change.
7. **New tracks:** each apex step puts a track on the hex that the apex leaves. This applies to roaming and hunting. A new track replaces the old track on the same hex.
8. **Squad knowledge:**
   - The squad learns a track when its hex is visible.
   - The squad keeps the last known data when the hex is not visible.
   - Do not show data that the squad does not know.
9. **Event:** log one line in these two cases only:
   - The squad finds its first track.
   - The squad finds a track that is newer than all known tracks.

   Example: `The squad finds tracks of the Brassback at (2, -3): it went NE, before the landing.`

   Do not log this line when the apex is in sight. Do not add a new batch stop.
10. **Text:** add a `TRACKS:` line with a maximum of 3 known tracks.
    - Put the newest round first.
    - For the same round, put the hex farthest from (0, 0) first.
    - Use these ages: `before the landing`, `this round`, `1 round ago`, `N rounds ago`.
    - Add `(+N more known)` when there are more tracks.
11. **Map:** show `:` for a known track on plain terrain, if no other glyph uses the hex. Other terrain keeps its glyph.
12. **JSON:** add a list `tracks` with all known tracks (`pos`, `direction`, `round`).
13. After the apex dies, remove the `TRACKS:` line and the map marks.
14. Update the rules text, the `INSTRUCTIONS` string and the tool descriptions. Say that tracks show where the apex went.

### C. Results
15. Add two values to the expedition report (`report.rs`) and to the `game_over` log entry:
    - `tracks_found`: the number of known track hexes.
    - `apex_seen_round`: the first round with the apex in sight, or `null`.

### D. Window mode and assets
16. Add a sprite `tracks` in `game/sprites`. Show the direction of the track in the window, for example with a small arrow or a turned sprite.
17. Add the manifest entry. Do not set the status to `approved`.
18. Add a `Tracks (:):` line to the panel with the 2 newest tracks. All lines stay visible. Do not make the font smaller.
19. Update `game/render/README.md`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for the new texts, fields, glyph and lines.
- **Core tests to add:**
  - For seeds 1–20 on all planets, the old trail is connected and passable.
  - For the same seeds, the trail starts 3–4 hexes from (0, 0) and ends next to the apex spawn hex.
  - Each track direction agrees with the next step of the path.
  - A roaming step and a hunting step each leave a track with the current round.
  - An unknown track is not in the text or in the JSON.
  - A remembered track keeps its old data until the hex is visible again.
  - The event shows for the first track and for a newer track, but not for an older track.
  - The `TRACKS:` line has the correct order and a maximum of 3 entries.
  - `:` shows only on plain terrain without another glyph.
  - `apex_seen_round` is `null` if the squad never sees the apex.
  - Two runs with the same seed and actions give the same result.
  - The three new texts from part A.
- **Headless tests to add:**
  - The `act` result shows the `TRACKS:` line.
  - The `game_over` entry has `tracks_found` and `apex_seen_round`.
- **Render tests to add:**
  - The panel shows the `Tracks` line.
  - A known track hex gets the sprite. An unknown track hex does not.
- Measure seeds 1–20 on all planets. Report how many starts show a track in round 1.
- Make one screenshot of a map with tracks. Report what you see.

## Out of scope
- Changes to apex movement, apex AI, apex values or the APEX SIGN rules.
- Changes to the seismograph.
- Changes to Blightling, squad, pod, cache, wreck, trap, market or blight values.
- Changes to the hand size, the keep rule, the decks or the mutation rules.
- Tracks of Blightlings.
- New research, cards, enemy types, saved games, animations and sound.
- A shorter `observe` output.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
