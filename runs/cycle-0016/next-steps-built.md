# Next step: Render mode for human players (Bevy window, placeholder pixel art, mouse input), plus flank +10

> Written by the human/harness owner, not by the logic lead. Graphics are pulled forward from MVP 4,
> so that a human can play MVP 1. Logic work (MVP 2) continues after this step.

## Why
- MVP 1 (tactical core) is complete. The game is text only, so the human owner cannot test it.
- Design §6: logic and rendering are separate, and the text mode and the render mode use the same game state.
- The asset orchestra (artist and reviewer agents) needs a render mode that can save screenshots, and a sprite
  framework that agents can extend one file at a time.
- The flank bonus change (+20 → +10) from the last planning step is small, so it is part of this step.

## Tasks
1. **Flank +10** (`game/core/src/game.rs`): change `FLANK_BONUS` from 20 to 10. Update every test, comment and
   text that hard-codes the old value. Where possible, compute expected chances from the constants. Each test must
   still prove the same rule; change a test setup rather than weaken an assertion.
2. **Sprite crate `game/sprites`** (`brassblight-sprites`, no Bevy dependency):
   - `assets/style.toml`: palette (at most 24 named colours, steampunk brass/copper/teal plus alien green/purple),
     sprite size 16x16, 1-pixel dark outline rule. The crate reads the palette from this file at build time
     (`include_str!`) and fails a test if the file is invalid.
   - A `Sprite` type: width, height, and rows of palette characters (one char per pixel, `.` = transparent),
     plus `to_rgba(&Palette) -> Vec<u8>`.
   - One module per asset in `game/sprites/src/sprites/<id>.rs`, each with `pub const SPRITE: Sprite`.
     A registry function `sprite(id: &str) -> Option<&'static Sprite>`.
   - Placeholder sprites (simple but recognisable) for every id the renderer needs: `plain`, `scrub`, `rock`,
     `ridge`, `rubble`, `ada`, `brask`, `cog`, `blightling`, `cursor`, `highlight`.
   - Add every new id to `assets/manifest.toml` with status `draft` (the existing entries change from
     `needs-sprite` to `draft` when a placeholder exists). Keep the existing descriptions.
   - Tests: every sprite has the size from the manifest, uses only palette characters, and every manifest id has a
     sprite.
3. **Render crate `game/render`** (`brassblight-render`, binary `brassblight-render`, Bevy `=0.20.1`, the same
   version as `bevy_ecs`; disable the audio features):
   - Uses `brassblight-core` for all rules and state. No game rules in the render crate.
   - Draws the hex map with the sprites (nearest-neighbour scaling, integer scale, pointy-top hexes, the same
     axial coordinates as the text mode), the units, the active unit highlight, HP bars, and the enemy THREATS.
   - A side panel with text: round, turn order, active unit with AP, hand of cards, the last 10 events, and the
     outcome when the game is over.
   - Input: left click on a hex = move there if it is a legal move, or attack the enemy there if that is legal,
     or climb/mine/flank if that is the only legal action for that hex. Number keys 1–9 = play the card in that
     hand slot (then click a target if the card needs one). `E` = end turn. `R` = restart with the same seed.
     The panel lists the legal actions with their key or click.
   - Options: `--seed N`; `--screenshot PATH` renders the start state (and `--actions FILE`, one action text per
     line, applied first if given), saves one PNG to PATH and exits. This mode is for the asset reviewer agents
     and must work without user input and without a display (no DISPLAY or WAYLAND_DISPLAY over SSH):
     render to an offscreen image target, not to a window.
   - Put the input mapping and the hex-to-pixel maths in plain functions with unit tests (no window in tests).
4. **Docs for humans:** `game/render/README.md`: how to build and run, the controls, and the screenshot mode.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`.
- Tests for: flank constants (task 1), sprite size/palette/manifest checks (task 2), hex-to-pixel and
  pixel-to-hex round trip, and the click → action mapping for move, attack and end turn (task 3).
- `cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png` writes a PNG and exits with
  code 0. Report the image size. If a display is not available, report the exact error.
- The headless MCP server and its tool names are unchanged, apart from the flank numbers.

## Out of scope
- Animations, sound, menus, save games.
- Final art: placeholders are enough. The asset orchestra improves the sprites later.
- New rules or balance changes other than task 1.
- Changes to `harness/`, `tools/`, `docs/`, `harness.toml`.
