# Brassblight harness status

_Updated 2026-12-24 04:01 (local time on the dev PC). Written by the harness; do not edit._

🔴 **STOPPED** at 2026-12-24 04:01: human gate after 1 cycles: read STATUS.md and next-steps.md, then run the harness again

**Next step:** Slice 11: close MVP 2 with field repair, a later blight and clear warnings

**This run:** started 2026-12-24 03:37, 1 cycles finished, usage $11.37 of $40, time 25 min of 8 h.  
**Today:** usage $30.76.  
**Subscription:** session 86% (resets 2026-12-24 07:50, threshold 85%), week 40% (resets 2026-12-29 04:00, threshold 90%). Measured 04:01.

## Last cycles

| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |
|---|---|---|---|---|---|---|---|---|
| 0026 | 2026-12-24 03:37 | 25 min | ok | $9.82 (1x) | $0.95 | $0.59 | **$11.37** | Slice 11: close MVP 2 with field repair, a later blight and clear warnings |
| 0025 | 2026-12-24 03:18 | 19 min | ok | $6.76 (1x) | $1.21 | $0.70 | **$8.67** | Slice 10: complete mutation, a local discard rule, and two safety fixes |
| 0024 | 2026-12-24 02:52 | 26 min | ok | $8.67 (1x) | $1.26 | $0.79 | **$10.72** | Slice 9: salvage wrecks, two strong cards, and three usability fixes |
| 0023 | 2026-12-23 22:31 | 19 min | ok | $5.98 (1x) | $1.42 | $0.68 | **$8.08** | Slice 8: the apex monster "Brassback", and two extract and blight fixes |
| 0022 | 2026-12-23 22:04 | 14 min | ok | $3.47 (1x) | $1.28 | $0.91 | **$5.66** | Slice 7: mutation levels with 1-of-3 bonuses, stronger Blightlings, late blight warning fix |
| 0021 | 2026-12-14 19:22 | 17 min | ok | $4.34 (1x) | $1.29 | $0.34 | **$5.98** | Slice 6: far sign after the first kill, blight death warning, landing hexes, minerals text |
| 0020 | 2026-12-14 14:32 | 16 min | ok | $5.20 (1x) | $0.65 | $0.33 | **$6.18** | Slice 5: safe batches, wake-tag check, clearer `go` errors, aim warning, text fixes |
| 0019 | 2026-12-13 18:36 | 14 min | ok | $4.28 (1x) | $1.14 | $0.36 | **$5.78** | Slice 4: dormant enemies keep hands, shorter contact distance, batched `act`, compact `act` output |
| 0018 | 2026-12-12 08:42 | 17 min | ok | $6.98 (1x) | $0.72 | $0.25 | **$7.95** | Expedition slice 3: readable signs, a short fight pace, a mutation counter and a legible hand |
| 0017 | 2026-12-12 08:24 | 18 min | ok | $7.49 (1x) | $0.46 | $0.30 | **$8.25** | Expedition slice 2: multi-hex `go`, scouting signs, fog fixes, keep cards when no enemy is in sight |
| 0016 | 2026-12-11 09:03 | 22 min | ok | $7.27 (1x) | $0.31 | $0.26 | **$7.84** | Expedition slice 1 — large map, fog of war, dormant enemies, extraction |
| 0015 | 2026-12-10 23:00 | 4 min | ok | - | $0.21 | $0.97 | **$1.18** | Flank bonus +10 instead of +20 |

## Usage by day

| Day | Cycles | Usage | Agent time | Waiting for the limit |
|---|---|---|---|---|
| 2026-12-24 | 3 | $30.76 | 1 h 21 min | - |
| 2026-12-23 | 2 | $13.73 | 45 min | 8 h 34 min |
| 2026-12-14 | 2 | $12.16 | 44 min | - |
| 2026-12-13 | 1 | $5.78 | 19 min | - |
| 2026-12-12 | 2 | $16.20 | 39 min | - |
| 2026-12-11 | 1 | $7.84 | 25 min | - |
| 2026-12-10 | 15 | $16.08 | 1 h 19 min | - |

## Usage by role (all time)

| Role | Model / effort | Calls | Usage | Share | Average time |
|---|---|---|---|---|---|
| builder | claude-opus-5-6 / medium | 5 | $34.70 | 34% | 16 min |
| builder | not recorded (before the ledger) | 3 | $21.75 | 21% | 16 min |
| builder | opus / medium | 3 | $13.83 | 13% | 11 min |
| logic-lead | claude-sonnet-5-6 / high | 5 | $3.67 | 4% | 2 min |
| logic-lead | not recorded (before the ledger) | 17 | $14.57 | 14% | 3 min |
| logic-lead | sonnet / high | 3 | $1.03 | 1% | 2 min |
| player | haiku / low | 32 | $9.20 | 9% | 2 min |
| player | not recorded (before the ledger) | 67 | $3.80 | 4% | 1 min |

---
Usage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.
