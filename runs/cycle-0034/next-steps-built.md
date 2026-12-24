# Next step: Slice 18: supply caches with run rewards, and full warnings in the window mode

## Why
- **The hunt is now possible.**
  - All 4 players destroy the Brassback.
  - p2, p3 and p4 get a VICTORY.
  - p1 gets a DEFEAT. Cog gets the last kill, has mutation 15 and turns before extraction.
  - Do not change the apex values.
- **The squad has few advantages to collect.**
  - The design (§3.2) has points of interest, extra cards and perks. The game has only rocks and 3 wrecks.
  - p2 and p3 report early rounds with no contact. p4 reports long walks with only moves.
  - p2 uses `end_turn` 14 times.
  - Pillar 2 is "Grow before you hunt". Caches give the squad a reason to explore.
- **The window mode hides warnings from a human player.**
  - `game/render/src` does not call `action_notes`, `open_turn_note` or `return_hint`.
  - `panel.rs` shows only the action, AP cost, hit chance and apex damage. It drops the warnings in `description`.
  - A human player does not see the kill warning that concerns the p1 defeat.
  - A human player does not see `[wakes ...]` or the hand discard of `salvage`.
  - `input.rs` gives no input for `go`. A human player must walk hex by hex.
- **Two texts confuse players.**
  - p1 and p4 do not understand `carapace -0, mutation level ignores 1`.
  - p4 reads `AP 0/3` on a waiting unit as spent AP. The code sets AP only at the start of a turn.

## Tasks

### A. Window mode (finish MVP 4)
1. **Action warnings** (`game/core/src/game.rs`):
   - Add `warning: Option<String>` to `ActionInfo`.
   - Fill it with the warnings that `description` has now:
     - kill mutation
     - `[wakes ...]`
     - Aim with too few AP or no target
     - hand discard of `salvage`
     - unused AP and discarded cards of `end_turn`
   - Use one source for both texts. Do not change the meaning of the text mode.
2. **Panel** (`game/render/src/panel.rs`):
   - Show each warning below its legal action.
   - Show the lines of `action_notes()`, `open_turn_note()` and `return_hint()` above LEGAL ACTIONS.
   - `cut_rows` must not remove these lines or the warnings in a normal expedition state.
3. **Far moves** (`game/render/src/input.rs`, `session.rs`):
   - A left click on a far hex does `go q r`.
   - All present click actions keep their priority.
   - Show the `go` result or the rejection reason in the last line.
4. **Threat labels** (`layout.rs`):
   - A label covers no unit sprite if a free place exists.
   - If no such place exists, keep the present rule.

### B. Supply caches
5. **Placement** (new module `game/core/src/cache.rs`):
   - Put 4 caches on each map. Use a separate seeded rng, as `wreck.rs` does.
   - Use passable hexes that are not ridges, at distance 4 to 8 from (0, 0).
   - Caches are 4 or more hexes apart, if the map permits this. A cache is never on a wreck.
   - Maps, spawns, decks, offers and attack rolls must not change for a seed.
   - The squad knows the position and content of each cache from the start.
6. **Action `search`** (1 AP, squad only, one time for each cache):
   - 2 caches give cards. The unit gets 2 copies into its hand and keeps its old hand.
   - 2 caches give perks to the unit that searches.
7. **New cards** (`cards.rs`, 1 AP each):
   - `surge`: the unit gets 2 AP in this turn.
   - `bore`: the next attack or jab in this turn ignores the full carapace. It needs 2 AP and an apex with carapace in sight.
   - One card cache has `surge` and one has `bore`.
   - On a planet with carapace 0, both card caches have `surge`.
8. **Perks** (new perks, only for this run):
   - `boiler`: +1 max AP and -2 speed. It applies from the next turn of the unit.
   - `barrel`: +1 attack range.
   - A turned pilot keeps the perks.
9. **Show the caches:**
   - Text mode: glyph `C`, a `CACHES:` line, a rules line, and the perks in UNITS.
   - JSON state: `caches`, and `perks` for each unit.
   - Window mode: a new sprite `cache` with manifest status `draft`, key `C` for `search`, and the perks in the panel.
   - The action list and the illegal reasons explain `search`, `surge` and `bore`.

### C. Text fixes
10. In UNITS (text and panel), show `AP -/3` for each unit that is not active. Do not change the JSON values.
11. Change the carapace note to this form: `carapace 1, mutation level 1 ignores 1: damage -0`. Keep the piercer information.
12. In `campaign.rs`, change the hire text from `takes the mech` to `keeps the mech`.

### D. Measurement
13. Add the ignored test `slice18_measurements` in `apex_tests.rs`.
    - Add a bot `loot`. It searches the caches first and then plays as `grow`.
    - Measure `grow` and `loot` on seeds 1–100 on Rustmoor.
    - Report both win numbers. Do not tune values to a target.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- The four tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- You can change old test expectations only for the new texts and the new cache output.
- **Core tests to add:**
  - The same seed gives the same caches.
  - Each cache obeys the placement rules on seeds 1–200.
  - `search` works one time, costs 1 AP and is illegal away from a cache.
  - `surge` adds 2 AP. The AP does not stay in the next turn.
  - `bore` ignores carapace 3 one time.
  - `boiler` gives 4 AP and lower speed. `barrel` gives +1 range.
  - A new expedition has no perks and no cache cards.
- **Render tests to add:**
  - The panel shows the kill warning, a `[wakes ...]` warning, a HAND NOTE and the return hint.
  - A click on a far hex gives `go`. A click on an adjacent hex still gives `move`.
  - The panel does not cut the warnings in random games.
  - The sprite sheet contains `cache`.
- Make one screenshot of an expedition with a cache and a warning. Report what you see.
- Update `game/render/README.md`.

## Out of scope
- Changes to the apex, Blightling, squad, market, mutation or blight values.
- Escape device, one-use items such as traps, ship upgrades and saved games.
- New enemy types and new AI behaviour.
- Sound, animations and changes to the present sprites.
- A change of a manifest status to `approved`.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
- These player reports need no change:
  - p1 and p4, mutation rises without kills: this is the blight. The state shows the rule.
  - p1 and p4, `salvage` gives no warning: the action list of the text mode shows the discard.
  - p4, ERROR tag on a batch: the batch contains a rejected `buy`.
  - p1, p3 and p4, discarded cards: this is the intended rule.
