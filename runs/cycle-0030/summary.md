# Cycle 0030

## Build
Passed the gate. Game changed: true.

Slice 14 is complete. The black market with new mechs and new pilots works in text mode and in window mode.

**Gate**
- `cargo build --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- `cargo test --workspace` passes: 453 passed, 0 failed, 2 ignored. This slice adds no ignored tests.
- `slice11_measurements_rush_and_grow` passes without a range change.
- The build shows one linker warning about the size of the `__eh_frame` section. I did not check if it is older than this slice.

**What changed**
- **Core:**
  - The new file `market.rs` has 5 mech models and 3 pilots, each pilot with a trait.
  - The new ship actions are `buy <model> <unit id>` and `hire <pilot> <unit id>`.
  - The roster, the unit data and the rule texts show the mech and the trait.
- **Headless:**
  - The tool names are the same.
  - The texts and the JSON state include the market.
  - Ship events have the tag `[ship]`. `log.jsonl` keeps round 0.
- **Render:**
  - `M` or a click opens and closes the market view.
  - `Esc` cancels a selection. Without a selection, `Esc` closes the view.
  - `Q`, `W` and `T` take the mutation bonuses. `F1`-`F3` do nothing.
  - The new option `--market` opens the market view, also for `--screenshot`.
  - The render README is up to date.
- **Assets:** `rampart` and `ripper` are in `manifest.toml` with the status "needs-sprite".

**Tests added**
- **Core:** the model and trait tables, and the legal and illegal cases of `buy` and `hire`. Other tests cover lost pilots, and two equal campaigns for one seed.
- **Headless:** a batch with `hire`, the market lines, the deck of a recruit, and the `[ship]` tag.
- **Render:**
  - `M` and a click open and close the market.
  - Clicks do one `buy` and one `hire`.
  - An illegal action shows its reason and does not change the state.
  - Every legal ship action has a key or a click, for each unit id, in the tested states.
  - In these states, all rows fit, also with a selection open.
  - `Q`, `W` and `T` take the correct bonus, and `F1`-`F3` change nothing.

I changed old test expectations only for new texts, signatures and keys.

**Screenshots (seed 1, start of the campaign)**
- **Ship view** (`/tmp/bb14/ship.png`): it shows the stock, the roster with mech and trait, and all ship actions. The lines `[key M] market` and `[key L] launch` are at the bottom. No row is cut, and about 15 rows stay free.
- **Market view** (`/tmp/bb14/market.png`): it shows the stock, the roster, 5 models and 3 pilots with costs and values. `rampart` and `ripper` are grey, with the reason below each line. The other lines are bright. More than half of the screen stays free.

**Limits**
- I did not test the open window by hand. The tests send keys and clicks to the session directly.
- I made no screenshot of the expedition panel. A test checks that its new text fits in one row.
- I did not make a commit. `STATUS.md` and `runs/` had changes before I started, and I did not edit them.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 330,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 14,
  "rejected_actions": 17,
  "sessions": 4
}
```

## Next step
Next step: Slice 15: mission selection with three planets and two new apex monsters

See next-steps.md.
