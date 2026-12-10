# Cycle 0003

## Build
Passed the gate. Game changed: true.

All of the step is built, and the full gate passes: `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (40 tests). I changed only four files under `game/`.

**What changed**
- **Recent events in `observe`** (`game/headless/src/main.rs`): `observe` now starts with `RECENT EVENTS (last 15; use the log tool for more)`, in the same `[round N] text` format as `act`. The first call shows the landing text and Blightling a's opening turn. I updated the `observe` tool description, and the `actions` description now says that attacks show their hit chance.
- **RULES line** (`render_text`): it replaces the old `Rule:` line, and the `Goal:` line stays. The legend now reads `" scrub (cover: -25% to hit a unit on it)`.
- **Reasons for rejected actions**: a new private `illegal_reason` checks in the order the step gives. The error is now `'<action>' is not a legal action now: <reason>. Call the actions tool for the list.` The `The game is over: …` error is unchanged.
- **Hit chance**: the named constants, a public `clamp_hit` (5..=95), a public `HitChance` with `chance`, `base`, `cover` and `flank`, and a public `Game::hit_chance(attacker, target)`. Squad and enemies use the same function.
- **Roll**: each attack draws one `Rng::percent()` (0..=99) from the seeded rng and hits when `roll < chance`. It costs 2 AP whether it hits or misses, and the event texts follow the step's HIT and MISS formats. I removed `#[allow(dead_code)]` from `rng`.
- **Action list**: attack descriptions now read like `…, 3 damage, 70% to hit (base 75, cover -25, flank +20).` and list only modifiers that are not zero. `ActionInfo.hit_chance` is `Some` for attacks and `None` otherwise.
- **Enemy AI**: targeting is unchanged. Enemy attacks go through the same chance and roll, and only the doc comment changed.
- **Forced rolls for tests**: a test-only queue (`test_force_rolls`) is read before the rng. The five listed tests use it, with their expected texts updated.

**Tests added**
- In core: `hit_chance_base`, `hit_chance_cover`, `hit_chance_flank` (also checks the enemy side), `hit_chance_clamped`, `attack_hit_and_miss` (also checks rolls 74 and 75 at a 75% chance), `rejection_reasons` (all 8 cases, plus a move with 0 AP), `rules_line_in_render` and `enemy_attack_uses_hit_chance`.
- `replay_is_deterministic` now also asserts that both a HIT and a MISS happened, so rolls are really part of the replay. The seed-7 map test and `defeat_when_all_squad_dead` still pass.
- In headless: `first_observe_shows_opening_events`, `observe_shows_at_most_15_events` and `rejected_attack_gives_reason` (an attack with 1 AP returns an error that contains `an attack needs 2`).

**Deviations and gaps**
- **RULES wording:** task 2's exact line says `attack = 2 AP, adjacent enemy only`, but the acceptance test checks for `an adjacent enemy only`. I added "an" to the line (`attack = 2 AP, an adjacent enemy only, hit chance applies`) so that both are met.
- **No manual run:** I did not run the binary by hand over stdio, because the piped command needed approval. The headless tests call the same `Session::call` code path.
- **Not done on purpose:** no `assets/manifest.toml` change (no new visible entity) and nothing from the Out of scope list.

## Director
Orchestra: **logic**. The asset orchestra needs game/render (MVP 4). Only the logic orchestra is available.

## Players
```json
{
  "actions": 106,
  "agents_ok": 4,
  "limit_reached": 3,
  "max_round": 4,
  "rejected_actions": 5,
  "sessions": 4
}
```

## Next step
Next step: Cards (Aim, Brace, Jab) with a per-unit deck, plus attack modifiers in events and legal actions in `act`

See next-steps.md.
