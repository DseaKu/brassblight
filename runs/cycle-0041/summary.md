# Cycle 0041

## Build
Passed the gate. Game changed: true.

UI 1b is complete. Build, clippy with `-D warnings` and all workspace tests pass. I ran the test groups separately and at the same time. I changed only files in `game/render`.

## Changes
**A. Map and camera** (new `camera.rs`)
- **Scale:** there are 6 steps in whole pixels. At 1920x1080 the start scale is 5, and it was 3 before. The smallest scale shows the full map.
- **Movement:** the camera centers on the active squad unit at the start of its turn, and on a click on a squad card. It does not follow enemies.
- **Mouse:** the wheel over the map changes the scale. A drag with the left or middle button moves the map and never does an action.
- **Limits and menus:** the map cannot leave the window. An open menu closes when the camera moves.
- **Arrows:** an enemy in sight but out of the window has an arrow at the edge. A click on it centers the camera.

**B. Texts**
- The unit card shows `blight: enemy in 19 rounds`.
- A menu entry with a warning shows its reason, for example `3 AP lost`.
- The event box has at most 4 rows.
- A grey card always shows `Not now: <reason>.`, in the tooltip and after a click.

**C. README and test time**
- The README has the mouse control, the camera, the options and the 6 UI goals.
- The slowest render test needs less than 24 s. I split the long tests by seed or by window size, and they keep their checks.

## Tests added
- **Camera:** scale steps, limits, the full map, and the correct hex at scale factors 1 and 2.
- **Mouse:** clicks at each scale, and drags without an action or a menu.
- **View:** centering at the start of a turn and from a squad card, and arrows.
- **Texts:** the 4-row box, the reason of a grey card, and the short warnings.
- **From UI 1:** the missing menu test for a squad unit (Patch).

## Screenshots
I looked at all six screenshots at 1920x1080, plus one with arrows and one at 1280x720. I found no overlap of HUD parts and no cut text. The ship screen is still a wall of text, which is UI 2.

## Notes
- I added the option `--overview`, because the screenshot of the smallest scale needs it.
- An enemy behind a HUD part, for example the open log, also has an arrow.
- The wheel scrolls the log or the details only when the mouse is over that panel.
- I did not test the real window by hand. Tests check the mouse logic, but the feel of the drag and of touchpad zoom needs a check by the owner.
- My screenshots and action files are still in `/tmp/bb_ui1b`.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 308,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 13,
  "rejected_actions": 11,
  "sessions": 4
}
```

## Next step
Next step: UI 2: a new ship screen and market with tiles and radial menus

See next-steps.md.
