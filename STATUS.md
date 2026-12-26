# Brassblight harness status

_Updated 2026-12-26 03:23 (local time on the dev PC). Written by the harness; do not edit._

🔴 **STOPPED** at 2026-12-26 03:23: human gate after 1 cycles: read STATUS.md and next-steps.md, then run the harness again

**Next step:** Slice 25: `go` walks into the fog and around new obstacles, plus three clear warnings

**This run:** started 2026-12-25 23:34, 1 cycles finished, usage $7.40 of $40, time 3 h 48 min of 8 h.  
**Today:** usage $7.40.  
**Subscription:** session 20% (resets 2026-12-26 08:00, threshold 85%), week 80% (resets 2026-12-29 04:00, threshold 90%). Measured 03:23.

## Last cycles

| Cycle | Start | Duration | Result | Builder | Players | Lead | Total | Next step planned |
|---|---|---|---|---|---|---|---|---|
| 0044 | 2026-12-26 03:02 | 22 min | ok | $5.41 (1x) | $1.41 | $0.58 | **$7.40** | Slice 25: `go` walks into the fog and around new obstacles, plus three clear warnings |
| 0043 | 2026-12-25 23:01 | 33 min | ok | $9.75 (1x) | $1.46 | $0.71 | **$11.91** | Slice 24: apex tracks, so that the squad can follow the apex |
| 0042 | 2026-12-25 22:30 | 30 min | ok | $7.17 (1x) | $1.48 | $0.65 | **$9.30** | UI 3: animations for moves and attacks, a help screen, tips, and four clear texts |
| 0041 | 2026-12-25 22:04 | 26 min | ok | $6.30 (1x) | $1.33 | $0.53 | **$8.15** | UI 2: a new ship screen and market with tiles and radial menus |
| 0040 | 2026-12-25 10:51 | - | … | $0.00 (1x) ⚠ | $0.00 | $0.00 | **$0.00** |  |
| 0039 | 2026-12-25 08:52 | 25 min | ok | $7.50 (1x) | $1.04 | $0.61 | **$9.15** | Slice 24: add apex tracks, and make three texts clear |
| 0038 | 2026-12-25 04:17 | 26 min | ok | $8.45 (1x) | $1.09 | $0.55 | **$10.09** | Slice 23: add blight pods as a chosen source of mutation, and fix four small problems |
| 0037 | 2026-12-25 03:52 | 25 min | ok | $8.59 (1x) | $1.31 | $0.57 | **$10.47** | Slice 22: add research gear with a new card, add one ship upgrade, and fix four texts |
| 0036 | 2026-12-24 23:11 | 28 min | ok | $11.43 (1x) | $1.23 | $0.58 | **$13.25** | Slice 21: add the escape device, record session results, and make three texts clear |
| 0035 | 2026-12-24 22:52 | 20 min | ok | $7.00 (1x) | $1.20 | $0.59 | **$8.79** | Slice 20: replace the bore item with a steam trap, and make the carapace text clear |
| 0034 | 2026-12-24 17:52 | 28 min | ok | $9.90 (1x) | $1.34 | $0.44 | **$11.68** | Slice 19: make supply caches pay off with one-use items, and clear blight texts |
| 0033 | 2026-12-24 13:31 | 16 min | ok | $3.91 (1x) | $1.25 | $0.53 | **$5.70** | Slice 18: supply caches with run rewards, and full warnings in the window mode |

## Usage by day

| Day | Cycles | Usage | Agent time | Waiting for the limit |
|---|---|---|---|---|
| 2026-12-26 | 1 | $7.40 | 23 min | - |
| 2026-12-25 | 6 | $59.07 | 3 h 40 min | 7 h 35 min |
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
| builder | claude-opus-5-6 / medium | 23 | $153.57 | 61% | 18 min |
| builder | not recorded (before the ledger) | 3 | $21.75 | 9% | 16 min |
| builder | opus / medium | 3 | $13.83 | 5% | 11 min |
| logic-lead | claude-sonnet-5-6 / high | 23 | $14.31 | 6% | 2 min |
| logic-lead | not recorded (before the ledger) | 17 | $14.57 | 6% | 3 min |
| logic-lead | sonnet / high | 3 | $1.03 | 0% | 2 min |
| player | haiku / low | 104 | $30.44 | 12% | 2 min |
| player | not recorded (before the ledger) | 67 | $3.80 | 2% | 1 min |

---
Usage values are the API-equivalent cost that Claude Code reports. With a subscription you do not pay them, but they show how fast the usage limit is used. ⚠ = the builder needed more than one attempt. Raw data: `runs/ledger.jsonl`. Limits: `[budget]` in `harness.toml`.
