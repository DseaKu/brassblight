# Brassblight harness status

_Updated 2026-12-24 13:14 (local time on the dev PC). Written by the harness; do not edit._

🔴 **STOPPED** at 2026-12-24 13:14: human gate after 1 cycles: read STATUS.md and next-steps.md, then run the harness again

**Next step:** Slice 16: start MVP 4 with the missing sprites, fix the batch turn bug and ease the first hunt

**This run:** started 2026-12-24 09:45, 1 cycles finished, usage $9.97 of $40, time 3 h 28 min of 8 h.  
**Today:** usage $69.62.  
**Subscription:** session 28% (resets 2026-12-24 17:50, threshold 85%), week 50% (resets 2026-12-29 04:00, threshold 90%). Measured 13:14.

## Last cycles

| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |
|---|---|---|---|---|---|---|---|---|
| 0031 | 2026-12-24 12:52 | 22 min | ok | $7.80 (1x) | $1.36 | $0.81 | **$9.97** | Slice 16: start MVP 4 with the missing sprites, fix the batch turn bug and ease the first hunt |
| 0030 | 2026-12-24 08:44 | 21 min | ok | $6.78 (1x) | $1.52 | $0.79 | **$9.09** | Slice 15: mission selection with three planets and two new apex monsters |
| 0029 | 2026-12-24 08:26 | 18 min | ok | $3.81 (1x) | $1.15 | $0.76 | **$5.71** | Slice 14: the black market with new mechs and new pilots, in text mode and window mode |
| 0028 | 2026-12-24 08:08 | 18 min | ok | $5.44 (1x) | $1.14 | $0.72 | **$7.31** | Slice 13: add the black market with new mechs and new pilots |
| 0027 | 2026-12-24 07:52 | 16 min | ok | $5.52 (1x) | $0.68 | $0.57 | **$6.77** | Slice 12: start MVP 3 with the ship, materials and mech upgrades, and fix `go` |
| 0026 | 2026-12-24 03:37 | 25 min | ok | $9.82 (1x) | $0.95 | $0.59 | **$11.37** | Slice 11: close MVP 2 with field repair, a later blight and clear warnings |
| 0025 | 2026-12-24 03:18 | 19 min | ok | $6.76 (1x) | $1.21 | $0.70 | **$8.67** | Slice 10: complete mutation, a local discard rule, and two safety fixes |
| 0024 | 2026-12-24 02:52 | 26 min | ok | $8.67 (1x) | $1.26 | $0.79 | **$10.72** | Slice 9: salvage wrecks, two strong cards, and three usability fixes |
| 0023 | 2026-12-23 22:31 | 19 min | ok | $5.98 (1x) | $1.42 | $0.68 | **$8.08** | Slice 8: the apex monster "Brassback", and two extract and blight fixes |
| 0022 | 2026-12-23 22:04 | 14 min | ok | $3.47 (1x) | $1.28 | $0.91 | **$5.66** | Slice 7: mutation levels with 1-of-3 bonuses, stronger Blightlings, late blight warning fix |
| 0021 | 2026-12-14 19:22 | 17 min | ok | $4.34 (1x) | $1.29 | $0.34 | **$5.98** | Slice 6: far sign after the first kill, blight death warning, landing hexes, minerals text |
| 0020 | 2026-12-14 14:32 | 16 min | ok | $5.20 (1x) | $0.65 | $0.33 | **$6.18** | Slice 5: safe batches, wake-tag check, clearer `go` errors, aim warning, text fixes |

## Usage by day

| Day | Cycles | Usage | Agent time | Waiting for the limit |
|---|---|---|---|---|
| 2026-12-24 | 8 | $69.62 | 3 h 18 min | 10 h 43 min |
| 2026-12-23 | 2 | $13.73 | 45 min | 8 h 34 min |
| 2026-12-14 | 2 | $12.16 | 44 min | - |
| 2026-12-13 | 1 | $5.78 | 19 min | - |
| 2026-12-12 | 2 | $16.20 | 39 min | - |
| 2026-12-11 | 1 | $7.84 | 25 min | - |
| 2026-12-10 | 15 | $16.08 | 1 h 19 min | - |

## Usage by role (all time)

| Role | Model / effort | Calls | Usage | Share | Average time |
|---|---|---|---|---|---|
| builder | claude-opus-5-6 / medium | 10 | $64.06 | 45% | 15 min |
| builder | not recorded (before the ledger) | 3 | $21.75 | 15% | 16 min |
| builder | opus / medium | 3 | $13.83 | 10% | 11 min |
| logic-lead | claude-sonnet-5-6 / high | 10 | $7.32 | 5% | 2 min |
| logic-lead | not recorded (before the ledger) | 17 | $14.57 | 10% | 3 min |
| logic-lead | sonnet / high | 3 | $1.03 | 1% | 2 min |
| player | haiku / low | 52 | $15.05 | 11% | 2 min |
| player | not recorded (before the ledger) | 67 | $3.80 | 3% | 1 min |

---
Usage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.
