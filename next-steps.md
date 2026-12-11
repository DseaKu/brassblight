# Next step: Expedition slice 1 — large map, fog of war, dormant enemies, extraction

## Why
- MVP 1 (tactical core) is complete. All 4 sessions in cycle 16 won in round 5–6, with 0 or 1 squad deaths and only 3 rejected actions in 138. The hit-chance breakdown, THREATS preview, flank, aim and auto end-turn all worked, and every report confirms they match the logs. Only small wording issues remain.
- The same boredom comes up in all four reports:
  - Players: "long stretches of standing still and attacking adjacent enemies" (p1), "the map was flat… ridges and rocks only relevant at the start" (p2), "mid-game wait for enemies to walk into range" (p3), "the enemies never did anything except walk up and hit" (p4).
  - Cause: the fight runs on a 127-hex map (radius 6), where enemies start in sight and walk straight in. Terrain, scouting and positioning rarely matter.
  - Minerals are a dead resource, and mining was used 0–2 times per session.
- Design §5 puts MVP 2 (Expedition) next. It needs a large map with fog of war, resources, threats, one roaming apex monster, mutation and extraction. That is too much for one session, so this step is slice 1:
  - A large map.
  - Fog of war.
  - Enemies that stay dormant until the squad is seen.
  - A landing zone and extraction.
- This addresses pillar 4 ("exploration and battle are the same mode"). It also makes terrain, rocks and ridges matter, because they will block vision.
- Do not tune balance now. Aim, flank and enemy hit chances are all reported as strong. Dormant enemies and a bigger map change the pacing, so balance should be retuned after the next playtest.
- Small fixes from the reports:
  - Three players (p3, p4, and p1 indirectly) found the mine message confusing: "breaks into rubble (scrub: …)" while the map says `scrub`.
  - The draw pile size is only in the full text view. Three players asked when a reshuffle happens.
- Checked and not a bug, so do not touch it:
  - `Ada discards the unplayed hand: X` is only logged when the hand is non-empty (`game.rs:620-626`).
  - The "retreat did not work" claim (p3) was a 1-hex move, which is inside the enemy's reach by the stated rules.

## Tasks
1. **Larger map** (`game/core/src/map.rs`, `game.rs`):
   - Change `Game::MAP_RADIUS` from 6 to 12 (469 hexes). Keep generation as one `rng.below(100)` per hex, so a seed still gives a deterministic map.
   - Add a post-generation pass that guarantees a connected passable area. It must contain the landing zone and every enemy spawn. Do this by turning unreachable passable islands into rock or by re-rolling blocked hexes with the same rng.
   - The squad still lands at (0,0), (1,0), (0,1), as before. The landing hex set is the three start hexes plus their neighbours, and all of them are forced to `Plain`.
2. **Fog of war** (`game.rs`, new `game/core/src/vision.rs` if it keeps `game.rs` smaller):
   - Add constant `VISION_RANGE = 5` (hex distance). Rock and ridge hexes block line of sight. Define line of sight with a simple deterministic rule, for example: a hex is visible if a straight hex line from the viewer passes through no `Rock` hex strictly between the two, and the target is within range. Document the rule in the rules text.
   - Each hex has one of three states: `unseen`, `remembered` (seen before, not visible now) or `visible`.
   - Visibility is the union over living squad units. Update it at the start of the game, after every squad move, climb and flank, after a mine (the rock becomes scrub and stops blocking), and when a unit dies.
   - Enemies on non-visible hexes are hidden from all outputs for the squad. Hide them in the map, the unit list, the turn order (show `?` for the position, or an entry such as `unknown enemy`) and the THREATS text. Hide the following too:
     - Their positions in the JSON snapshot (omit or set `null`).
     - The enemy's hit chances.
     - Events about hidden enemies' moves. Attacks on squad units are still reported, because the attacker is then adjacent or in range and visible.
   - Hidden does not mean the enemies stop existing. The turn order keeps a stable size, so the player still knows how many enemies remain.
3. **Dormant enemies** (`game/core/src/ai.rs`, `game.rs`):
   - Enemies start `dormant`. A dormant enemy does nothing on its turn: it logs nothing the player can see and spends no AP.
   - A dormant enemy wakes (becomes `hunting`) when it is within `ALERT_RANGE = 4` of any squad unit, or when it is damaged. A woken enemy keeps hunting for the rest of the game, using the existing `ai::choose_action`.
   - Make this deterministic and independent of the rng, so replay tests still pass.
   - Re-do enemy spawns in `pick_enemy_hexes`: spawn them far from the landing zone, at least `ENEMY_MIN_DISTANCE = 8` from (0,0) and at least 3 hexes from each other. Keep "draw positions after the map, before the decks" so the order of rng draws is documented and tested.
   - Add one more enemy group for the bigger map: 6 Blightlings in total (a–f) with speeds 6, 5, 4, 3, 3, 2, still `ENEMY_MAX_HP = 12`. Check that the turn-order text, glyph code (`a`..`f`) and the render crate's unit list handle 6 enemies. The squad does not have to kill all of them (see task 4).
4. **Extraction and the end condition** (`game.rs`):
   - New basic action `extract` (cost 0 AP, text `extract`, parseable). It is legal when the active squad unit stands on a landing-zone hex. It removes that unit from the map and marks it `extracted`.
   - The game ends in `Victory` when all squad units are extracted or dead, with at least 1 extracted, and at least `KILLS_REQUIRED = 3` enemies are destroyed. If the squad is extracted before the third kill, the outcome is a new variant `Outcome::Retreat` (not a win). `Defeat` stays "all squad units destroyed".
   - Extraction is still turn-based. An extracted unit leaves the turn order.
   - Update `check_outcome`, the outcome text, the snapshot, the rules text and the legal-actions list, the parse round trip, and `harness/` metrics only if it reads `outcome` strings from the snapshot. If the metrics code needs a change, report it and do not edit `harness/`.
   - The start text becomes: "The squad lands… Destroy at least 3 Blightlings and extract at the landing zone."
