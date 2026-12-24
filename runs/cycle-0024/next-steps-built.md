# Next step: Slice 8: the apex monster "Brassback", and two extract and blight fixes

## Why
- **MVP 2 has no apex monster.** Pillar 1 says that the goal is to hunt one large apex. The goal now is 3 Blightling kills.
- **Mutation exists, so the apex can come now.** All 4 sessions use `mutate`, 34 times in total.
- **The current goal ends early.** All 4 sessions end in VICTORY, in rounds 11 to 15. One unit dies in total (Ada, p2).
- **The squad has no strong target.** The logs show 11 enemy hits on squad units in 4 sessions. p1 says that the Blightlings are too weak.
- **Long walks are boring.** All 4 players report this. A permanent apex sign gives each walk a target.
- **Bug: a unit loses `extract` after its last AP.**
  - `extract` costs 0 AP, but the turn ends automatically at 0 AP (`game.rs`, `act`).
  - p3 log: Cog reaches the landing zone with the last AP. The next `extract` applies to Brask and fails.
  - The builder of slice 7 reports the same limit for the blight warning.
- **Bug: the BLIGHT line is wrong.**
  - `blight_text` says `at the limit each unit loses 1 HP per turn`.
  - A unit burns when its own mutation is 12. Kills change this round. p2 reports the problem.

## Tasks
1. **Fix `extract` at 0 AP** (`game/core/src/game.rs`, `act`):
   - Do not end the turn automatically at 0 AP when all these conditions are true:
     - The active squad unit stands on a landing hex.
     - The unit starts this turn outside the landing zone, or the apex is dead.
   - LEGAL ACTIONS then shows `mutate` (if there is an offer), `extract` and `end_turn`.
   - Keep the rule `arrival >= death_round` in `blight_warnings`.
2. **Fix the BLIGHT line** (`blight_text`):
   - Below 12: `BLIGHT 8/12 (rises each round; a unit loses 1 HP per turn when its mutation is 12: blight + 2 per own kill)`.
   - At 12, keep the current text.
   - Use the constants in the format string.
3. **Add the apex** (new module `game/core/src/apex.rs`):
   - Name `Brassback`, id 10, map glyph `A`, faction enemy.
   - `APEX_HP` 24, `APEX_DAMAGE` 5, speed 4, 3 AP, range 1.
   - It spawns at distance 9 to 11 from (0, 0), on a free and reachable hex.
   - Use a separate `Rng` from the seed. Maps, Blightling spawns, decks, offers and attack rolls must not change.
4. **Roam and hunt:**
   - At the start, the Brassback roams. On each of its turns, it moves 1 hex toward a waypoint.
   - A waypoint is a passable hex at distance 6 to 11 from (0, 0). The apex `Rng` selects it.
   - A roaming Brassback never enters a hex at distance less than 6 from (0, 0).
   - It selects a new waypoint when it arrives or when no path exists.
   - It starts to hunt when a squad unit is within `ALERT_RANGE`, or when it takes damage. It then hunts until the game ends.
   - A hunting Brassback uses the current enemy AI (`ai.rs`).
   - A roaming Brassback does not cause a card discard, the same as a dormant enemy.
5. **Carapace (grow before you hunt):**
   - `APEX_CARAPACE` is 2. Each squad hit on the Brassback does 2 less damage.
   - Each mutation level of the attacker ignores 1 point of the carapace.
   - The minimum damage is 1. The rule applies to `attack` and `play jab`.
   - Show the result in the actions list and in the hit event, for example `HIT for 2 damage (carapace -1)`.
6. **New goal:**
   - VICTORY: the Brassback is dead, and at least 1 squad unit extracts.
   - RETREAT: at least 1 unit extracts, and the Brassback is alive.
   - DEFEAT: all squad units die.
   - Remove `KILLS_REQUIRED`. Blightling kills stay optional and give mutation as before.
   - Log `The Brassback is destroyed. Return to the landing zone.`
   - Update the start event, the extract message, the outcome texts and `return_hint`.
7. **Apex sign:**
   - While the Brassback is alive and out of sight, always show this line:
     `APEX SIGN: the Brassback is to the NE of Cog [3], 10-12 hexes away`.
   - Use the nearest squad unit. Use the bands 1-3, 4-6, 7-9, 10-12 and 13+.
   - Do not include the Brassback in `SIGNS` or `FAR SIGN`.
8. **State, batch and texts:**
   - Add a JSON object `apex` with `state` (`roaming`, `hunting`, `dead`), `sign`, and `hp` when in sight.
   - Do not show the position of an apex that is out of sight.
   - THREATS shows that a roaming Brassback does not attack. It also shows when the Brassback starts to hunt.
   - A batch stops when the Brassback comes into sight.
   - Update the rules text, the MCP instructions and the tool descriptions.
9. **Render** (`game/render`):
   - Show the Brassback with the glyph `A`. `UnitView::glyph` currently uses the last word of the name.
   - Use the `blightling` sprite for now.
   - Update `game/render/README.md`.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- Core tests that the builder must add:
  - A unit that enters the landing zone with its last AP can `extract` in the same turn.
  - A unit that starts in the landing zone and uses all AP ends its turn automatically, while the apex is alive.
  - The BLIGHT line does not contain `each unit` below the limit.
  - For seeds 1..5, the map, Blightling spawns and hands do not change.
  - The same seed and the same actions give the same apex path.
  - A roaming Brassback stays at distance 6 or more from (0, 0) for 40 turns.
  - The Brassback starts to hunt at distance 4 and after damage.
  - Attack damage at mutation levels 0, 1 and 2 is 1, 2 and 3. Level 0 with `claw` gives 2.
  - A jab always does at least 1 damage.
  - VICTORY, RETREAT and DEFEAT follow the new goal. Three Blightling kills alone do not give VICTORY.
  - The apex sign shows the correct direction and band. The sign is absent when the apex is in sight or dead.
  - The JSON state does not contain the position of a hidden apex.
- Headless tests:
  - A batch stops when the Brassback comes into sight.
  - `observe` shows the apex sign as text and JSON.
- **Measurement** for seeds 1..20, with two scripts:
  - `rush` goes directly to the Brassback.
  - `grow` kills 2 Blightlings first.
  - Both scripts fight, take the first offered bonus and then extract.
  - Target: `grow` wins 8 to 16 games, and `rush` wins fewer games than `grow`.
  - To reach the target, you can set `APEX_HP` from 18 to 36 and `APEX_DAMAGE` from 4 to 6.
  - Write these numbers in the commit message: victories, retreats, defeats, squad deaths and the median end round.
  - If you cannot reach the target, report the best values and the reason.

## Out of scope
- Apex tracks, apex parts, materials and apex special attacks.
- A second apex type, pack behavior and new Blightling types.
- A pilot that mutates completely and becomes an enemy.
- Changes to Blightling stats, blight constants, mutation levels, bonuses, cards, the discard rule or hit chance values.
- A use for minerals.
- New sprites, new keys or panel layout in the render mode, sound, menus and save games.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
