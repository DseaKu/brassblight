# How Brassblight is developed

This page gives the big picture. It shows who does which work, how the work
flows, and where you find the costs. The diagrams render on GitHub.

- Harness details (one run, one cycle, usage control): `docs/HARNESS-FLOW.md`
- Harness plan and rules: `docs/HARNESS.md`
- Game design: `docs/DESIGN.md`

## 1. Three loops

The development has three loops. The inner loop runs without a human. The
outer loops are human work.

```mermaid
flowchart TB
    subgraph L1[Loop 1: Owner - decisions]
        direction LR
        O1[Read STATUS.md,<br/>summary.md, next-steps.md] --> O2{Good result?}
        O2 -- yes --> O3[Start the next run]
        O2 -- no --> O4[Edit next-steps.md,<br/>harness.toml, or revert]
        O4 --> O3
    end

    subgraph L2[Loop 2: Owner + Claude Code - harness work]
        direction LR
        C1[Owner asks for a change<br/>to the harness or docs] --> C2[Claude Code edits<br/>harness/, docs/, harness.toml]
        C2 --> C3[Branch, pull request,<br/>owner merges]
    end

    subgraph L3[Loop 3: Harness - game cycles, no human]
        direction LR
        H1[Builder<br/>implements next-steps.md] --> H2[Gate:<br/>build, clippy, test]
        H2 --> H3[Player agents<br/>play the game]
        H3 --> H4[Logic lead writes<br/>the new next-steps.md]
        H4 --> H5[Commit, tag, push]
        H5 --> H1
    end

    O3 --> L3
    L3 -- human gate or stop --> O1
    O1 -- harness needs a change --> C1
    C3 --> O3
```

## 2. Who does what

| Actor | Model and effort (`harness.toml`) | Changes | Never changes |
|---|---|---|---|
| Owner (human) | - | `harness.toml`, `docs/DESIGN.md`, `next-steps.md` | - |
| Claude Code (interactive) | the model of the session | `harness/`, `docs/`, configuration, on request | game code during a run |
| Director | Opus 5.6, xhigh | `runs/<cycle>/director.md` | code |
| Builder | Opus 5.6, medium (Opus 5.5 until 2026-12-23) | `game/`, `assets/` | protected paths |
| Player agents ×4 | Haiku 5.5, low | one report each | files (game tools only) |
| Logic lead | Sonnet 5.6, high | `next-steps.md` | code |

Protected paths: `harness/`, `harness.toml`, `docs/`, `next-steps.md`, `tools/`.
The harness reverts changes to these paths after the builder.

## 3. How information flows

```mermaid
flowchart LR
    DESIGN[docs/DESIGN.md<br/>the anchor] --> NS
    NS[next-steps.md] --> B[Builder]
    B --> CODE[game/ + assets/]
    CODE --> GAME[Headless game<br/>MCP server]
    GAME --> P[Player agents]
    P --> REP[reports/ +<br/>sessions/ logs]
    REP --> MET[metrics.json]
    REP --> LEAD[Logic lead]
    MET --> LEAD
    DESIGN --> LEAD
    LEAD --> NS
    REP --> SUM[summary.md]
    SUM --> OWNER([Owner])
    OWNER -. corrects .-> NS
    OWNER -. corrects .-> DESIGN
```

## 4. History