5. **Text and JSON output** (`game.rs`, `game/headless/src/main.rs`, MCP instructions text):
   - The text map must cover radius 12 and not exceed what an agent can read. Show only `visible` hexes with full glyphs, `remembered` hexes in a distinct lowercase or dim glyph (for terrain, for example `,` for plain), and `unseen` hexes as a space. Add a legend line for the fog glyphs.
   - JSON `tiles`: each tile gets `visibility: "unseen" | "remembered" | "visible"`. Unseen tiles omit `terrain`. Keep every field the render crate and the metrics read today (`terrain`, `q`, `r`, `units`, `threats`).
   - Always show the landing zone (`L` marker in the text map; `landing: true` on the tile).
   - Show the number of enemies not yet destroyed and the kills so far in the state header (`ENEMIES: 6 remain (3 more kills needed)`). This is all the player can know about hidden enemies.
6. **Small fixes from the reports** (`game.rs`):
   - Mine message: "breaks into scrub (passable, cover -25)". Do not call the result "rubble" in any text, comment or test. Update the headless tests that assert the old wording (`game/headless/src/main.rs:485`, `game.rs:1210`, `game.rs:3661-3666`, `game.rs:3877`).
   - Add `draw N, discard M` for the active unit to the compact state or to the end of the action list header. The full per-unit line stays.
7. **Render crate** (`game/render`):
   - It must compile and run with the new snapshot. No new art is required, but:
     - Fit the camera or scale so radius 12 is visible (integer scale; compute it in a plain function with a unit test).
     - Draw `unseen` tiles as nothing (background), and `remembered` tiles dimmed (a half-transparent dark overlay, no new sprite needed).
     - Draw the landing zone with the existing `highlight` sprite, or a tint.
     - Do not draw hidden enemies.
     - Add the `extract` action to the click and key mapping: the key `X` extracts the active unit when legal. Show it in the side panel action list.
     - Update the existing `view` test that expects 127 tiles (`game/render/src/view.rs:190`) to read the constant.
   - Run the screenshot mode once: `cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png`. Report the image size and what it shows.
8. Update `docs/`-independent docs only: `game/render/README.md` (new key `X`, fog) and the rules text inside the game. Do not edit `docs/DESIGN.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
- Unit tests the builder must add (core):
  - Map: radius 12 has 469 hexes. The landing zone is all `Plain`. All enemy spawn hexes are passable and reachable from (0,0) over passable hexes (check this for seeds 1..20). The same seed gives the same map.
  - Vision: a unit sees a hex within range in the open, and does not see the same hex behind a `Rock`. A hex out of range is not visible. A ridge or rock blocks the line. A hex seen once is `remembered` after the unit moves away. Mining a blocking rock makes the hex behind it visible.
  - Fog hiding: a hidden enemy's position does not appear in the text map, the unit list, the THREATS text or the JSON snapshot. It appears after it becomes visible. The enemy count in the header stays correct.
  - Dormant AI: a dormant enemy outside `ALERT_RANGE` does nothing for several rounds (position and AP use are unchanged). It wakes at distance ≤ `ALERT_RANGE`. It wakes when damaged. A woken enemy keeps hunting after the squad moves away.
  - Spawns: every enemy is at distance ≥ `ENEMY_MIN_DISTANCE` from (0,0) and ≥ 3 from other enemies (seeds 1..20). There are 6 Blightlings, with glyphs a–f.
  - Extraction: `extract` is legal only on a landing-zone hex for a squad unit. It removes the unit from the map and the turn order. With ≥ 3 kills and all units extracted or dead, the result is `Victory`. With fewer than 3 kills it is `Retreat`. All units dead gives `Defeat`. Parse round trip for `extract`.
  - Determinism: the replay test (`replay_is_deterministic` style) includes moves, an extract, and a mine under fog.
  - Mine wording: the result text contains "breaks into scrub" and not "rubble".
- Unit tests (render): the integer-scale function fits radius 12 in the target window size. The key `X` maps to `Action::Extract` only when it is legal. The existing hex-to-pixel round-trip test is still valid for the new radius.
- Headless MCP: tool names `observe`, `actions`, `act`, `log` are unchanged. The `observe` output includes fog, the landing zone and the `ENEMIES:` line. A short scripted session (walk away from the landing zone, return, `extract`) is covered by a headless test.
- `cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png` writes a PNG and exits with code 0. Report the image size.
- The builder reports one measured number: for seeds 1..20, in how many seeds a simple scripted squad (walk toward the nearest enemy hex found via the test API and attack) wakes the first enemy within 12 rounds. This shows the map is not too large to ever reach an enemy.

## Out of scope
- The roaming apex monster, mutation, resources other than minerals, points of interest, traps and other threats (later MVP 2 slices).
- Any balance change to hit chance, damage, HP, AP, cards or flank. Do not change Blightling stats other than adding 3 more of them.
- Using minerals, materials or run rewards. Minerals stay a counter.
- New sprites, animations, sound, menus, save games.
- Changes to `harness/`, `tools/`, `docs/`, `harness.toml`.
- Splitting `game.rs` beyond adding `vision.rs`. A big refactor is not needed.
