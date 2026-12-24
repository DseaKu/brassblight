# How the Brassblight harness works

This page shows the harness as diagrams. The details are in `docs/HARNESS.md`.
The big picture of the development (loops, roles, history, costs) is in `docs/DEVELOPMENT.md`.

## 1. One run

A run starts when you type `cargo run --release -p brassblight-harness` on the dev PC (`cac`).
It runs cycles until a stop condition is reached.

```mermaid
flowchart TD
    start([Start the harness]) --> clean{Working tree clean?}
    clean -- no --> abort([Exit: commit or stash first])
    clean -- yes --> budget{Budget limit reached?<br/>usd per run or day, hours}
    budget -- yes --> stop
    budget -- no --> room{Does a full cycle fit<br/>in the 5-hour session?}
    room -- no --> pause[Commit and push the status,<br/>wait for the reset<br/>STATUS.md: WAITING] --> room
    room -- yes --> cycle[[Run one cycle]]
    cycle -- error, build failed<br/>or usage limit with stop --> stop
    cycle -- ok --> progress{No game changes<br/>in N cycles?}
    progress -- yes --> stop
    progress -- no --> gate{Human gate or<br/>max_cycles reached?}
    gate -- yes --> stop
    gate -- no --> budget
    stop([Stop: write STATUS.md,<br/>commit and push])
```

The session check measures the usage before each cycle. It adds the largest usage of the last
3 cycles. If the sum is above `max_session_percent`, the harness waits for the reset. Thus a cycle
does not start when it cannot finish. A session below 5% always starts. With
`on_usage_limit = "stop"`, the run stops and does not wait.

Before this wait, the harness commits `STATUS.md` and `runs/ledger.jsonl`, and pushes all local
commits. It does not commit other changed files. A wait inside a cycle makes no commit.

## 2. One cycle

```mermaid
flowchart TD
    A([Cycle starts]) --> B{next-steps.md<br/>exists?}
    B -- no --> D
    B -- yes --> C[Builder agent<br/>implements next-steps.md]
    C --> P[Revert changes to<br/>protected paths]
    P --> G{Gate:<br/>cargo build, clippy, test}
    G -- pass --> D[Director selects orchestra<br/>now always: logic]
    G -- fail --> R{Retries left?}
    R -- yes --> C
    R -- no --> F[Revert game code,<br/>commit 'build failed'] --> X([Run stops])
    D --> E[N player agents play<br/>N game instances in parallel]
    E --> M[Harness writes metrics.json<br/>from the game logs]
    M --> L[Logic lead reads reports, logs,<br/>metrics and DESIGN.md]
    L --> N[Lead writes the new next-steps.md]
    N --> S[Ledger and STATUS.md updated]
    S --> K[git commit, tag cycle-NNNN, push]
    K --> Z([Cycle done])
```

## 3. Who sees what

The player agents can use only the four game tools. They cannot read the source code.

```mermaid
flowchart LR
    subgraph cac[Dev PC: cac]
        H[Harness<br/>Rust]
        subgraph inst[One game instance per player]
            MCP[brassblight-headless<br/>MCP server]
            CORE[game/core<br/>rules and state]
            MCP --> CORE
        end
        REPO[(Git repository<br/>game/, assets/, docs/,<br/>runs/, next-steps.md)]
    end

    B[Builder<br/>Claude] -- edits game/ and assets/,<br/>runs cargo --> REPO
    PL[Player agents<br/>Claude Haiku] -- observe, actions,<br/>act, log --> MCP
    LEAD[Logic lead<br/>Claude Sonnet] -- reads reports,<br/>logs, DESIGN.md --> REPO
    H -- starts and limits --> B
    H -- starts and limits --> PL
    H -- starts and limits --> LEAD
    H -- commits, pushes --> GH[(GitHub<br/>STATUS.md)]
    REPO --> GH
    YOU([You]) -- read STATUS.md --> GH
    YOU -- edit harness.toml,<br/>next-steps.md --> REPO
```

## 4. Usage control for each agent call

Before each agent call, the harness checks the subscription usage that the last call reported.

```mermaid
flowchart TD
    A([Agent call requested]) --> T{Session % >= max_session_percent<br/>or week % >= max_week_percent?}
    T -- no --> RUN[Run claude -p<br/>with stream-json output]
    T -- yes --> P{on_usage_limit}
    P -- wait --> W[Wait until the reset<br/>STATUS.md: WAITING] --> T
    P -- stop --> S([Mark the limit,<br/>the run stops after this cycle step])
    RUN --> U[Read rate_limit_event:<br/>session % and week %]
    U --> LIM{Answer is<br/>'hit your limit'?}
    LIM -- yes, wait --> W2[Wait 10 min,<br/>try again] --> RUN
    LIM -- yes, stop --> S
    LIM -- no --> LED[Write one line to<br/>runs/ledger.jsonl]
    LED --> Z([Return the result])
```

## 5. Files

| File | Written by | Content |
|---|---|---|
| `harness.toml` | You | Models, effort, number of agents, limits, budget |
| `docs/DESIGN.md` | You | Game design: the anchor for all agents |
| `next-steps.md` | Logic lead (or you) | The next step for the builder |
| `game/`, `assets/` | Builder | Game code, sprites, asset manifest |
| `runs/cycle-NNNN/` | Harness | Reports, game logs, metrics, build logs |
| `runs/ledger.jsonl` | Harness | One line for each agent call, cycle, wait, and stop |
| `STATUS.md` | Harness | Current state, usage, and tables for humans |