```mermaid
timeline
    title Brassblight development
    2026-12-10 : Design and harness plan
               : Game core, headless MCP server, harness crate
               : Cycles 0001-0015 - attacks, cover, cards, high ground, ranged attack, enemy AI, balance
               : Cycle 0005 - build failed, reverted
    2026-12-11 : Cost change - builder effort high, lead on Sonnet
               : Cycle 0016 - render mode, sprite framework (step written by the owner)
    2026-12-12 : Cycles 0017-0018 - Expedition slices 1 and 2 (large map, fog of war, scouting signs)
    2026-12-13 : Transparency - ledger, STATUS.md, usage thresholds
               : Flow diagrams, status and usage commands
               : Cycle 0019 - test, builder Opus 5.5 at medium effort - Expedition slice 3 rules
    2026-12-14 : Cycle 0020 - Expedition slice 4 - first sessions with 3 of 3 kills
               : Cycle 0021 - slice 5, player call limit 80 - first finished expeditions (2 wins, 1 retreat)
    2026-12-23 : Models - Opus 5.6 and Sonnet 5.6
               : Harness - waits for the session reset when a full cycle does not fit
               : Cycle 0022 - slice 6 - all 4 expeditions finished (3 wins, 1 retreat)
               : Cycle 0023 - slice 7, mutation levels and bonuses - 4 wins
               : Cycle 0024 - slice 8, apex monster Brassback - 2 wins, 1 retreat, 1 stopped
               : Cycle 0025 - slice 9, wrecks and cards harpoon and patch - 2 wins, 2 stopped
               : Cycle 0026 - slice 10, complete mutation - 1 win, 2 retreats, 1 defeat
               : Cycle 0027 - slice 11, repair action, all MVP 2 features built - 3 retreats, 1 defeat
               : Cycle 0028 - slice 12, ship, materials and upgrades (MVP 3 starts) - 1 win, 3 retreats
               : Cycle 0029 - slice 13, window mode with ship screen and mutation choice - 4 retreats
               : Cycle 0030 - slice 14, black market with new mechs and pilots - first expeditions 1 win, 3 retreats
               : Cycle 0031 - slice 15, mission selection with 3 planets and 2 new apex monsters - first expeditions 1 win, 2 retreats, 1 stopped
               : Cycle 0032 - slice 16, 7 new sprites and batch turn fix (MVP 4 starts) - first expeditions 2 retreats, 2 stopped
               : Cycle 0033 - slice 17, window mode warnings, sprite sheet and Brassback carapace 1 - first expeditions 3 wins, 1 defeat
               : Cycle 0034 - slice 18, supply caches with cards and perks, far click - first expeditions 1 win, 2 retreats, 1 stopped
               : Cycle 0035 - slice 19, one-use items and turn estimate - first expeditions 3 wins, 1 stopped
               : Cycle 0036 - slice 20, steam trap - first expeditions 1 win, 2 retreats, 1 stopped
               : Cycle 0037 - slice 21, escape device and results for each unit - first expeditions 3 wins, 1 defeat
               : Cycle 0038 - slice 22, leap card and seismograph - first expeditions 3 wins, 1 retreat
               : Cycle 0039 - slice 23, blight pods - first expeditions 2 wins, 2 retreats
               : Cycle 0040 - UI 1, larger window, radial menu, short HUD, log - no player data, the computer was asleep
               : Cycle 0041 - UI 1b, larger map with camera, enemy arrows - first expeditions 1 win, 2 retreats, 1 stopped
               : Cycle 0042 - UI 2, ship screen and market with tiles and radial menus - first expeditions 3 wins, 1 retreat
               : Cycle 0043 - UI 3, animations, help screen, tips, clear texts - first expeditions 1 win, 3 retreats
               : Cycle 0044 - slice 24, apex tracks - first expeditions 1 win, 1 retreat, 2 stopped
               : Cycle 0045 - slice 25, go into the fog and three warnings - first expeditions 1 win, 2 retreats, 1 stopped
               : Cycle 0046 - slice 26, march for the whole squad - first expeditions 2 wins, 1 retreat, 1 stopped
               : Cycle 0047 - slice 27, longer marches, aim rule, discard reason - first expeditions 3 wins, 1 stopped
               : Cycle 0048 - slice 28, shorter text output for players - first expeditions 4 retreats
               : Cycle 0049 - slice 29, mutation bonus for each unit in any squad turn - first expeditions 1 retreat, 3 stopped
               : Cycle 0050 - slice 30, the ranged Spitter - balance tests failed, stopped by the owner, not in the game
```

Note: the commit title `cycle NNNN: ...` names the next step that the logic
lead planned in that cycle. It does not name the work that the builder did. The
builder's work is in `runs/cycle-NNNN/summary.md`.

## 5. Cost of each cycle

API-equivalent cost in USD, from `runs/ledger.jsonl`. With a subscription you
do not pay this amount. It shows the relative size of each cycle. Cycle 0005
failed and has no data. Cycle 0040 also has no data, because its builder
reached the time limit while the computer was asleep. Its real cost is not 0.

```mermaid
xychart-beta
    title "Cost per cycle (USD, API-equivalent)"
    x-axis [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50]
    y-axis "USD" 0 --> 14
    bar [0.46, 0.76, 1.11, 1.25, 0, 1.07, 1.00, 1.02, 1.36, 1.29, 1.18, 1.75, 1.13, 1.53, 1.18, 7.84, 8.25, 7.95, 5.78, 6.18, 5.98, 5.66, 8.08, 10.72, 8.67, 11.37, 6.77, 7.31, 5.71, 9.09, 9.97, 6.01, 5.70, 11.68, 8.79, 13.25, 10.47, 10.09, 9.15, 0, 8.15, 9.30, 11.91, 7.40, 6.62, 7.13, 5.26, 4.87, 6.60, 7.54]
```

