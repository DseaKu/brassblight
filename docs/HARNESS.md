# Brassblight – Harness Plan (draft)

> This document describes the AI development harness for Brassblight. The game
> design is in `docs/DESIGN.md`. Owner: human. AI agents can read this document,
> but they must not change it.

## 1. Purpose

The harness develops Brassblight in cycles. In each cycle:

1. An agent builds the next step of the game.
2. Many cheap agents play or examine the game.
3. Strong agents read their reports and plan the next step.

The human controls the loop through `harness.toml` and approves the work at a
human gate.

## 2. Decisions

| Item             | Decision                                                                      |
| ---------------- | ----------------------------------------------------------------------------- |
| Engine           | Rust + Bevy, pinned version                                                   |
| Harness language | Rust (same workspace as the game)                                             |
| Agent access     | Claude Code subscription, headless mode (`claude -p`)                         |
| Orchestras       | Logic orchestra and asset orchestra. They alternate (switching), not parallel |
| Assets           | Pixel art from internal code modules. No external image model                 |
| Version control  | Git. One commit after each cycle                                              |
| Human gate       | Every N cycles. N is set in `harness.toml`                                    |
| Budget           | 1 cycle for each run at the start                                             |
| Player agents    | 3–5 at the start                                                              |
| Build machine    | The dev PC, through SSH. Not this Mac                                         |

## 3. Agent roles

```
Director (xhigh effort)
├── Builder (xhigh effort)
├── Logic orchestra
│   ├── Logic lead (high effort)
│   └── Player agents ×N (low effort, text mode)
└── Asset orchestra
    ├── Asset lead (high effort)
    ├── Artist agents ×M (low effort)
    └── Reviewer agents ×K (low effort, screenshots)
```

| Role               | Reads                                                           | Writes                                                          | Tools                                                                   |
| ------------------ | --------------------------------------------------------------- | --------------------------------------------------------------- | ----------------------------------------------------------------------- |
| **Director**       | Last cycle summary, `next-steps.md`, asset manifest status      | `runs/<cycle>/director.md` (which orchestra runs next, and why) | Read only                                                               |
| **Builder**        | `next-steps.md`, `docs/DESIGN.md`, game code                    | Game code, tests, asset manifest                                | Edit files in `game/` and `assets/`, run `cargo build` and `cargo test` |
| **Logic lead**     | All player reports and game logs of the cycle, `docs/DESIGN.md` | `next-steps.md`                                                 | Read only                                                               |
| **Player agent**   | Game state only (through the game tools)                        | One report                                                      | Game tools only. No file access                                         |
| **Asset lead**     | Reviewer reports, manifest, style guide                         | `next-steps.md`                                                 | Read only                                                               |
| **Artist agent**   | One manifest entry, style guide                                 | One sprite module in `assets/src/`                              | Edit one file, run the asset preview                                    |
| **Reviewer agent** | Screenshots, manifest entry, style guide                        | One review                                                      | Read images only                                                        |

**Rule:** No agent can change `harness/`, `harness.toml`, `docs/DESIGN.md`, or
`docs/HARNESS.md`.

## 4. One cycle

1. **Start:** The harness reads `harness.toml` and makes the folder
   `runs/cycle-NNNN/`.
2. **Build:** The builder implements `next-steps.md`.
3. **Gate:** `cargo build`, `cargo clippy -- -D warnings`, and `cargo test` must pass. If they fail, the builder
   gets a maximum of R retries. If all retries fail, git reverts to the last
   good commit and the cycle stops.
4. **Director:** The director selects the orchestra for this cycle.
5. **Orchestra:**
   - **Logic:** The harness starts N game instances (headless) with different
     seeds. One player agent plays each instance. Each agent writes a report.
   - **Assets:** Artist agents make or fix sprites. The render mode makes
     screenshots. Reviewer agents examine them.
6. **Plan:** The lead agent of the orchestra reads all reports and logs. It
   writes the new `next-steps.md`.
7. **Commit:** The harness makes one git commit with the message
   `cycle NNNN: <orchestra>: <summary>` and a tag `cycle-NNNN`.
8. **Human gate:** After every N cycles, the harness stops. The human reads the
   summary and continues, changes `next-steps.md`, or reverts.

## 5. Game protocol for player agents

The headless game is a small MCP server. Each instance has its own server. The
player agent sees only these tools:

| Tool      | Function                                                                   |
| --------- | -------------------------------------------------------------------------- |
| `observe` | Returns the full visible game state: JSON plus a text description          |
| `actions` | Returns all legal actions for the active unit, with AP cost and hit chance |
| `act`     | Does one action. Returns the result and the new state                      |
| `log`     | Returns the last events (attacks, hits, misses, mutations)                 |

**Rules for the protocol:**

- The state contains everything that a human player can see, and nothing more.
  Fog of war applies to agents too.
- Each action is deterministic with the seed of the session.
- The game records every action in `runs/<cycle>/sessions/<id>/log.jsonl`. A
  session can be replayed from this log.
- The game ends a session after a maximum number of turns.

## 6. Reports

Each player agent writes a report in a fixed format:

