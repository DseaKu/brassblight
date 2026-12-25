# Cycle 0039

## Build
Passed the gate. Game changed: true.

Slice 23 is complete. The build, clippy with `-D warnings` and all tests pass. I ran the tests for each crate separately, not with one `cargo test --workspace` command.

**Small fixes (A1–A4)**
- `act_batch` stops before a second `go` with the same target when the turn changed.
- The level-up event shows its sources, for example `(mutation 3 = blight 3 + 0 from kills + 0 from pods)`.
- All surge texts say `this unit gets 2 AP (net +1 AP after the cost)`. The core calculates its texts from the constants, and a test checks the fixed tool texts against them.
- The apex sign shows `, hidden by rock or ridge`. The JSON has `blocked: true` only in this case.

**Blight pods (B5–B16)**
- The new module `game/core/src/pod.rs` places 3 pods with a separate random stream.
- The new action `absorb` has its warning, its batch rules, the `PODS:` line, the glyph `*` and the JSON list `pods`.
- `unit_reports` and the `game_over` log entry have a `pods` number for each unit.
- The rules text, `INSTRUCTIONS` and the tool descriptions explain that `absorb` gives power and costs time.

**Window (C17–C21)**
- The window has the sprite `blight_pod`, the key `B`, a click on a far pod and the line `Pods (*):`. The README is updated.
- The manifest status is `draft`, not `needs-sprite`. A test does not permit `needs-sprite` when the sprite exists.

**New tests**
- **Core:** 10 tests in `pod_tests.rs` and one apex sign test. They cover all the core cases in the step.
- **Headless:** repeated `go`, `go` with another target, `go X; extract; go X`, stop before `absorb`, stop after a new level, `pods` in `game_over`, and the texts.
- **Render:** key `B`, the `Pods` line, the `absorb` row with its warning, the hidden apex text, the pod marks, and a click on an unseen pod.

I changed old test expectations only for the new texts, fields and lines. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with their ranges unchanged.

**Screenshot (seed 1, round 1)**
- The map shows three purple bulbs with a green glow, at (-4, 2), (1, -5) and (1, 6). The pods at (-4, 2) and (1, 6) are on hexes that are not seen.
- The pods look different from the caches and the wrecks.
- The panel shows `Pods (*): full (-4, 2), full (1, -5), full (1, 6)`, and no line is cut.

**Notes**
- `cargo build` shows one linker warning for `brassblight-render` (`__eh_frame section too large`). It does not stop the build. I did not check if it is older than this slice.
- The sprite needs a human review.
- There is nothing in the step that I could not do.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 286,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 12,
  "rejected_actions": 13,
  "sessions": 4
}
```

## Next step
Next step: Slice 24: add apex tracks, and make three texts clear

See next-steps.md.
