# Next step: Slice 26: `march`, a travel order for the whole squad through quiet ground

## Why
- **MVP 1 to 4, UI 1 to 3 and slice 25 are complete.** `runs/cycle-0045/build-attempt-1.md` says that build, clippy and tests pass.
- **`go` into the fog works.** `p4/log.jsonl` line 9 shows a new route in the same action. The logs show no `go` that failed because of hidden ground. The next travel problem is that each unit needs its own orders, round after round.
- **Quiet rounds are empty work.** `end_turn` is 47 of 291 actions, and `go` plus `move` are 75.
  - `p1/log.jsonl` lines 66 and 73: Cog and Brask end their turns with 3 and 4 unused AP, with no enemy in sight.
  - `p2/log.jsonl` line 53: Ada ends a turn with 3 unused AP.
  - Players 1, 3 and 4 call the walking slow or boring.
- **Playtests run short.** Player 1 stopped with the apex at full HP. The second expeditions of players 2 and 4 are also unfinished.
- **Pillar 2 needs travel.** The squad must cross the map to collect advantages before the hunt. That travel must not cost most of the player's actions.
- **No real bug was found.** These report claims are intended rules:
  - "Ada never reshuffled" (player 4): Ada kept a full hand, so Ada drew nothing.
  - "Boiler speed" (player 1): the perk text says that speed changes at once and the turn order changes later.
  - "Jab does 1 damage" (player 1): this is the rule of the card.
- **No balance change.** This cycle has 1 VICTORY and 2 RETREAT, and the other runs are unfinished. This is not enough evidence.

## Tasks

Do the parts in the order A, B, C.

### A. The `march <q> <r>` action (`game/core`)
`march` is a short form for normal actions in turn order. It is not a new mode. Each step and each turn end uses the same code and rules as `move` and `end_turn`. It never attacks, plays a card, searches or extracts.

1. **What it does.** Starting with the active unit, each squad unit walks toward the target in its own turn, with the path rules of `go` (unseen hexes are open, new path when new ground blocks). Then its turn ends and the next turn runs. This repeats until a stop reason.
2. **Gathering.** If no squad unit stands on the target, a unit walks onto it. The other units walk to a free hex next to it. A unit that cannot get closer ends its turn. The target can be the hex of a squad unit, so that a split squad can gather.
3. **Rejections**, each with its reason:
   - off the map, or a known rock or ridge
   - an enemy or the apex is in sight
   - a squad unit is unstable (mutation 12 or more)
   - the active unit has an open mutation offer
   - the squad has already arrived
4. **Stop at once**, before any further step, when:
   - an enemy or the apex comes into sight
   - an enemy in sight wakes, or the apex starts to hunt
   - a squad unit loses HP, dies or turns
   - a squad unit gets a new mutation level or becomes unstable
   - the squad finds tracks
   - the squad has arrived
   - the target turns out to be rock or a ridge
   - a whole round passes in which no unit can get closer
   - the game or the expedition ends
5. **Stop at the start of a turn** when that unit has an open mutation offer.
6. **Time limit.** Add `MARCH_ROUNDS = 3`. One order covers the current round and the next 2. It stops at the first squad turn after them.
7. **Landing zone.** When the target is a landing-zone hex, a unit with 0 AP there keeps its open turn for `extract`, and the march stops. In all other cases the march ends the turn itself.
8. **Unused AP.** When the march stops because of an event, the active unit keeps its turn and its remaining AP.
9. **Result line.** Keep it short:
   - rounds passed
   - BLIGHT before and after, when it changed
   - for each unit, its new hex and its distance to the target
   - all stop reasons
   - whose turn it is now, with AP
10. **Fog safety.** Acceptance, rejection and the chosen paths never read unseen terrain or unseen units.
11. Add the rule to the action list (as for `go`, not one entry per hex), the rules text, `INSTRUCTIONS` and the tool descriptions. Say that `march` costs rounds, and so it costs mutation time.

### B. Headless (`game/headless`)
12. A batch always stops after a `march`, so that the player reads why it stopped. The `BATCH STOPPED` line says so.
13. `march` counts as one action toward the session limit. The log line of the call keeps all events.

### C. Window mode (`game/render`)
14. The radial menu on a hex offers `March` next to `Go` when the core accepts it. The mouse alone must be sufficient. Add no key.
15. The hover or menu text says what it does, for example `March: whole squad, up to 3 rounds`. It must not cover the target hex.
16. The stop reason shows in the window where other results show.
17. Do not add a path search to `hex_tip`, which the render tests call for every tile. Do this work only for the hovered or clicked hex.
18. Update the help screen and `game/render/README.md`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The tool names stay `observe`, `actions`, `act`, `log`.
- `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change to their ranges.
- **Core tests to add:**
  - On a quiet map, `march` moves all three units toward the target over more than one turn and gathers them.
  - **Same rules:** a march gives the same state and events (except the summary line) as the matching `move` and `end_turn` actions done one at a time.
  - It stops when an enemy comes into sight. The active unit keeps its remaining AP.
  - It stops when the apex starts to hunt, and when a unit loses HP.
  - It stops at a new mutation level, and before the turn of a unit with an open offer.
  - It stops after `MARCH_ROUNDS`.
  - Each rejection of task 3.
  - A march to the landing zone leaves the turn open for `extract`.
  - **Fog safety:** two games that differ only in unseen terrain give the same acceptance and the same first step.
  - Two runs with the same seed and actions give the same result.
- **Headless tests to add:**
  - `act` with `march` shows the walk and the stop reason.
  - `march 3 -2; end_turn` stops after the march and does not run `end_turn`.
- **Render tests to add** (no window):
  - The radial menu has `March` on a quiet map and does not have it with an enemy in sight.
- **Screenshot** at 1280x720 of the menu with `March`. Look at it and report what you see.
- **Measure** seeds 1 to 20 on all planets. Repeat `march` toward the apex spawn hex until the apex comes into sight or the run ends. When a different enemy stops the march, stop the run and count it. Report:
  - `march` actions for each run
  - rounds used
  - how often each stop reason occurs
  - how often a squad unit lost HP during a march

  This is a report, not a test with ranges.

## Out of scope
- Balance changes of any kind: squad, enemies, apex, cards, AP costs, blight, mutation, market.
- Standing orders that are saved between actions, or orders that the player gives to each unit separately.
- Automatic attacks, cards, searches, mining, climbing or extraction.
- Changes to `go`, `move`, the vision range, signs, tracks or the apex AI.
- Changes to the batch stop rules for other actions, or to the size of the state output.
- New research, cards, enemy types, saved games, animations and sound.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.
