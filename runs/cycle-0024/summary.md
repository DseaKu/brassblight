# Cycle 0024

## Build
Passed the gate. Game changed: true.

Slice 8 is complete. The build, clippy with `-D warnings`, and all tests pass. I did not run `cargo fmt`, and I did not commit.

## What I changed

**Core**
- The new module `game/core/src/apex.rs` holds the Brassback: spawn, roaming, carapace and constants. It uses its own `Rng` from the seed, so maps, spawns and hands do not change.
- VICTORY now needs a dead Brassback and at least one extracted unit. `KILLS_REQUIRED` is gone.
- A unit that enters the landing zone can use `extract` at 0 AP. The same is true for each unit on the landing zone after the Brassback dies.
- The BLIGHT line, the `APEX SIGN` line, the JSON object `apex`, the THREATS text and the rules text follow the step.

**Headless**
- The instructions and tool descriptions explain the new rules.
- A batch stops when the Brassback comes into sight.
- The four tool names are the same.

**Render**
- The Brassback has the glyph `A` and uses the `blightling` sprite.
- The panel shows the goal and the apex sign in the `Enemies:` line.
- The README is up to date.

**Assets**
- `assets/manifest.toml` has a `brassback` entry with status `needs-sprite`.

## Tests
- `apex_tests.rs` has 14 new tests, and one of them is an ignored tuning table. `apex.rs` has 4 new tests.
- Headless has 3 new tests, and render has 1 new test.
- I updated old tests that expected the old goal, the old texts or six enemies.
- The sprites test failed on each `needs-sprite` entry. It now accepts an entry without a sprite only with that status.
- One render test now skips `mutate`, because `mutate` has no click or key by design.

## Measurement (for the commit message)
I set `APEX_DAMAGE` to 4, not 5. `APEX_HP` stays 24. With damage 5, `grow` won only 5 games and `rush` won 7.

| Script | Seeds | Victories | Retreats | Defeats | Squad deaths | Median end round |
|---|---|---|---|---|---|---|
| `rush` | 1-20 | 8 | 2 | 10 | 38 | 10 |
| `grow` | 1-20 | 12 | 4 | 4 | 28 | 14 |
| `rush` | 21-100 | 24 | 2 | 54 | 199 | 10 |
| `grow` | 21-100 | 48 | 6 | 26 | 129 | 13 |

- The target is reached on seeds 1-20. I did not use seeds 21-100 to select the values, and they show the same result.
- Both scripts read the position of their target directly. A real player has only the signs.
- Both scripts also go home at a blight warning or from round 17 on. This causes the retreats.

## Not done
- `docs/` can still say damage 5, because I must not change that folder.
- Two temporary files of mine stay in `/tmp`: `bb-panel.png` and `bb-edit/edit_core.py`. The delete command needs approval.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 312,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 16,
  "rejected_actions": 9,
  "sessions": 4
}
```

## Next step
Next step: Slice 9: salvage wrecks, two strong cards, and three usability fixes

See next-steps.md.