```markdown
## Result

win | loss | timeout, turns, damage taken, mutation level

## What I tried

## What worked

## Problems

(bugs, unclear rules, missing information in the state)

## Balance

(too strong, too weak, never used)

## Fun

(boring or interesting moments)
```

The lead agent compares each report with its game log. Statements without
evidence in the log have less weight.

The harness also writes `runs/<cycle>/metrics.json` from the logs: win rate,
turns, card usage, hit rate.

## 7. Asset pipeline

- `assets/manifest.toml` lists each asset: id, description, size, status
  (`needs-sprite`, `draft`, `approved`).
- `assets/style.toml` sets the palette, the pixel size, and the outline rules.
- `assets/src/` holds one Rust module for each sprite. A module draws the sprite
  as a pixel grid.
- The builder adds a manifest entry with the status `needs-sprite` for each new
  entity.
- The game uses a placeholder sprite until the asset is `approved`.

## 8. `harness.toml` (example)

```toml
[run]
max_cycles = 1            # cycles in one run
human_gate_every = 1      # stop for the human after N cycles
push = true               # git push the commit and tag after each cycle

# effort: low | medium | high | xhigh | max

[builder]
model = "opus"
effort = "xhigh"
max_retries = 3

[director]
model = "opus"
effort = "xhigh"

[logic]
player_agents = 4
max_turns_per_session = 200   # game actions (act calls) per session
seeds = "random"          # or a fixed list, e.g. [1, 2, 3]
player_model = "haiku"
player_effort = "low"
lead_model = "opus"
lead_effort = "high"

[assets]
artist_agents = 2
reviewer_agents = 2
artist_model = "haiku"
artist_effort = "low"
reviewer_model = "haiku"
reviewer_effort = "low"
lead_model = "opus"
lead_effort = "high"

[limits]
max_agent_turns = 50      # tool calls for each agent session
stop_after_no_progress = 2
agent_timeout_minutes = 30    # kill an agent session after this time
```

**Note:** The harness gives `model` and `effort` to each `claude -p` call with
`--model` and `--effort`. Player agents also get `--mcp-config`,
`--strict-mcp-config`, and `--allowedTools` with the game tools only. (Checked
with Claude Code 2.1.335 on the dev PC.)

## 9. Folder layout

```
brassblight/
├── harness.toml            human only
├── next-steps.md           written by the lead agents
├── docs/                   human only
│   ├── DESIGN.md
│   └── HARNESS.md
├── harness/                orchestrator (Rust), human only
├── game/                   Cargo workspace, builder only
│   ├── core/               rules and state, no Bevy rendering
│   ├── headless/           MCP server for agents
│   └── render/             pixel-art render mode for humans
├── assets/
│   ├── manifest.toml
│   ├── style.toml
│   └── src/                sprite modules
└── runs/
    └── cycle-0001/
        ├── director.md
        ├── build.log
        ├── metrics.json
        ├── sessions/       logs of each game instance
        └── reports/        player or reviewer reports
```

## 10. Safety

| Risk                            | Prevention                                                     |
| ------------------------------- | -------------------------------------------------------------- |
| Builder breaks the game         | Build and test gate, retries, revert to the last good commit   |
| Quality decreases over cycles   | `docs/DESIGN.md` as anchor, git tag for each cycle, human gate |
| Player agents cheat             | Game tools only, no file access                                |
| Agents change the harness       | Protected folders (section 3)                                  |
| Invented reports                | Lead agent checks reports against game logs                    |
| Usage limit of the subscription | Few agents, `max_cycles`, `max_agent_turns`                    |
| Endless loop                    | `max_cycles`, `stop_after_no_progress`                         |

## 11. Build order of the harness

1. **H1:** Cargo workspace, `game/core` with an empty hex map, `game/headless`
   MCP server with the four tools.
2. **H2:** One player agent plays one instance through `claude -p`. Report and
   log are saved.
3. **H3:** The orchestrator runs N instances, collects reports, runs the logic
   lead, makes the git commit.
4. **H4:** Builder step with the build and test gate.
5. **H5:** Director and the asset orchestra.

After H3, the harness can start to develop MVP 1 of the game.

## 12. Transparency and usage control

- **`runs/ledger.jsonl`:** one line for each agent call (role, model, effort, time, tokens, cost value,
  session and week usage in percent), each cycle, each wait for the usage limit, and each run start and stop.
- **`STATUS.md`:** the harness rewrites it at each phase and commits it with each cycle, before each wait between cycles, and at each stop.
  It shows the state (running, waiting, stopped and why), the next step, the usage of this run and today,
  the subscription session and week percentages, and tables by cycle, day, and role.
- **`[budget]` in `harness.toml`:**
  - `max_session_percent`, `max_week_percent`: thresholds for the subscription usage. Claude Code reports
    the real values after each agent call (`rate_limit_event` in `--output-format stream-json`).
  - `on_usage_limit`: `"wait"` waits for the reset and continues; `"stop"` ends the run.
  - `max_usd_per_run`, `max_usd_per_day`, `max_hours_per_run`: optional limits, checked before each cycle.

