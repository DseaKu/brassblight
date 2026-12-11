# brassblight-render

The render mode of Brassblight: a window with placeholder pixel art and mouse and keyboard input,
for human players. It shows the same game state as the text mode (the headless MCP server). All
rules live in `brassblight-core`; this crate only draws the state and turns input into the same
actions that the text mode uses (`move 1 0`, `attack 4`, `end_turn`, ...).

## Build and run

From the workspace root:

```sh
cargo run --release -p brassblight-render              # seed 1
cargo run --release -p brassblight-render -- --seed 4  # another map and enemy setup
```

The first release build compiles Bevy and takes a few minutes. The same seed and the same actions
always give the same game.

Options:

| Option | Meaning |
|---|---|
| `--seed N` | Game seed (default 1, as in the headless mode). |
| `--actions FILE` | Apply these actions first: one action text per line, as in the text mode. Empty lines and lines starting with `#` are skipped. The program stops with an error at the first illegal action. |
| `--screenshot PATH` | Do not open a window: render the state to a PNG at `PATH` and exit (see below). |

## Screen

- **Map (left):** pointy-top hexes in the same axial coordinates `(q, r)` as the text mode. Each
  sprite is 16x16 pixels, scaled by a whole number (3 at the default size) with nearest-neighbour
  sampling. Terrain: plain, scrub (cover), rock (blocked), ridge (high ground), and rubble (a mined
  rock; it counts as scrub).
- **Units:** Ada, Brask and Cog (squad), Blightlings a, b and c (enemies). The small label in the
  top-left corner is the text-mode glyph (`1`-`3`, `a`-`c`). The bar above a unit is its HP (green
  for the squad, red for enemies).
- **Rings:** brass = the active unit; teal = a legal move; ochre = a legal climb; grey = a legal
  mine; green = a legal flank; red = an enemy you can attack (or a target of the card you picked).
- **Threats:** a red line from each enemy (or from the hex it will step to first, shown with a
  purple ring) to the squad unit it will attack on its next turn, with the hit chance.
- **Panel (right):** round, turn order (the active unit between `>` and `<`), the active unit with
  AP and hand, all units, threats, the legal actions with the click or key that does each one, the
  last 10 events, and the result of your last input. When the game is over, the panel shows
  VICTORY or DEFEAT.

## Controls

| Input | Action |
|---|---|
| Left click on a hex | Move there if that is a legal move; otherwise attack the enemy there if that is legal; otherwise climb, mine or flank there if that is the only legal action for that hex. |
| `1` - `9` | Play the card in that hand slot. A card that needs a target (Jab) waits for a click on a highlighted enemy. |
| `Esc` | Drop a card that waits for a target. |
| `E` | End the turn. |
| `R` | Restart with the same seed. |

Enemy turns run automatically after your turn ends, exactly as in the text mode.

## Screenshot mode

```sh
cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --seed 4 --actions moves.txt --screenshot /tmp/bb.png
```

This mode is for the asset reviewer agents. It needs no user input and no display: it does not
open a window (it works without `DISPLAY` or `WAYLAND_DISPLAY`, for example over SSH), renders one
frame into an offscreen 1280x800 image, saves it as a PNG and exits with code 0. It still needs a
GPU driver that `wgpu` can use (Vulkan, for example); without one, Bevy stops with an error and
the exit code is not 0.

Exit codes: 0 = saved, 1 = rendering or saving failed, 2 = bad arguments or a bad actions file.

## Sprites

The sprites are plain data in `game/sprites` (crate `brassblight-sprites`): one file per asset in
`game/sprites/src/sprites/<id>.rs`, with rows of palette characters (`.` = transparent). The
palette and style rules are in `assets/style.toml`, the list of assets in `assets/manifest.toml`.
`cargo test -p brassblight-sprites` checks sizes, palette keys, the outline rule and the manifest.
