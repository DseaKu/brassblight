# Cycle 0042

## Build
Passed the gate. Game changed: true.

The new ship screen and market, with tiles and radial menus, are finished. Workspace build, clippy (`-D warnings`) and tests all pass, including `slice11_measurements_rush_and_grow` and `slice15_measurements` with no change. I changed only `game/render` and committed nothing.

**What changed**
- **Positions:** the new `areas.rs` holds every tile position on the ship, market and result view. Painting and clicks both use it.
- **Ship:** it has a top bar, three mech tiles, four stations, three planet tiles, a message area with at most 2 rows, and the launch button. Long texts are in tooltips.
- **Radial menus:** the ship uses the ring of `radial.rs`, and an `Entry` now holds a game action or a ship action. Grey entries show `Not now: <reason>.` and the menu stays open.
- **Market:** it has 5 model tiles, 3 pilot tiles, `HIRED`, `Replace Ada [1]` menus and `Back to the ship`. `Session::selected` and the two-click flow are gone.
- **Log and result view:** the log opens and scrolls on the ship, and the tiles become narrower so it covers nothing. The result is one centered box with `To the ship`.
- **Options and README:** `--ship-menu KEY` is new, and `--log` also works on the ship. The README is updated.

**Tests added**
- There are 10 in `ship_tests.rs` and 2 in `areas.rs`. They cover:
  - overlaps, window limits and text fit at the required sizes
  - grey entries and closing a menu
  - planet selection
  - the first input on the result view
  - the log, the message area and the screenshot options
- The old ship and market tests now use the new areas, including the tests that each legal action has a click.
- I timed the two tests I expected to be slowest; each took about 20 s alone, under the 25 s limit. I did not time every test alone.

**Screenshots**
- I looked at all 8: the six at 1920x1080, plus the ship and market at 1280x720. The final set has no overlapping tiles and no cut text.
- An open menu covers part of the tiles behind it, as a ring does. In the first set, tile text showed through the menu entries, so they are now opaque.
- The first set also showed a text-mode `fit` command in the message area. It now says `Click a mech to fit it.`

**Open points**
- **Sprite after a purchase:** when Brask gets a `tinker`, the tile still shows the bulwark sprite. This is the existing rule: only `rampart` and `ripper` have their own sprite, and other mechs use the sprite of their place in the squad. It is more visible on the new tiles, so it may deserve a later step.
- **Empty space:** some tiles still have free space at the bottom.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 379,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 17,
  "rejected_actions": 15,
  "sessions": 4
}
```

## Next step
Next step: UI 3: animations for moves and attacks, a help screen, tips, and four clear texts

See next-steps.md.
