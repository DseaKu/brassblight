# Next step: Slice 27: `march` passes old tracks, `aim` cannot be wasted, discards say why

## Why
- **MVP 1 to 4, UI 1 to 3, slice 25 and slice 26 are complete.** `runs/cycle-0046/build-attempt-1.md` says that build, clippy and tests pass.
- **`march` stops too often.**
  - The builder measured the "newer tracks" stop in 116 of 167 marches. No march reached the round limit.
  - The old trail counts as newer at almost every step toward the apex.
  - `p1/log.jsonl` line 20 and `p4/log.jsonl` lines 12, 33 and 36 show this stop.
  - Player 4 used many calls on it and reached the call budget before the apex.
- **`aim` can be a trap.** In `p1/log.jsonl` lines 22 and 23, Ada had 2 AP and played `aim`. The `attack` was then rejected with 1 AP left, and the card was lost.
- **Discards look random to players.** Players 1, 2 and 4 could not tell why a hand was discarded.
  - In `p2/log.jsonl` line 25, Brask walked 3 hexes toward a hunting Blightling and then lost `jab, jab`.
  - The keep line gives its reason. The discard line gives none.
- **No balance change.** This cycle has 2 VICTORY, 1 RETREAT and 1 unfinished run.

## Tasks

Do the parts in the order A, B, C. `game/core/src/game.rs` is too large to read at once, so search it first.

### A. `march`: stop only for fresh track news (`game/core`)
1. In `march_stops`, stop for tracks only when the squad learns a track that is newer than all tracks it knew (as now), and one of these is true:
   - the squad knew no track before
   - the new track is from round 1 or later, and the newest track known before was from before the landing
   - the new track is from round 1 or later, and the newest track known before was `TRACK_COLD_ROUNDS = 3` or more rounds old
2. So the old trail never stops a march of a squad that already knows a track. A fresh trail stops it once, not at every hex.
3. `MarchWatch` needs the round of the newest known track. Add a small accessor in `track.rs`.
4. When a march saw newer tracks and did not stop for them, add one short part at the end of the result line, for example `Newest track: (2, 3) going E, before the landing.`
5. Keep the reason text `the squad found newer tracks of the <apex>`. Do not change the `learn_tracks` event or the TRACKS line.
6. Reject a `march` when the squad knows that no unit can reach the target or a hex next to it. Use only known terrain; unseen hexes are open. Give the reason `no known way leads to (q, r)`. Today such an order costs a whole round.
7. Update the march rules text and every other text that says when a march stops.

### B. `aim` only with AP for a follow-up (`game/core`)
8. `play aim` is legal only when the existing checks pass (not aimed yet, enemy in sight) and one of these is true:
   - AP is at least the `aim` cost plus `Action::ATTACK_AP` (3 AP)
   - AP is at least 2 and the unit holds a `jab` or `harpoon`
9. Put this rule in one function. Use it for:
   - the legal actions
   - the rejection reason, for example `Ada has 2 AP: aim and an attack need 3, and Ada holds no jab or harpoon`
   - the NOTE and HAND NOTE lines that now use `AIM_MIN_AP`
10. Keep the existing notes about targets out of range. Keep the `[AP after this card: 1; attack costs 2]` warning for the `jab` and `harpoon` case.
11. Update the card rules text. Check the help screen and `game/render/README.md` for the old "2 AP" rule.

### C. The discard line names its reason
12. In `end_turn`, the discard event names the nearest awake enemy in sight and its distance (tie: lowest id). Example: `Ada discards the unplayed hand (Blightling c [6] is awake, 4 hexes away): aim.`
13. The HAND NOTE that warns about a discard names the same enemy and distance.
14. The discard rule itself does not change.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- **March tests to add or update** (`march_tests.rs`):
  - A march along the old trail, with one trail track already known, does not stop for tracks. The result line has the newest track.
  - A squad that knows no track stops at the first one.
  - A first track from round 1 or later stops the march.
  - A second fresh track, learned while the known one is less than 3 rounds old, does not stop it.
  - A fresh track after a cold trail stops it.
  - A target enclosed by known rock is rejected. The same target with unseen ground in the ring is accepted.
  - The fog-safety and "same rules as single moves" tests still pass.
- **Aim tests:**
  - 2 AP without `jab` or `harpoon`: `play aim` is not listed, and `act` gives the new reason. The hand and AP do not change.
  - 2 AP with `jab`, and 2 AP with `harpoon`: legal.
  - 3 AP with neither: legal.
- **Discard tests:**
  - The event and the HAND NOTE name the nearest awake enemy and its distance.
  - A dormant enemy or an enemy out of sight is never named.
- **Measure** again as in cycle 46: seeds 1 to 20 on all planets, `march` toward the apex spawn hex. Report marches per run, the count of each stop reason, rounds used, and marches with HP lost. Compare with the cycle 46 values (57, 60 and 50 marches; 40, 47 and 29 track stops). This is a report, not a test with ranges.

## Out of scope
- Balance changes: squad, enemies, apex, card damage or bonuses, AP costs, blight, mutation, market.
- Changes to the other march stop reasons, to `MARCH_ROUNDS`, or to `go` and `move`.
- Changes to when a hand is discarded or kept.
- Changes to the apex AI, to how tracks are laid or learned, or to signs.
- A shorter state output. New research, cards or enemy types.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
