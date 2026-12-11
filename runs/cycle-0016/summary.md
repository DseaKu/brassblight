# Cycle 0016

## Build
Passed the gate. Game changed: true.

All four tasks are done and the gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (160 tests). The acceptance command `cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png` saved a **1280x800** PNG and exited with code 0. I opened the image: the hex map, sprites, HP bars, highlights, the threat line and the side panel all show.

**What I changed**
1. **Flank +10:** `FLANK_BONUS` is now 10 in `game/core/src/game.rs`. I updated every test and text that hard-coded +20, and most expected chances are now computed from the constants. Two tests needed new setups to prove the same rule:
   - `ai.rs` (`enemy_ai_prefers_best_hit_chance`): with +10, no enemy attack can reach two different raw totals above 95. The enemy part is now a clamped tie with equal raw totals (100). I added a check with a squad attacker (raw 120 against 110, both clamped to 95) to keep proving that the clamped chance is what counts.
   - `threats_best_chance_then_lowest_hp`: Ada now stands on a ridge and Brask on scrub, so Brace still creates an exact tie (50% and 50%).
2. **`game/sprites` (`brassblight-sprites`, no Bevy):**
   - `assets/style.toml` holds 23 named colours, the 16x16 sprite size and the 1-pixel outline key.
   - The crate reads that file and the manifest with `include_str!`. It has the `Sprite` type with `to_rgba`, one module per sprite and the `sprite(id)` lookup.
   - Placeholder sprites exist for all 11 ids. The terrain tiles use a hex shape that fits together exactly on the map.
   - `assets/manifest.toml` now has all 11 ids at status `draft`; the two existing descriptions are unchanged.
3. **`game/render` (`brassblight-render`, Bevy `=0.20.1`, audio off):**
   - It reads only `Game::snapshot`, the events and the legal actions, and every change goes through `Game::act`.
   - It draws the map, units, HP bars, rings for the active unit and legal targets, and the threats (a red line with the hit chance, purple ring on the step hex).
   - The panel shows round, turn order, active unit, hand, units, threats, the legal actions with their click or key, the last 10 events and the outcome.
   - Controls are click, keys 1–9 (then click for Jab), E, R and Esc.
   - `--seed`, `--actions` and `--screenshot` work. Screenshot mode turns off the window plugin and renders into an offscreen image. Mined rocks are drawn as rubble; the renderer works this out by comparing with the start map.
4. **`game/render/README.md`:** how to build and run, the controls and the screenshot mode.

I also changed the workspace `Cargo.toml` (new members, plus `bevy` and `toml` dependencies), and `Cargo.lock` changed with it.

**Tests added**
- **Sprites (10):** the style file is valid and bad style files are rejected; hex colours; every sprite has the manifest size; only palette keys are used; the manifest and the sprites match; every renderer id has a sprite; the dark outline rule; tiles fill the hex shape; RGBA bytes.
- **Render (24):**
  - Hex-to-pixel maths, and the round trip pixel → hex for every hex centre and every sprite pixel at scales 1, 2, 3 and 5.
  - Neighbouring hexes don't overlap; scale fitting; screen-to-world conversion; the map fits left of the panel.
  - Click → move, attack, climb, mine and flank (only when it is the one action on that hex), and Jab targets. Keys, including end turn and restart, and the panel hints.
  - The same mapping on a real game; `--seed`, `--screenshot` and `--actions` parsing; the actions file; full click and key flows.
  - That the same seed and actions give the same state; reading the snapshot; rubble detection; the panel contents and the game-over text.

**Not done or not verified**
- I could not run screenshot mode with `DISPLAY` and `WAYLAND_DISPLAY` unset: that command needed approval here. From the code, screenshot mode creates no window and never connects to a display. It does still need a GPU driver that Bevy's renderer can use; this machine has an AMD card with Vulkan.
- I ran `--actions` with screenshot mode (it worked), but I did not try the window mode by hand. Its input and drawing use the same tested functions.
- The headless MCP server is unchanged.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 138,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 6,
  "rejected_actions": 3,
  "sessions": 4
}
```

## Next step
Next step: Expedition slice 1 — large map, fog of war, dormant enemies, extraction

See next-steps.md.
