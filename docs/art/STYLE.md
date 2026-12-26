# Style guide: mossy undercity

The owner selected this style on 2026-12-26 with an eye test (`docs/art/index.html`). Inspirations: the underground city of
*Arcane*, and *The Last of Us*, where moss and fungus cover everything. All shapes and names stay original.

- Target pictures: `docs/art/style-map.png` (the map) and `docs/art/style-window.png` (a window).
- Reference code: `docs/art/scene.js` draws these pictures. It has no dependencies.
- Result: `mood 0.6, moss 1, light 1, depth 1, fog 0, motion 1, outline 1, res 2, ui 2`, answers `2222212022`.

## Rules

1. **World:** an old brass city below the ground. Nature took it back. Green leads, brass and rust support, and warm lamps are the accent.
2. **Moss and fungus:** moss covers most of the ground, the walls and the pipes. Red mushrooms with white dots, shelf fungus and pale threads grow on it.
3. **Units are easy to see.** A unit has less moss than the ground, a dark outline of one pixel, and one part that glows: glass for a mech, eyes for an enemy.
4. **Light:** the scene is dark. Lamps, fungus, water and mechs give the light. Each light has its own colour.
5. **Depth:** high steps between the tiles, with brick side walls and shadows.
6. **Air:** clear, with few spores. No fog that covers the map. The fog of war is a different thing and stays.
7. **Movement:** lively. Mechs move up and down, chimneys give steam, lamps flicker, water flows.
8. **Pixels:** small pixels with much detail. Sizes in pixels: a tile is 72 wide, a mech is approximately 64 to 72 high, a Blightling is approximately 40, an apex monster is approximately 180x120.
9. **Windows:** thin brass lines with curved corners, a thin light line inside, a glowing stone at the top, and a little moss. The background is dark and calm, so that the text is easy to read. The title font is similar to *Federo*.

## How to make the sprites

Text rows of palette characters do not work at this size. The sprites come from code: rounded forms and rods with a material, a
direction of the surface, moss and rust, as `blob`, `rod` and `plot` in `scene.js`. The direction of the surface makes the light possible.

## Colours

| Part | Colour |
|---|---|
| plate | `#5f5a59` |
| stone | `#726968` |
| mud | `#51453d` |
| wall | `#3c3433` |
| brass | `#bb8f47` |
| copper | `#a15d3f` |
| iron | `#56575d` |
| steel | `#9b9fa2` |
| dark | `#282426` |
| glass | `#65d6c6` |
| flesh | `#7e4e75` |
| bone | `#daccae` |
| moss | `#558744` |
| fern | `#76b25c` |
| cap | `#d06b5c` |
| water | `#2a543c` |
| panel | `#1a1718` |
| light of the water | `#77d96b` |
| light of the lamps | `#ff8579` |
| light of the fungus | `#bce6b9` |
| fire in a mech | `#ff8d35` |
| glass and core of a mech | `#7ff2d9` |
| eyes of an enemy | `#ff5d48` |
| border of the tiles in reach | `#b1ecc6` |
