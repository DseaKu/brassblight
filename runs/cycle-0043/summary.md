# Cycle 0043

## Build
Passed the gate. Game changed: true.

All six parts (A, B, E, C, D, F) are done, and `cargo build`, `clippy -D warnings` and `cargo test --workspace` pass. No rule or game value changed; the slice 11 and slice 15 measurement tests pass unchanged. I committed nothing. I did not open the live window: I checked the animations with tests and screenshots only.

## What changed
- **A. Cues (`game/core/src/cue.rs`):** `Game::cues()` lists steps, attacks, traps, units that leave and pilots that turn, only as far as the squad sees them. I added two small cues for enemies that come into or go out of sight because the squad's view changes.
- **B. Animations (`anim.rs`):** the timeline is a pure function with a 6 s limit. Any click or key only finishes the playback. `--anim SECONDS` works with `--screenshot`.
- **E. Texts:** the level-up, last-AP, mutation-time and route texts are new in the core, the text mode and the window. The radial menu shows `no extract after`.
- **C. Help (`help.rs`):** there is a `Help` button and the key `H`; the numbers come from the core constants.
- **D. Tips (`tips.rs`):** there are six tips, each shown at most once, only in expedition 1.
- **F. README:** updated for all of this.

## Tests added
- **Core:**
  - cue order, and damage equal to the event
  - cues from enemy turns
  - in 8 seeded games, no cue has a hex out of sight
  - the last-AP warning and the new texts
- **Render:**
  - start, end and length of the timeline
  - a dying target stays until its cue
  - input during a playback changes nothing
  - help and tips behaviour, and their places at the required sizes

Older tests that check the changed texts were updated.

## Screenshots
I looked at all eight, at 1920x1080 and 1280x720:
- **Help on the ship and in an expedition:** two columns, no cut text and no overlaps.
- **First tip:** at the top centre, clear of units and buttons.
- **Enemy attack at 0.3 s:** Blightling d jumps at Cog, `-4` shows above Cog, and the bar shows 6/10 HP. The number was hard to read on the terrain, so I put a dark background behind it.

## Please note
- **Camera:** the move to the next active unit now waits until the playback ends.
- **Killing the apex with the last AP:** the turn stays open if the hit kills it, so the warning then says `[ends the turn if the Brassback survives: no extract in this turn]`.
- **Right click:** a move or `go` with the new warning opens the menu first, like other warnings.
- **Extra options:** I added `--help-screen` and `--tips` because the screenshots needed them.
- **Not fully covered:** at 1280x720 and 1920x1080 pixels with scale factor 2, the window is below the minimum of 1280x720 points, and other HUD parts already overlap there. The help box and the `Help` button still fit, but a tip waits if it finds no free place. At 2560x1440 and 3024x1800 with factor 2, everything fits.
- **Open log or details panel:** it shows the new state at once, also during a playback.

## Director
Orchestra: **logic**. The asset orchestra is not implemented yet. Only the logic orchestra is available.

## Players
```json
{
  "actions": 325,
  "agents_ok": 4,
  "limit_reached": 0,
  "max_round": 14,
  "rejected_actions": 13,
  "sessions": 4
}
```

## Next step
Next step: Slice 24: apex tracks, so that the squad can follow the apex

See next-steps.md.
