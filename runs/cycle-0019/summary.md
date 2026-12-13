# Cycle 0019

## Build
Passed the gate. Game changed: true.

Slice 3 is implemented, and the full gate passes. `cargo build --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` are clean. `cargo test --workspace` passes: 151 core, 20 headless and 30 render tests.

**What I changed**
- **Signs** (`vision.rs`, `game.rs`):
  - `SENSE_RANGE` is now 6, and the bands are `1-3` and `4-6`.
  - Signs with the same unit, direction and band merge into one. `Sign` has a new `count` field, which is also in the JSON.
  - A merged sign ends with ` (N hidden)` when N ≥ 2. The sort order is the same.
  - I updated the SENSING rules line and the MCP instruction text.
- **Blight** (`game.rs`):
  - The level goes up by 1 at each round start after round 3, to a maximum of 12. It uses no randomness.
  - At 12, each squad unit loses 1 HP at the start of its turn and logs `The blight burns Ada: -1 HP.` A unit at 0 HP dies through the normal death and defeat code. I made `destroy` accept the active unit for this case.
  - The level shows in three places: the first line as `BLIGHT x/12 (rises by 1 each round from round 4)`, the JSON as `blight: {level, limit}`, and a new `BLIGHT:` rules line.
  - Each rise adds a `The blight grows: ...` event, which the step did not ask for.
- **Kills header:** the ENEMIES line already showed "N more kills needed", but not the `k/3` form. So I added `KILLS k/3` to the first line.
- **Hand and AP:**
  - The first line now says `piles: draw X, discard Y`.
  - A new core function, `Game::action_notes()`, makes the `HAND NOTE: ...` and `NOTE: 1 AP left; an attack costs 2. Cards that cost 1 AP: ...` lines. The headless server adds them at the end of the LEGAL ACTIONS list.
  - New keep rule: a unit keeps its hand when it has fewer than 2 AP and no enemy was in sight at its turn start. The game remembers that state in a new field, `enemy_at_turn_start`. The event is `Ada keeps the unplayed hand (an enemy came into sight during the turn): aim.`
  - The rules text and the card deck text describe the new rule.
- **Actions header:** the old `not listed: go ...` part is now `ALSO ALWAYS AVAILABLE: go q r (walk up to your AP toward a known hex; not listed), extract (on L)`. I added "not listed" so that players know `go` is not in the list.
- **Render:**
  - The panel has a new `Blight x/12` line under the minerals line, and the `Signs:` line shows `x2` for merged signs.
  - `count` and `blight` use `#[serde(default)]`, so older JSON still loads.
  - I updated `README.md`.
  - The screenshot smoke test (seed 4) shows the new Blight line correctly.

**Tests I added**
- Core:
  - `no_sign_beyond_six_hexes`
  - `signs_merge_same_unit_direction_and_band`
  - `blight_rises_each_round_after_round_three`
  - `blight_at_the_limit_burns_each_squad_unit_at_its_turn_start`
  - `replay_gives_the_same_blight_and_hp`
  - `hand_note_lists_the_cards_that_would_be_discarded`
  - `note_when_too_few_ap_for_an_attack`
  - `go_into_sight_with_one_ap_keeps_the_hand`
  - `enemy_in_sight_at_turn_start_still_discards`
  - `slice3_measurements`
- Headless: `actions_list_warns_about_cards_and_ap`. I also rewrote `observe_shows_signs`, because no seed has a sign at round 1 now.
- Render: `panel_shows_blight`. I also rewrote `panel_shows_signs`.
- I updated the old tests that looked for the previous header and rules texts.

**Measured numbers (seeds 1–20)**
1. **Sign at round 1:** 0 of 20 seeds (before: 20 of 20).
2. **Rounds to the first sign** (3 hexes per round in each of six directions): min 1, median 1, max 2. A sign appears before the map edge in 95 of 120 seed-and-direction pairs. The best direction needs 1 round in 15 seeds and 2 rounds in 5 seeds. This count does not include terrain or fog.
3. **First wake within 6 rounds:** 20 of 20 seeds, in rounds 1–3. The script is the slice 2 `sign_policy`:
   - The active unit attacks if it can.
   - If not, it uses `go` to the reachable hex in the direction of its own sign (else the first sign) that needs the most steps.
   - With no sign, it goes to the reachable hex farthest from (0, 0).
4. **Blight:** the level is 5 at round 8. It reaches 12 at round 15, not round 12. The step text says "round 12", but its own formula (round 4 → 1) gives round 15.

**What I did not do**
- I did not change hit chance, damage, HP, AP, decks or the win goal.
- I did not add sprites or manifest entries, because there is no new visible entity.
- `runs/` and `STATUS.md` were already changed before I started. I did not touch them.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 157,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 10,
  "rejected_actions": 8,
  "sessions": 4
}
```

## Next step
Next step: Slice 4: dormant enemies keep hands, shorter contact distance, batched `act`, compact `act` output

See next-steps.md.
