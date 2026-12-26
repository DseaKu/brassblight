# Cycle 0045

## Build
Passed the gate. Game changed: true.

Slice 25 is done, parts A, B and C. `cargo build`, `cargo clippy -D warnings` and `cargo test` all pass on the whole workspace. The ranges of `slice11_measurements_rush_and_grow` and `slice15_measurements` are unchanged, and I did not run `cargo fmt`.

## What changed

**Core: `go`**
- `go` accepts every map hex, seen or unseen. It never reads the terrain or units of an unseen hex.
- After each step it checks the rest of the path. If new ground blocks it, the walk continues on a new path in the same action, and the result says `The route changed: new ground came into sight.` `Whole route:` counts the steps done plus the newest path.
- It stops with the reason when the target turns out to be rock or a ridge, or when no path is left.
- When two paths have the same length, it takes the one over seen hexes only. The step did not specify this.
- `GoPreview` has a new flag, `through_unseen`. The landing walk, extract warnings and walk home still use known hexes only.

**Core: warnings and FAR SIGN**
- **Aim:** it warns when no enemy is in range. It suggests moving first only if the AP can pay for Aim, the move and a hit. With 3 AP this is rare, so the text usually says `too few AP to move into range and attack`.
- **Salvage:** it warns when no AP are left for the new cards and the end of the turn would discard them.
- **FAR SIGN:** the line ends with `(not the Brassback)`, or the name of that planet's apex, while the apex lives.

**Texts and window**
- The rules text, `GO_HELP`, `INSTRUCTIONS`, the tool descriptions, the help screen and the render README are updated.
- The radial menu offers `Go` on unseen hexes. The menu and the hover text show, for example, `Go: 8 steps, into unseen ground`.

## Tests
- **Core:** the new file `go_tests.rs` covers all the listed core cases, including fog safety and player 1's seed.
- **Headless:** one new test for `go` to an unseen hex.
- **Render:** new tests for the menu, the text and its position, and mouse-only walking into the fog.
- I changed old expectations only where they depended on the new behaviour or texts.

## Screenshot (1280x720, menu on unseen hex (-4, -4))
`Go / 3 AP 8 steps` is above the marked hex and `Go: 8 steps, into unseen ground` is below it. The hex stays free. The text box was too wide and covered Cog's card, so I made it as narrow as its text; now it only touches the card's edge.

## Measurement (seeds 1 to 20)

| Planet | Apex in sight by round 8 | `go` actions | Stopped with "no path" | Target blocked | New route |
|---|---|---|---|---|---|
| Rustmoor | 20 of 20 (rounds 1–3) | 49 | 0 | 0 | 21 |
| Fume Fen | 20 of 20 (rounds 2–4) | 58 | 0 | 0 | 15 |
| Iron Reach | 20 of 20 (rounds 2–5) | 71 | 0 | 2 | 24 |

## For the next step
A new route can cost steps. In player 1's case, `go 0 -5` no longer stops at the ridge and uses all 3 AP. The known route is then 10 steps instead of 6, and Ada ends the turn at (0, -1).

Nothing in the step was left out.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 291,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 11,
  "rejected_actions": 22,
  "sessions": 4
}
```

## Next step
Next step: Slice 26: `march`, a travel order for the whole squad through quiet ground

See next-steps.md.
