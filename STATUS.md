# Brassblight harness status

_Updated 2026-12-13 18:50 (local time on the dev PC). Written by the harness; do not edit._

🔴 **STOPPED** at 2026-12-13 18:50: human gate after 1 cycles: read STATUS.md and next-steps.md, then run the harness again

**Next step:** Slice 4: dormant enemies keep hands, shorter contact distance, batched `act`, compact `act` output

**This run:** started 2026-12-13 18:36, 1 cycles finished, usage $5.78 of $40, time 15 min of 8 h.  
**Today:** usage $5.78.  
**Subscription:** session 33% (resets 2026-12-13 23:30, threshold 70%), week 70% (resets 2026-12-15 04:00, threshold 90%). Measured 18:50.

## Last cycles

| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |
|---|---|---|---|---|---|---|---|---|
| 0019 | 2026-12-13 18:36 | 14 min | ok | $4.28 (1x) | $1.14 | $0.36 | **$5.78** | Slice 4: dormant enemies keep hands, shorter contact distance, batched `act`, compact `act` output |
| 0018 | 2026-12-12 08:42 | 17 min | ok | $6.98 (1x) | $0.72 | $0.25 | **$7.95** | Expedition slice 3: readable signs, a short fight pace, a mutation counter and a legible hand |
| 0017 | 2026-12-12 08:24 | 18 min | ok | $7.49 (1x) | $0.46 | $0.30 | **$8.25** | Expedition slice 2: multi-hex `go`, scouting signs, fog fixes, keep cards when no enemy is in sight |
| 0016 | 2026-12-11 09:03 | 22 min | ok | $7.27 (1x) | $0.31 | $0.26 | **$7.84** | Expedition slice 1 — large map, fog of war, dormant enemies, extraction |
| 0015 | 2026-12-10 23:00 | 4 min | ok | - | $0.21 | $0.97 | **$1.18** | Flank bonus +10 instead of +20 |
| 0014 | 2026-12-10 22:53 | 4 min | ok | - | $0.35 | $1.18 | **$1.53** | A squad unit's turn ends automatically when its AP reaches 0 |
| 0013 | 2026-12-10 18:23 | 4 min | ok | - | $0.20 | $0.93 | **$1.13** | Blightlings get 12 HP and deal 3 damage |
| 0012 | 2026-12-10 18:12 | 6 min | ok | - | $0.23 | $1.52 | **$1.75** | Enemies use their spare AP to step to a better attack, and THREATS shows the step |
| 0011 | 2026-12-10 18:03 | 4 min | ok | - | $0.15 | $1.03 | **$1.18** | Enemy target choice uses hit chance (best odds first, then lowest HP) |
| 0010 | 2026-12-10 17:56 | 4 min | ok | - | $0.23 | $1.05 | **$1.29** | THREATS — show each enemy's next attack (target and hit chance) in the state |
| 0009 | 2026-12-10 13:25 | 4 min | ok | - | $0.18 | $1.17 | **$1.36** | Flank — a 1-AP basic action that dashes 2 hexes to join an ally next to an enemy |
| 0008 | 2026-12-10 13:19 | 4 min | ok | - | $0.14 | $0.89 | **$1.02** | Discard unplayed cards at the end of each turn so the hand keeps cycling |

## Usage by day

| Day | Cycles | Usage | Agent time | Waiting for the limit |
|---|---|---|---|---|
| 2026-12-13 | 1 | $5.78 | 19 min | - |
| 2026-12-12 | 2 | $16.20 | 39 min | - |
| 2026-12-11 | 1 | $7.84 | 25 min | - |
| 2026-12-10 | 15 | $16.08 | 1 h 19 min | - |

## Usage by role (all time)

| Role | Model / effort | Calls | Usage | Share | Average time |
|---|---|---|---|---|---|
| builder | not recorded (before the ledger) | 3 | $21.75 | 47% | 16 min |
| builder | opus / medium | 1 | $4.28 | 9% | 10 min |
| logic-lead | not recorded (before the ledger) | 17 | $14.57 | 32% | 3 min |
| logic-lead | sonnet / high | 1 | $0.36 | 1% | 2 min |
| player | haiku / low | 4 | $1.14 | 2% | 2 min |
| player | not recorded (before the ledger) | 67 | $3.80 | 8% | 1 min |

---
Usage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.
