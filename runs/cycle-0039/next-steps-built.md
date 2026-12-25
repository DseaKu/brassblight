# Next step: Slice 23: add blight pods as a chosen source of mutation, and fix four small problems

## Why
- **MVP 3 is complete after slice 22.** Research gives gear, a card and a ship upgrade.
- **§3.4 of MVP 2 has one open part.** It says: "Kills and other actions on the planet increase the mutation of a unit."
  - The build has only two sources: the blight (time) and own kills.
  - The player cannot choose more power for more danger. Pillar 3 needs this choice.
- **The early rounds are empty.** p2, p3 and p4 report long walks with little to do. p1 says that the blight forces the mutation choices.
- **Balance is good enough for this step.** p2, p3 and p4 win on Rustmoor. p1 ends with RETREAT.
- **A batch moves the wrong unit.** See `runs/cycle-0038/sessions/p1/log.jsonl`, lines 15–16.
  - p1 sends the same `go 2 -6` two times for Ada.
  - The first `go` ends the turn of Ada.
  - The second `go` moves Cog 3 steps. Cog then discards the hand.
- **The level-up event gives no reason.** p1 does not understand a level that comes only from the blight.
- **The surge text does not give the net gain.** p1 and p4 report this.
- **The APEX SIGN line looks wrong.** p4 sees `1-3 hexes away`, but the apex is not in sight.
  - The p4 log shows an apex 3 hexes from Cog. Terrain hides it. The text does not say this.

## Tasks

### A. Small fixes (do these first)
1. **Repeated `go` in a batch** (`game/headless/src/main.rs`, `act_batch`):
   - Stop the batch before a `go q r` if all these conditions are true:
     - The action immediately before is a `go` with the same target.
     - The turn changed.
   - Use the current `BATCH STOPPED … the turn of … ended` text.
   - `go` with a different target still runs.
   - `go 2 -1; extract; go 2 -1; extract` still runs.
2. **Level-up event** (`game.rs`, `update_mutation_level`):
   - Add the sources: `(mutation 3 = blight 3 + 0 from kills + 0 from pods)`.
3. **Surge** (all places with the surge text): use `this unit gets 2 AP (net +1 AP after the cost)`. Calculate the numbers from the constants.
4. **Hidden apex near the squad** (`apex.rs`, `game.rs`):
   - Condition: the apex is out of sight, and a living squad unit is at most `VISION_RANGE` hexes from it.
   - Add `, hidden by rock or ridge` to the APEX SIGN line.
   - Add the JSON field `blocked: true` to `apex_sign`.
   - Show the same text in the window panel.

### B. Blight pods (new module `game/core/src/pod.rs`, similar to `cache.rs`)
5. Put 3 pods on each map.
   - Each pod is 3–7 hexes from (0, 0).
   - Pods are at least 3 hexes apart.
   - A pod is not on a cache, a wreck, a unit or a blocked hex.
6. Use a separate random stream for the pods. For the same seed, terrain, enemies, caches and wrecks do not change.
7. Show the pods from the start, also on unseen hexes.
   - Map glyph: `*`. Use a different glyph if `*` is in use.
   - Add a `PODS:` line and a JSON list `pods` with the hex and the state.
8. A pod does not block movement. Enemies ignore pods.
9. `go` accepts the hex of a full pod, also when the hex is unseen.
10. Add the action `absorb`. It costs 1 AP. Only a squad unit on a full pod can use it.
11. `absorb` has these effects:
    - The unit gets +3 mutation for this expedition (`POD_MUTATION`).
    - The squad gets +1 bio material (`POD_BIO`).
    - The pod becomes empty.
    - A new mutation level gives an offer immediately, with the current offer rules.
12. The mutation of a squad unit is now: blight + 2 × own kills + 3 × absorbed pods.
    - The turn estimate, BLIGHT WARNING, unstable state and turn rule use this value.
    - Change `without kills` to `without kills or pods`.
13. Add a warning to `absorb` if the new mutation is 12 or more. Use the same form as the kill warning.
14. `absorb` obeys the current batch rules:
    - The batch stops before `absorb` after a turn change.
    - The batch stops after a new mutation level.
15. Add `pods` (the absorbed number) to each unit in `unit_reports` and in the `game_over` log entry.
16. Update the rules text, the `INSTRUCTIONS` string and the tool descriptions. Say that `absorb` gives power and costs time.

### C. Window mode and assets
17. Draw a full pod with a new sprite `blight_pod` in `game/sprites`. Add the manifest entry. Do not set the status to `approved`.
18. A click on a far pod hex does `go`.
19. The key `B` does `absorb`. Without a legal `absorb`, the panel says why.
20. The panel shows a `Pods (*):` line, the legal action and its warning. All lines stay visible. Do not make the font smaller.
21. Update `game/render/README.md`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for the new texts, fields, glyph and line.
- **Core tests to add:**
  - For seeds 1–20 on all planets, the 3 pods obey the placement rules.
  - `absorb` costs 1 AP, adds 3 mutation, adds 1 bio material and empties the pod.
  - A unit with 0 mutation gets a level-1 offer from `absorb`.
  - `absorb` is illegal off a pod, on an empty pod and with 0 AP.
  - The warning shows at a new mutation of 12, and not at 11.
  - A unit with 15 or more mutation turns at the start of its next turn.
  - The level-up event shows the blight, kill and pod parts.
  - `go` to an unseen pod hex is legal.
  - `apex_sign` has `blocked` for a hidden apex within `VISION_RANGE`, and not for a far apex.
  - Two runs with the same seed and actions give the same result.
- **Headless tests to add:**
  - `go X; go X` stops after a turn change.
  - `go X; go Y` runs after a turn change.
  - `go X; extract; go X` runs.
  - The batch stops before `absorb` after a turn change.
  - The `game_over` entry has `pods` for each unit.
- **Render tests to add:**
  - The key `B` gives the `absorb` action.
  - The panel shows the `Pods` line.
- Make one screenshot of a map with pods. Report what you see.

## Out of scope
- Changes to apex, Blightling, squad, cache, wreck, trap, market or carapace values.
- Changes to the blight start, the mutation levels, the mutation limits or the bonuses.
- Changes to the hand size, the keep rule, the decks or the `play aim` rule.
- Pods that wake, spawn or hurt enemies.
- New research, cards, enemy types, saved games, animations and sound.
- A shorter `observe` output.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
