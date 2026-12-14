# Brassblight harness status

_Updated 2026-12-14 19:39 (local time on the dev PC). Written by the harness; do not edit._

🔴 **STOPPED** at 2026-12-14 19:39: human gate after 1 cycles: read STATUS.md and next-steps.md, then run the harness again

**Next step:** Slice 6: far sign after the first kill, blight death warning, landing hexes, minerals text

**This run:** started 2026-12-14 19:22, 1 cycles finished, usage $5.98 of $40, time 17 min of 8 h.  
**Today:** usage $12.16.  
**Subscription:** session 45% (resets 2026-12-15 00:20, threshold 70%), week 79% (resets 2026-12-15 04:00, threshold 90%). Measured 19:39.

## Last cycles

| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |
|---|---|---|---|---|---|---|---|---|
| 0021 | 2026-12-14 19:22 | 17 min | ok | $4.34 (1x) | $1.29 | $0.34 | **$5.98** | Slice 6: far sign after the first kill, blight death warning, landing hexes, minerals text |
| 0020 | 2026-12-14 14:32 | 16 min | ok | $5.20 (1x) | $0.65 | $0.33 | **$6.18** | Slice 5: safe batches, wake-tag check, clearer `go` errors, aim warning, text fixes |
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

## Usage by day

| Day | Cycles | Usage | Agent time | Waiting for the limit |
|---|---|---|---|---|
| 2026-12-14 | 2 | $12.16 | 44 min | - |
| 2026-12-13 | 1 | $5.78 | 19 min | - |
| 2026-12-12 | 2 | $16.20 | 39 min | - |
| 2026-12-11 | 1 | $7.84 | 25 min | - |
| 2026-12-10 | 15 | $16.08 | 1 h 19 min | - |

## Usage by role (all time)

| Role | Model / effort | Calls | Usage | Share | Average time |
|---|---|---|---|---|---|
| builder | not recorded (before the ledger) | 3 | $21.75 | 37% | 16 min |
| builder | opus / medium | 3 | $13.83 | 24% | 11 min |
| logic-lead | not recorded (before the ledger) | 17 | $14.57 | 25% | 3 min |
| logic-lead | sonnet / high | 3 | $1.03 | 2% | 2 min |
| player | haiku / low | 12 | $3.08 | 5% | 2 min |
| player | not recorded (before the ledger) | 67 | $3.80 | 7% | 1 min |

---
Usage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.
