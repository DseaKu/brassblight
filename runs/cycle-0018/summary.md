# Cycle 0018

## Build
Passed the gate. Game changed: true.

All six tasks of slice 2 are in, and the gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` (core 141, headless 19, render 29, sprites 10, harness 1).

## What changed
- **Fog leak fixed** (`illegal_reason`): `move`, `climb`, `mine` and `flank` toward a hex that is not in sight no longer mention its terrain or anyone on it. They give only the AP, distance and off-map reasons, plus "(q, r) has not been seen yet" for an unseen hex or "(q, r) is not in sight now" for a remembered one. I checked the other text paths (attack and jab on a hidden id, the legal list, `go`); none names a hidden unit.
- **New action `go q r`**:
  - It finds the shortest path over seen hexes without rock or ridge, going around units in sight, with a fixed neighbour order so ties always resolve the same way.
  - Each step is a normal `move`, with its own event, fog update and wake-ups.
  - It stops when it reaches the hex, runs out of AP, a new enemy comes into sight, an enemy in sight wakes, or the next step is not possible. The result names every reason.
  - If it can't start, it is rejected with no AP spent. It is not in the legal list; the RULES line, the LEGAL ACTIONS header and the MCP instructions explain it. The log records it as one `go` action and a replay runs it again.
- **Signs**: `SENSE_RANGE = 9`. Each hidden enemy within range gives one sign to the nearest squad unit, with one of six directions as on the text map and a band (1-3, 4-6, 7-9). The SIGNS line and the JSON `signs` list never contain a position, an id or dormant/hunting. A SENSING line in the rules explains it.
- **Text readability**:
  - Map rows end with `(q first..last drawn)`, and the map header says each hex is 2 characters wide.
  - Remembered terrain uses the letters `p` plain, `s` scrub, `r` ridge, `k` rock.
  - The turn-order line starts at the active unit marked `*` and ends with `(done: …)`.
- **Hands are kept** when no enemy is in sight at the end of a turn. The next draw only tops the hand up to 2, and the discard line is logged only when cards are actually discarded. Aim and brace still expire as before.
- **Render**: it reads `signs` and shows a `Signs:` line in the side panel; the README says so. One smoke run saved a correct screenshot, and I looked at the image.

## Tests added
- **Core**: fog-safe rejections (no terrain words, no hidden names), `go` (three steps then out of AP, `go` to an adjacent hex equals `move`, stops on sight and on wake, avoids rock, ridge, units and unseen hexes, all rejections, parse round trip, replay), signs (beyond range, all six sectors, no leaks, no sign for a visible enemy, bands, nearest unit, sort order), map rows found by counting from the suffix, kept hand and top-up, a hand of 3 trimmed to 2, the turn-order line, plus vision and card unit tests.
- **Headless**: a scripted session that does `go` out and back and then extracts all three units, and `observe` showing the SIGNS line.
- **Render**: the panel shows `Signs:` only when there are signs.
- Old tests that assumed the old discard rule or the old texts were updated.

## Measured numbers (seeds 1–20)
1. Distance from (0,0) to the nearest enemy: min 8, median 8, max 10.
2. A sign is present at round 1 in **20 of 20** seeds. Enemies start at least 8 hexes out and the squad stands within 1 hex of (0,0), so a range of 9 always reaches the nearest enemy. This means the round-1 sign is always there and carries little information.
3. The sign-following script wakes the first enemy within 6 rounds in **20 of 20** seeds (round 1 in 4 seeds, round 2 in 14, round 3 in 2).
   - Script: each squad unit attacks if it can. Otherwise it takes its own sign (else the first one), picks the hex it can reach this turn in that direction that needs the most steps, and uses `go` to get there. With no sign, it goes to the reachable hex farthest from (0,0).

## Things to know
- **A wake only stops `go` when the woken enemy is in sight.** If a hidden enemy wakes, `go` carries on, because stopping would reveal it.
- **`harness/` is safe.** It counts action kinds by the first word of the action, so `go` simply shows up as a new kind.
- **The turn-order note is worded differently from the step:** "unknown enemy = a hidden Blightling; it acts at this place". The wording in the step contains the text "Blightling a", which broke the existing fog tests that check hidden names never appear.
- **The JSON `turn_order` is unchanged** (whole round, in speed order). Only the text line changed.

Nothing in the step was left undone.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 131,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 8,
  "rejected_actions": 8,
  "sessions": 4
}
```

## Next step
Next step: Expedition slice 3: readable signs, a short fight pace, a mutation counter and a legible hand

See next-steps.md.
