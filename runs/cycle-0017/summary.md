# Cycle 0017

## Build
Passed the gate. Game changed: true.

Expedition slice 1 is in, and the gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (181 tests). The working tree already held a partial attempt at this step (map, fog, dormant, extract and text output mostly written in core, render not compiling, 15 core tests failing). I finished it rather than starting over. Only files in `game/` changed.

## What changed
- **Map (`map.rs`, `game.rs`):** radius 12 (469 hexes), still one roll per hex. The landing zone (the 3 start hexes plus their neighbours) is forced to plain. A pass without randomness then turns every passable hex the landing zone can't reach into rock.
- **Fog of war (new `vision.rs`):** sight range 5. A hex is seen if no rock or ridge lies strictly between it and a squad unit on a straight hex line. Each hex is unseen, remembered or visible. Fog updates after every action, death and extraction. Enemies out of sight are hidden from the text map, the unit list, THREATS, the JSON and the logged moves, and show as `unknown enemy` / `null` in the turn order. A squad unit can only attack enemies in sight. The rule is in a `VISION:` line of the rules text.
- **Dormant enemies:** 6 Blightlings (a–f, speeds 6, 5, 4, 3, 3, 2). They spawn at least 8 hexes from (0,0) and at least 3 apart. They wake when a squad unit comes within 4 or when they are hit, without using the rng. A dormant enemy's turn passes with no AP and no log line.
- **Extraction:** new `extract` action (0 AP, landing zone only). The new `Outcome::Retreat` covers extracting with fewer than 3 kills. The start text, outcome text, snapshot fields and rules text are updated.
- **Output:** text map rows are at most 80 characters, with remembered hexes as `, ; ~ %`, unseen hexes blank, `L` for the landing zone and a fog legend. Each JSON tile has `visibility`, and `landing` on landing-zone hexes; unseen tiles have no `terrain`. New `ENEMIES:` header line, and `draw N, discard M` in the ROUND line and the action list header.
- **Small fixes:** the mine message now reads "breaks into scrub (passable, cover -25)", and "rubble" no longer appears in any player text.
- **Headless:** the 4 tool names are unchanged. The MCP instructions and tool descriptions now cover fog, dormant enemies, extract and the new goal.
- **Render:**
  - **Screen size:** I changed the screen from 1280×800 to 1600×900. At the old size, radius 12 only fits at scale 1 (16 px hexes, unreadable). It now fits at scale 2, computed by a new `layout::fit_scale`. Since the README said 1280×800, anything that expects that size will need updating.
  - **Drawing:** unseen hexes aren't drawn, remembered hexes are dimmed, the landing zone gets a white ring, and hidden enemies aren't drawn. `X` extracts, and the panel shows the enemy count, `?` for hidden enemies in the turn order and the RETREAT outcome. The README is updated.
- **Screenshot timing fix:** the first screenshot showed only text and no sprites. The old 10-frame warm-up came before the sprite shaders had compiled. It now waits at least 120 frames and 1.5 s.

## Tests added
- **Core:**
  - Map: 469 hexes, landing zone plain, everything connected, seeds 1–20.
  - Spawns: distances and the 6 glyphs a–f, seeds 1–20.
  - Vision: open sight, rock and ridge blocking, range, remembering, and mining a rock revealing the hex behind it.
  - `fog_hides_enemies_out_of_sight` and `hidden_enemy_moves_are_not_logged`.
  - Dormant enemies stay idle for 3 rounds, wake at range 4, wake when hit, and keep hunting.
  - Extract is only legal on the landing zone; victory, retreat and defeat; parse round trip.
  - `replay_under_fog_with_moves_mine_and_extract`, plus updates to the existing replay tests.
- **Render:** `fit_scale` for radius 12, `X` only extracts when legal, the hex-to-pixel round trip over all 469 hexes, the view of the fog, and the mined-rock sprite.
- **Headless:** `observe` shows fog, the landing zone and `ENEMIES:`, plus a scripted session (walk away, come back, extract, retreat).

## Results
- **Screenshot:** `--seed 4` wrote a 1600×900 PNG and exited 0. It shows a small visible area around the squad at scale 2 with the rest of the map blank, teal move rings and the white landing-zone rings, with the panel reading "6 remain … 6 out of sight". A second run with an actions file showed remembered hexes dimmed correctly.
- **Measured number:** in all 20 of seeds 1–20, the scripted squad woke its first enemy within 12 rounds, always in round 1 or 2. The map is not too big to reach an enemy.

## Not done / notes
- `harness/` doesn't read outcome strings, so no metrics change is needed.
- The sprite asset is still named `rubble` internally; renaming it would mean changing the sprites crate and the manifest. No new visible entity type, so the manifest is unchanged.
- No balance changes.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 141,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 7,
  "rejected_actions": 12,
  "sessions": 4
}
```

## Next step
Next step: Expedition slice 2: multi-hex `go`, scouting signs, fog fixes, keep cards when no enemy is in sight

See next-steps.md.
