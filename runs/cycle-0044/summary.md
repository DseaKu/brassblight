# Cycle 0044

## Build
Passed the gate. Game changed: true.

Slice 24 is done: parts A, B and C are in. `cargo build --workspace`, clippy with `-D warnings` and `cargo test --workspace` all pass. Nothing is committed.

**What changed**
- **Core:**
  - The apex leaves a track on each hex it steps from, and there is an old trail from before the landing. The trail has its own seeded rng, so no other random result changes.
  - The squad only knows tracks on hexes it has seen, and remembers them as they were then.
  - Known tracks appear in the `TRACKS` line (newest 3), as the `:` map glyph, in the legend and rules text, in the JSON snapshot and as an event.
- **Results:** the expedition report and the `game_over` log entry now have `tracks_found` and `apex_seen_round`. The MCP tool names are unchanged; the instructions and the `observe` description explain tracks.
- **Window:**
  - There is a new `tracks` sprite (manifest status `draft`), turned in the direction of the step.
  - Tracks also show in the details panel, the hex tooltip, the hex menu, a new tip and two help sentences. There is no new key.

**Tests**
- **New:** 3 unit tests in `track.rs`, 13 in `track_tests.rs`, 2 in headless, 2 for the HUD and 1 for the tip. The hex menu test now also checks that the track note doesn't cover the hex.
- **Changed:** some older tests, only for the new line, event and fields. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with unchanged ranges.

**Measurement:** with seeds 1–20, a track shows in round 1 in 20 of 20 starts on each of Rustmoor, Fumefen and Ironreach.

**Screenshots (seed 1), all viewed**
- **Map, 1920x1080:** two tracks are clear, with white arrows to the NW and dark footprints; one is on a fogged hex. A third is almost hidden under a cache.
- **Map, 1280x720:** the menu note "Tracks: the Brassback went NW, before the landing" is below the hex and leaves the track visible. In an earlier shot, the details panel showed the tracks line below the goal.
- **Help, both sizes:** all text fits, with no cuts or overlaps.

The first screenshots showed a jagged sprite and a note box covering the hex. I fixed both and took the map shots again.

**Limits**
- A track under an object such as a cache is hard to see on the map, because objects are drawn on top. The tooltip, hex menu and `TRACKS` line can still show it.
- `STATUS.md`, `runs/ledger.jsonl` and `runs/cycle-0044/` also show as changed in git; those changes are not mine.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 313,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 13,
  "rejected_actions": 15,
  "sessions": 4
}
```

## Next step
Next step: Slice 25: `go` walks into the fog and around new obstacles, plus three clear warnings

See next-steps.md.