Cycles 0016-0018 cost approximately 8 USD each. The builder used
approximately 90% of it. Two changes caused this: builder effort `high`, and
larger steps (Expedition slices).

Cycle 0019 tested the builder at effort `medium`. The builder cost 4.28 USD
instead of approximately 7.25 USD (41% less). The gate passed on the first
attempt.
Cycle 0020 used the same setting. The builder cost 5.20 USD.
Cycle 0021: builder 4.34 USD, cycle total 5.98 USD.
Cycle 0022 (Opus 5.6): builder 3.47 USD, cycle total 5.66 USD.
Cycle 0023 (Opus 5.6): builder 5.98 USD, cycle total 8.08 USD. It was a larger step.
Cycle 0024 (Opus 5.6): builder 8.67 USD, cycle total 10.72 USD. It was a larger step.
Cycle 0025 (Opus 5.6): builder 6.76 USD, cycle total 8.67 USD.
Cycle 0026 (Opus 5.6): builder 9.82 USD, cycle total 11.37 USD. It was a larger step.
Cycle 0027 (Opus 5.6): builder 5.52 USD, cycle total 6.77 USD.
Cycle 0028 (Opus 5.6): builder 5.44 USD, cycle total 7.31 USD.
Cycle 0029 (Opus 5.6): builder 3.81 USD, cycle total 5.71 USD.
Cycle 0030 (Opus 5.6): builder 6.78 USD, cycle total 9.09 USD.
Cycle 0031 (Opus 5.6): builder 7.80 USD, cycle total 9.97 USD.
Cycle 0032 (Opus 5.6): builder 4.10 USD, cycle total 6.01 USD.
Cycle 0033 (Opus 5.6): builder 3.91 USD, cycle total 5.70 USD.
Cycle 0034 (Opus 5.6): builder 9.90 USD, cycle total 11.68 USD. It was a larger step.
Cycle 0035 (Opus 5.6): builder 7.00 USD, cycle total 8.79 USD.
Cycle 0036 (Opus 5.6): builder 11.43 USD, cycle total 13.25 USD. It is the most expensive cycle until now.
Cycle 0037 (Opus 5.6): builder 8.59 USD, cycle total 10.47 USD.
Cycle 0038 (Opus 5.6): builder 8.45 USD, cycle total 10.09 USD.
Cycle 0039 (Opus 5.6): builder 7.50 USD, cycle total 9.15 USD.
Cycle 0040 (Opus 5.6): no cost data (see above).
Cycle 0041 (Opus 5.6): builder 6.30 USD, cycle total 8.15 USD.
Cycle 0042 (Opus 5.6): builder 7.17 USD, cycle total 9.30 USD.
Cycle 0043 (Opus 5.6): builder 9.75 USD, cycle total 11.91 USD. It was a larger step.
Cycle 0044 (Opus 5.6): builder 5.41 USD, cycle total 7.40 USD.
Cycle 0045 (Opus 5.6): builder 4.88 USD, cycle total 6.62 USD.
Cycle 0046 (Opus 5.6): builder 5.39 USD, cycle total 7.13 USD.
Cycle 0047 (Opus 5.6): builder 2.71 USD, cycle total 5.26 USD.
Cycle 0048 (Opus 5.6): builder 3.62 USD, cycle total 4.87 USD. The cost of a first builder, stopped by the owner after 12 minutes, is not known.
Cycle 0049 (Opus 5.6): builder 4.94 USD, cycle total 6.60 USD.
Cycle 0050 (Opus 5.6): builder 7.54 USD, cycle total 7.54 USD. The gate failed, and the owner stopped the cycle before the second attempt.

## 6. Where you find the resources

```mermaid
flowchart LR
    CALL[Each agent call] --> LED[runs/ledger.jsonl<br/>one line: role, model,<br/>effort, cost, time, turns]
    CALL --> RL[Usage report:<br/>session % and week %]
    RL --> TH{Over the limit in<br/>harness.toml budget?}
    TH -- yes --> WAIT[Wait for the reset<br/>or stop]
    LED --> ST[STATUS.md<br/>tables for humans]
    RL --> ST
```

| Question | Command or file |
|---|---|
| How much usage is left now? | `cargo run --release -p brassblight-harness -- usage` |
| What is the harness doing now? | `STATUS.md` |
| What did each agent call cost? | `runs/ledger.jsonl` |
| What did one cycle do? | `runs/cycle-NNNN/summary.md` |
| What are the limits? | `[budget]` in `harness.toml` |
