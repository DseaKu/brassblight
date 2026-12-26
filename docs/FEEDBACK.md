# Feedback of the owner

This list holds each point of the owner and its state. The next steps come from this list first.
States: `open`, `planned (cycle NNNN)`, `done (cycle NNNN)`.

| # | Date | Point | State |
|---|---|---|---|
| 1 | 2026-12-26 | Level-up: the selection opens in the middle. The player must select a bonus or decline. Before that, no other action is possible. | planned (cycle 0051) |
| 2 | 2026-12-26 | The radial menu is good in an expedition. Remove it from the ship. | planned (cycle 0052) |
| 3 | 2026-12-26 | Art direction. The owner likes the underground city of *Arcane*, together with *The Last of Us*: everything has moss and fungus. The owner selected the style with an eye test. | done (2026-12-26): `docs/art/STYLE.md` |
| 4 | 2026-12-26 | Larger sprites. The eye test asks for more detail than the first plan: mechs approximately 64 to 72 pixels, apex monsters approximately 180x120. | planned: art 1 and art 2 |
| 5 | 2026-12-26 | Light and depth on the map: shadows, height, fog, steam and spores. | planned: art 3 and art 4 |
| 6 | 2026-12-26 | A real UI design: thin brass lines with curved corners, icons, a font for titles. | planned: art 5 |
| 7 | 2026-12-26 | More movement: idle movement, steam, stronger hits. | planned: art 6 |
| 8 | 2026-12-26 | Sound. | planned: last, not important |

## Order

1. **Cycle 0051:** the level-up window with `decline` (point 1).
2. **Cycle 0052:** the ship without the radial menu (point 2). A click on a mech, a station, a model or a pilot opens the
   same type of window in the middle, with one card for each choice. A click outside closes it.
3. **Art cycles**, all with `docs/art/STYLE.md`:
   - **Art 1:** the sprite code in Rust, and the 5 mechs with it.
   - **Art 2:** the enemies, the apex monsters, the plants and the objects.
   - **Art 3:** the ground: tiles with steps, walls, moss and water.
   - **Art 4:** the light: a dark scene with lamps and glowing parts, and shadows.
   - **Art 5:** the windows, icons and fonts, also on the ship.
   - **Art 6:** the movement: idle movement, steam, water, stronger hits.
4. **Later:** the ranged enemy Spitter (cycle 0050, stopped; the work is in a git stash on the dev PC). Two Spitters made the game much too hard: a squad that
   grows first won 12 of 100 games, and the target is 27 to 33. Use one Spitter, farther from the landing zone.
5. **Last:** sound (point 8).
