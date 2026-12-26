# Next step: Slice 30: a second enemy, the ranged Spitter, and `aim` that cannot be wasted

## Why
- **MVP 1 to 4, UI 1 to 3 and slices 25 to 29 are complete.** `runs/cycle-0049/build-attempt-1.md` says that the gate passes. No log of this cycle shows a rejected `mutate`.
- **`aim` can still be wasted.** `runs/cycle-0049/sessions/p3/log.jsonl`, lines 22 to 25:
  - Ada moves and has 2 AP. The Brassback is 6 hexes away, and Ada's range is 5.
  - `play aim` is accepted, because Ada holds a `jab`. A jab needs an adjacent enemy.
  - `attack 10` is rejected, and Ada mines a rock instead. The card and 1 AP are lost.
  - Slice 27 promised that this cannot happen.
- **The travel part is empty.** Players 1, 2 and 4 report long stretches with nothing in sight. Players 1, 3 and 4 name the fights as the interesting part. All 6 common enemies are the same melee Blightling, 8 to 10 hexes from the landing zone, on all 3 planets.
- **Design:** 3.2 asks for other threats on the map, and pillar 2 says that the squad collects advantages before the hunt. A nearer, ranged enemy gives earlier fights, earlier mutation and a reason to use cover.
- **Not confirmed, so no task:**
  - Player 1's long `go` route: the straight distance was 9 hexes, not 5 (p1 log, line 54).
  - Player 3's "distance penalty is in no help text": it is in the rules text of `observe`.

## Tasks

`game/core/src/game.rs` is too large to read at once, so search it first.

### A. `play aim` only with a target now (`game/core`)
1. `play aim` is legal only if the unit is not aimed yet and at least one of these is true **from its current hex**:
   - AP ≥ 3 and an enemy is a legal target of `attack`.
   - The hand holds `jab`, AP ≥ 2 and an enemy is a legal target of the jab.
   - The hand holds `harpoon`, AP ≥ 2 and an enemy is a legal target of the harpoon.
2. A player who wants to move first can move and then play `aim` for the same AP. Say this in the rejection reason, for example `aim needs a target now: move into range first, then play aim`. Keep the clear reasons for "no enemy in sight" and "not enough AP".
3. Remove the warnings that are now impossible (`[no target in range now: aim ...]` and the AP warning of `later_attack_warning`), unless another card still needs them. Update `Card::Aim.rules_text`, the NOTE and HAND NOTE lines, `tips.rs`, the help screen and `game/render/README.md` where they state the old rule.

### B. The Spitter (`game/core`)
4. Add 2 enemies on every planet:

   | Name | Id | Glyph | HP | Damage | Range | Speed | AP |
   |---|---|---|---|---|---|---|---|
   | Spitter s | 11 | `s` | 8 | 3 | 3 | 4 | 3 |
   | Spitter t | 12 | `t` | 8 | 3 | 3 | 3 | 3 |

   Put the values in named constants. The 6 Blightlings and the apex do not change.
5. Spawn:
   - Use their own rng, after wrecks, caches and pods. A seed then keeps its map and the positions of everything that exists now.
   - The hex is passable and reachable, with no unit, wreck, cache or pod.
   - It is at most 7 hexes from (0, 0) and **at least 6 hexes from each squad start hex**, so no Spitter is in sight at the start.
   - Keep `ENEMY_SPACING` to the other enemies.
   - If there is no candidate, drop the spacing first and then the upper bound. Never drop the minimum distance.
6. They follow the current enemy rules: dormant at the start, the same wake rules, the existing AI, THREATS, SIGNS, discard, `repair`, `march`, traps, and 1 bio and the same mutation for a kill. Check each of these for code that assumes ids 4 to 9, a range of 1 or the name "Blightling". The comment in `ai.rs` is one example.
7. Texts: the rules in `observe` describe the Spitter in one or two sentences (range, damage, HP, and that cover and distance lower its hit chance). The ENEMIES count includes them. No fixed text may show the position or state of a hidden Spitter.

### C. Text mode and render
8. `game/headless/src/main.rs`: update `INSTRUCTIONS` and the tool descriptions where they name the enemies.
9. `game/sprites`: add an original sprite `spitter` (new module `sprites/spitter.rs`, registered like `blightling`). It must be easy to tell apart from the Blightling at 1280x720.
10. `game/render`: `sprite_id` returns `spitter` for them, and the glyph is `s` or `t`. Check the hover tip, threat lines, log view and animations for a ranged common enemy.

### D. Tests and balance
11. Existing tests of single rules must stay about their rule. Make `test_without_apex` and the other quiet test setups also remove ids 11 and 12, or move them far away.
12. The measurement and balance tests keep the Spitters. Report the results before and after in your summary. If an assertion fails, you may lower only the Spitter values (HP not below 6, damage not below 2). If it still fails, say so clearly. Do not change other numbers.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- Update the tests that search many seeds for a changed text before the first full test run. They do not fail quickly.
- The tool names stay `observe`, `actions`, `act`, `log`.
- **Aim tests:**
  - The p3 case (`jab` in hand, 2 AP, the only enemy in sight 6 hexes away): `play aim` is not listed, `act` gives the reason, and hand and AP do not change.
  - It is legal for each of the three follow-ups in task 1.
  - After the unit moves into range, it becomes legal.
- **Spitter tests:**
  - For seeds 1 to 200 on all 3 planets: both Spitters spawn, the distance rules hold, and no Spitter is in sight at the start.
  - For the same seeds, the Blightlings, apex, wrecks, caches and pods are on the same hexes as without the Spitters.
  - An awake Spitter attacks a squad unit 3 hexes away, and THREATS says so before the attack. It does not attack from 4 hexes.
  - Cover lowers the hit chance of its attack.
  - A dormant Spitter wakes like a Blightling, and a kill gives 1 bio and the mutation of a kill.
  - A turned pilot and the apex keep their ids and glyphs.
  - The same seed and actions give the same state.
- **Render tests:** the sprite id and glyph of a Spitter, and the sprite list in `game/sprites` includes `spitter`.
- **Screenshot** at 1920x1080 and 1280x720 with a Spitter and a Blightling in sight, if a short action file can reach such a state. Look at it and report what you see. If none can, say so.

## Out of scope
- Changes to the values of the squad, Blightlings, apex, cards, mutation, blight or research.
- Changes to the AI rules (no keeping distance and no retreat).
- More enemy types, or different enemies for each planet.
- Changes to mutation choice, `march`, `go` or discard rules.
- Changes to the JSONL log format or the `log` tool.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
