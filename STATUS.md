# Brassblight harness status

_Updated 2026-12-25 04:43 (local time on the dev PC). Written by the harness; do not edit._

🔴 **STOPPED** at 2026-12-25 04:43: human gate after 1 cycles: read STATUS.md and next-steps.md, then run the harness again

**Next step:** Slice 23: add blight pods as a chosen source of mutation, and fix four small problems

**This run:** started 2026-12-25 04:17, 1 cycles finished, usage $10.09 of $40, time 27 min of 8 h.  
**Today:** usage $20.56.  
**Subscription:** session 58% (resets 2026-12-25 08:50, threshold 85%), week 66% (resets 2026-12-29 04:00, threshold 90%). Measured 04:43.

## Last cycles

| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |
|---|---|---|---|---|---|---|---|---|
| 0038 | 2026-12-25 04:17 | 26 min | ok | $8.45 (1x) | $1.09 | $0.55 | **$10.09** | Slice 23: add blight pods as a chosen source of mutation, and fix four small problems |
| 0037 | 2026-12-25 03:52 | 25 min | ok | $8.59 (1x) | $1.31 | $0.57 | **$10.47** | Slice 22: add research gear with a new card, add one ship upgrade, and fix four texts |
| 0036 | 2026-12-24 23:11 | 28 min | ok | $11.43 (1x) | $1.23 | $0.58 | **$13.25** | Slice 21: add the escape device, record session results, and make three texts clear |
| 0035 | 2026-12-24 22:52 | 20 min | ok | $7.00 (1x) | $1.20 | $0.59 | **$8.79** | Slice 20: replace the bore item with a steam trap, and make the carapace text clear |
| 0034 | 2026-12-24 17:52 | 28 min | ok | $9.90 (1x) | $1.34 | $0.44 | **$11.68** | Slice 19: make supply caches pay off with one-use items, and clear blight texts |
| 0033 | 2026-12-24 13:31 | 16 min | ok | $3.91 (1x) | $1.25 | $0.53 | **$5.70** | Slice 18: supply caches with run rewards, and full warnings in the window mode |
| 0032 | 2026-12-24 13:14 | 17 min | ok | $4.10 (1x) | $1.25 | $0.65 | **$6.01** | Slice 17: finish MVP 4 for human players and lower the Brassback carapace |
| 0031 | 2026-12-24 12:52 | 22 min | ok | $7.80 (1x) | $1.36 | $0.81 | **$9.97** | Slice 16: start MVP 4 with the missing sprites, fix the batch turn bug and ease the first hunt |
| 0030 | 2026-12-24 08:44 | 21 min | ok | $6.78 (1x) | $1.52 | $0.79 | **$9.09** | Slice 15: mission selection with three planets and two new apex monsters |
| 0029 | 2026-12-24 08:26 | 18 min | ok | $3.81 (1x) | $1.15 | $0.76 | **$5.71** | Slice 14: the black market with new mechs and new pilots, in text mode and window mode |
| 0028 | 2026-12-24 08:08 | 18 min | ok | $5.44 (1x) | $1.14 | $0.72 | **$7.31** | Slice 13: add the black market with new mechs and new pilots |
| 0027 | 2026-12-24 07:52 | 16 min | ok | $5.52 (1x) | $0.68 | $0.57 | **$6.77** | Slice 12: start MVP 3 with the ship, materials and mech upgrades, and fix `go` |

## Usage by day

| Day | Cycles | Usage | Agent time | Waiting for the limit |
|---|---|---|---|---|
| 2026-12-25 | 2 | $20.56 | 57 min | - |
| 2026-12-24 | 13 | $115.04 | 5 h 22 min | 23 h 30 min |
| 2026-12-23 | 2 | $13.73 | 45 min | 8 h 34 min |
| 2026-12-14 | 2 | $12.16 | 44 min | - |
| 2026-12-13 | 1 | $5.78 | 19 min | - |
| 2026-12-12 | 2 | $16.20 | 39 min | - |
| 2026-12-11 | 1 | $7.84 | 25 min | - |
| 2026-12-10 | 15 | $16.08 | 1 h 19 min | - |

## Usage by role (all time)

| Role | Model / effort | Calls | Usage | Share | Average time |
|---|---|---|---|---|---|
| builder | claude-opus-5-6 / medium | 17 | $117.45 | 57% | 16 min |
| builder | not recorded (before the ledger) | 3 | $21.75 | 10% | 16 min |
| builder | opus / medium | 3 | $13.83 | 7% | 11 min |
| logic-lead | claude-sonnet-5-6 / high | 17 | $11.23 | 5% | 2 min |
| logic-lead | not recorded (before the ledger) | 17 | $14.57 | 7% | 3 min |
| logic-lead | sonnet / high | 3 | $1.03 | 0% | 2 min |
| player | haiku / low | 80 | $23.74 | 11% | 2 min |
| player | not recorded (before the ledger) | 67 | $3.80 | 2% | 1 min |

---
Usage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.
