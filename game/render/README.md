# brassblight-render

The render mode of Brassblight: a window with placeholder pixel art and mouse and keyboard input,
for human players. It plays the same campaign as the text mode (the headless MCP server): the ship,
then an expedition, then the ship again. All rules live in `brassblight-core`; this crate only draws
the state and turns input into the same actions that the text mode uses (`analyse minerals`,
`launch`, `move 1 0`, `attack 4`, `end_turn`, ...).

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
| `--seed N` | Campaign seed (default 1, as in the headless mode). Expedition 1 uses the same seed. |
| `--actions FILE` | Apply these actions first: one action text per line, as in the text mode. The file can have ship actions and more than one expedition. Empty lines and lines starting with `#` are skipped. The program stops with an error at the first illegal action. |
| `--market` | Open the market view of the ship, after the actions. The program stops with an error when the squad is on an expedition. |
| `--card KEY` | Select this card or one-use item of the active unit, after the actions, for example `--card leap`. The map then marks the targets. The program stops with an error when the unit does not have the card or when the card has no target. |
| `--screenshot PATH` | Do not open a window: render the state to a PNG at `PATH` and exit (see below). |
| `--sprites` | Only with `--screenshot PATH` (otherwise exit code 2): render the sprite sheet and not the state (see "Sprites"). |

**Rule for the start of an actions file:** if the first action is an expedition action (for example
`move 1 0`), the program does `launch` first. If the first action is a ship action, the program adds
nothing. This rule is only for the first action: after the end of an expedition, the file needs its
own `launch`. A file without actions stays on the ship.

## The ship screen

A normal start opens the ship screen. From top to bottom it shows:

- the result of the last expedition: outcome, planet, pay, the pilots that came back, the lost pilots
  and the new recruits, then one line for each squad unit, for example
  `Cog [3]: escaped in round 9 | damage taken 12 | mutation 5 (level 1) | kills 1 | pods 0`;
- the stock of the three materials and the ship upgrades;
- the roster: the mech model, the trait of the pilot, the start values, the free slots and the upgrades
  of each mech;
- the three planets, one row each: the level, the state (`SELECTED`, `open` or `LOCKED`), the apex monster
  with its values, and the rewards of a VICTORY;
- the actions `analyse`, `research`, `fit` and `launch`, each with its cost and its effect, and the line
  that opens the market view;
- the result of the last input (the last line, after `>`).

A legal action has `[click]`, `[key L]` or `[key M]` and a lighter bar. An action that is not legal is grey and
has its reason (`Not legal: ...`) at the end of its row, or on the row below it when the row has no space. A click
on a grey line only shows the reason again.

A click on the row of an open planet selects it for the next launch. `P` selects the next open planet. The
selection costs nothing and stays after an expedition. A click on a locked planet shows the reason in the
last line: Iron Reach opens after one VICTORY on Rustmoor or Fume Fen.

`fit` needs two clicks: first the upgrade, then the mech. The mech has a line below the selected
upgrade, and its line in the roster does the same. `Esc` cancels the selection.

The upgrade `escape` is the escape device (see `V` in the controls). `analyse minerals` unlocks its research,
and the research costs 1 mineral. The device works one time: after an escape the mech does not have it, and the
other upgrade stays. `fit` puts a new device on the mech.

The upgrade `springs` puts 2 cards `leap` into the deck of the mech (see `1` - `9` in the controls). `analyse bio`
unlocks its research, and the research costs 1 bio material.

`seismograph` is a ship upgrade. `analyse minerals` unlocks its research, and the research costs 2 minerals. It works
at once and in each later expedition. It has no line in the `fit` list, uses no slot, and stays after a DEFEAT. The
panel of an expedition then also shows the exact hex of the apex. The stock line shows the ship upgrades that you
have (`SHIP UPGRADES: seismograph`).

The end of an expedition opens a result screen with the outcome, the line of each squad unit and the last events. One key or one
click then opens the ship screen. This input does nothing else.

### The market view

`M`, or a click on the line `[key M] market`, opens the black market. `M`, or a click on the line
`[key M] ship`, closes it. The view shows the stock, the roster, the 5 mech models and the 3 pilots, each
with its cost and its values. A line that is not legal is grey and has its reason, as on the ship screen.

`buy` and `hire` need two clicks, as `fit` does: first the model or the pilot, then the mech. A new mech
keeps the pilot and the upgrades of the old mech. A new pilot keeps the mech and its upgrades. `Esc`
cancels the selection; without a selection, `Esc` closes the market view. `L` does `launch` here too.

## The expedition screen

- **Screen:** 1600x900 pixels, so that the radius-12 map fits left of the panel at scale 2.
- **Map (left):** pointy-top hexes in the same axial coordinates `(q, r)` as the text mode. Each
  sprite is 16x16 pixels, scaled by a whole number (2 at the default size, the largest scale at
  which the whole map fits) with nearest-neighbour sampling. Terrain: plain, scrub (cover), rock
  (blocked), ridge (high ground); a mined rock has its own sprite but counts as scrub.
- **Fog of war:** only what the squad sees is drawn at full brightness. Hexes seen before but not in
  sight now are dimmed (a dark half-transparent overlay) and show only their terrain; hexes never
  seen are not drawn at all. Enemies out of sight are not drawn.
- **Landing zone:** a white ring on each landing-zone hex (always shown, even under the fog). Squad
  units extract there with `X`.
- **Units:** Ada, Brask and Cog (squad), Blightlings a to f and the apex monster of the planet
  (enemies, only when in sight): the Brassback on Rustmoor, the Sporemaw on Fume Fen, the Gearhorn on
  Iron Reach. Each apex has its own sprite. The small label in the top-left corner is the text-mode glyph
  (`1`-`3`, `a`-`f`, `A` for the apex). The bar above a unit is its HP (green for the squad, red for
  enemies). A squad unit with a `rampart` or `ripper` mech has the sprite of this mech. The other mechs
  have the sprite of the place in the squad (1, 2 or 3), also with a recruit or a new pilot.
- **Open mutation offer:** a white plus on a dark square in the top-right corner of a squad unit that
  can choose a bonus, also when the unit is not active. The unit list shows `+ OFFER` for it.
- **Turned pilots:** a squad unit that mutates completely becomes an enemy. All turned pilots
  have the sprite `turned_pilot`, a red ring, a red HP bar and a red label (`X`, `Y` or `Z` for unit 1, 2
  or 3, as in the text mode). It is drawn only when the squad sees it, like other enemies.
- **Rings:** brass = the active unit; teal = a legal move; ochre = a legal climb; grey = a legal
  mine; green = a legal flank; red = an enemy you can attack (or an enemy target of the card you
  picked; a squad unit that Patch can heal has a green ring); white = the landing zone. While a trap
  or a leap waits for a target, teal = a hex where you can place the trap or to which the unit can leap.
- **Wrecks:** the sprite `wreck` on the hex of each crashed mech that is not salvaged, from the
  start and also on hexes never seen. A unit on the hex hides the wreck.
- **Supply caches:** the sprite `cache` on the hex of each supply cache that is not searched, from the
  start and also on hexes never seen. A unit on the hex hides the cache.
- **Steam traps:** the sprite `trap` on the hex of each trap that the squad placed (`T` in the text mode). A
  unit on the hex hides the trap. The trap stays until an enemy triggers it.
- **Blight pods:** the sprite `blight_pod` on the hex of each full blight pod (`*` in the text mode), from the
  start and also on hexes never seen. A unit on the hex hides the pod. An empty pod has no sprite. A pod does not
  block movement, and enemies ignore it.
- **Threats:** a red line from each enemy in sight (or from the hex it will step to first, shown
  with a purple ring) to the squad unit it will attack on its next turn, with the hit chance on a dark
  background. The hit chance is as near as possible to the middle of the line. It never covers an HP
  bar, a glyph, an offer mark or another hit chance. It covers no sprite of a unit if a free place near
  the line exists. If no such place exists, it can cover a part of a sprite.
  Dormant enemies and the roaming apex have no line. An enemy that a steam trap stops has no line; the panel
  shows `no attack [trap at (2, -1) stops it]` for it.
- **Panel (right):** campaign seed, expedition number, round, the enemy count (remaining, the goal, out of sight) and the number of
  extracted units, and after an escape also of escaped units (the goal names the apex of the planet; while it is alive and out of sight, the goal shows its sign: direction,
  nearest squad unit and distance band, for example `NE of Cog 10-12`, and with the ship upgrade `seismograph` also its
  exact hex, for example `NE of Cog 10-12, seismograph: at (5, -4)`; `hidden by rock or ridge` means that the apex is at most 5
  hexes from this unit, but the terrain blocks the line of sight), turn order (the active unit
  between `>` and `<`, enemies out of sight as `?`), the active unit with its mech, its trait, AP, hand, pile sizes
  and one-use items (each kind with its number key and the uses left, for example `Items: [3] trap x2`),
  the open mutation offer of the active unit (each bonus with its key and its full effect),
  the units in sight (each squad unit with its mutation and the turn estimate, for example
  `mut 5/15, turns in 10`, its perks, for example `perks: boiler`, and its one-use items, for example
  `items: trap x2`; a unit that is not active shows `AP -/3`, because its AP has no use now), the materials that
  the squad carries, the blight counter (`Blight 2/15`: it rises by 1 each round from round 6),
  the `BLIGHT WARNING` lines of the text mode (a unit that turns into an enemy soon, or before it can
  reach the landing zone; for a unit with the escape device the line also names `escape`), the apex with its values (HP, damage, speed, range, carapace) while it is alive,
  with a note if it has a carapace, threats, a `Signs:` line when hidden enemies are
  within 6 hexes (squad unit, direction, distance band `1-3` or `4-6`, and `x2` or more when
  several hidden enemies share one sign; never a hex), the `FAR SIGN` line of the text mode when no
  sign shows, a `Wrecks (W):` line with the
  content (`harpoon`, `patch` or `salvaged`) and the hex of each wreck, a `Caches (C):` line with the
  content (`surge`, `trap`, `boiler`, `barrel` or `searched`) and the hex of each supply cache,
  a `Pods (*):` line with the state (`full` or `empty`) and the hex of each blight pod,
  a `Traps (T):` line with the hex of each steam trap (only when there are traps),
  the notes of the text mode for the active unit (`HAND NOTE`, `NOTE`, `OPEN TURN` and `RETURN`),
  the legal actions with the click or key that does each one (an attack, jab or harpoon on the apex also
  shows its damage and the carapace note, for example `2 damage (carapace 1: damage -1)`,
  `3 damage, carapace 1 ignored: Ada has mutation level 1`, or
  `1 damage, carapace 1 does not reduce this hit (minimum 1 damage)`), up to 10 of the last
  events (fewer when the panel is full), and the result of your last input. The text mode also has a `LANDING ZONE` line; the
  panel does not show it, because the map shows the landing zone.
- **Warnings:** a line that starts with `!` below a legal action is the warning of the text mode, with the
  same words: a kill or a blight pod that makes the unit unstable or turns it, `[wakes ...]`, an Aim without a later
  attack, the hand that `salvage` discards, what an `escape` loses, and the AP and cards that `end_turn` loses. When the panel is too
  small, the moves, climbs, mines and flanks without a warning share one line (`click the hex: ...`), and the
  target hexes of a trap share another line (`key 3, click the hex: ...`). The target hexes of a leap share one line
  for each different warning. The notes
  and the warnings stay.
- **End:** the outcome is VICTORY (the apex is dead and at least 1 squad unit extracted), DEFEAT (all squad
  units are destroyed or turned) or RETREAT (all other cases with at least 1 unit that extracted or escaped;
  not a win). An escape does not count for VICTORY. The materials (minerals, bio material, apex parts) go to
  the ship only when at least 1 unit extracted at the landing zone. An escape alone or a DEFEAT loses them, but
  the stock of the ship stays. A VICTORY also gives the pay of the planet.
- **Mutation:** the mutation of a squad unit is the blight + 2 for each of its own kills + 3 for each blight
  pod that it absorbed. From 12 on
  the panel shows `unstable`: Regrowth stops. `turns in 3` is the turn estimate: without new kills or pods, the unit
  turns into an enemy in 3 rounds, at the start of its turn. Each kill and each pod makes the estimate shorter. The panel
  shows `turns this round` when the unit turns in this round. The blight takes no HP. The JSON state also has
  `turns_in` (the estimate), `items`, `mutation_level`, `mutations` and `mutation_offer` for each squad unit, and `rounds_left`, the rounds
  until the blight is 15.

## Controls

| Input | Action |
|---|---|
| Left click on a line with a lighter bar | Do this action: a ship action, or a bonus of the mutation offer. |
| `L` | On the ship: `launch`, the start of the next expedition. |
| `M` | On the ship: open or close the market view. |
| `P` | On the ship: select the next open planet for the next launch. |
| `Q`, `W`, `T` | Take bonus 1, 2 or 3 of the open mutation offer of the active unit (0 AP). A click on the line of the bonus does the same. Without an offer the key does nothing and the panel says why. |
| Left click on a hex | Move there if that is a legal move; otherwise attack the enemy there if that is legal; otherwise climb, mine or flank there if that is the only legal action for that hex; otherwise, on a hex that is 2 or more hexes away, `go q r`: walk toward it, up to the AP of the unit. This also works on the unseen hex of a wreck, of a supply cache, of a full blight pod or of the apex as the seismograph shows it. The last line shows the result or the reason why `go` does not work. While a card waits for a target, a far click does not walk. |
| `1` - `9` | Play the card in that hand slot, or a one-use item: the items have the numbers after the hand, as the `Hand:` line shows. A card that needs a target waits for a click on a highlighted unit: Jab on an adjacent enemy, Harpoon on an enemy in sight within 3 hexes (4 damage, ignores the carapace of the apex; you get Harpoon and Patch only from a wreck, but you can play them on any hex), Patch on the active unit itself or an adjacent squad unit that has lost HP (+4 HP). Aim works only with 2 or more AP and an enemy in sight; otherwise the panel says why not and the card stays in the hand. Leap (only from the mech upgrade `springs`) waits for a click on a highlighted hex: a free hex exactly 2 hexes away that the squad has seen, not a rock and not a ridge. The hex between can be a rock, a ridge or a unit. The panel shows its key only when the active unit has the card in the hand. Surge and Trap are one-use items from a supply cache, not cards: each play costs 1 AP and removes 1 use, and only the unit that searched the cache can play them. With Surge this unit gets 2 AP (net +1 AP after the cost) in this turn. Trap waits for a click on a highlighted hex: an adjacent passable hex without a unit and without a trap. The trap snaps when an enemy moves onto its hex or next to it: the enemy takes 6 damage (the carapace does not count) and its turn ends. Squad units do not trigger it. |
| `S` | Salvage the wreck under the active unit (1 AP): the unit discards its hand and takes 2 cards of the wreck. Each wreck works once. Elsewhere the key does nothing and the panel says why. |
| `C` | Search the supply cache under the active unit (1 AP). Each search gives this unit +4 HP, up to its max HP. An item cache gives this unit 3 uses of a one-use item (`surge` or `trap`); the hand does not change. A perk cache gives this unit a perk for this expedition: `boiler` (+1 max AP from the next turn of the unit on; -2 speed at once: speed sets only the turn order, which changes from the next round) or `barrel` (+1 attack range). Each cache works once. Elsewhere the key does nothing and the panel says why. |
| `B` | Absorb the blight pod under the active unit (1 AP): this unit gets +3 mutation for this expedition, and the squad gets +1 bio material. Each pod works once. The unit reaches its next mutation level earlier, but it also turns into an enemy earlier. Elsewhere the key does nothing and the panel says why. |
| `F` | Field repair (2 AP): the active unit restores up to 4 HP to itself (a pilot with the trait mechanic: up to 6 HP), not above its max HP. It works only below max HP and with no awake enemy in sight within 6 hexes of the unit (a dormant enemy and a roaming apex are not awake). Otherwise the key does nothing and the panel says why. |
| `Esc` | Drop a card that waits for a target, or an upgrade, a mech model or a pilot that waits for a mech. Without a selection, close the market view. |
| `X` | Extract the active unit: only on a landing-zone hex (it leaves the map for good). Elsewhere the key does nothing and the panel says why. It also works with 0 AP when the unit came to the landing zone in this turn, or when the apex is dead: then the turn does not end by itself. |
| `V` | Escape (1 AP): the active unit leaves the map at once, from any hex. The panel shows the key only when the mech of the active unit has the escape device. The device works one time. An escape carries no materials and does not count for VICTORY. Without the device the key does nothing and the panel says why. |
| `E` | End the turn. |
| `R`, then `R` | Restart the full campaign with the same seed. All progress is lost, so the first `R` only asks. Any other input cancels the restart and does nothing else. On the result screen, `R` opens the ship screen, as any other key does. |

Enemy turns run automatically after your turn ends, exactly as in the text mode. Goal: destroy the
apex monster of the planet, then extract the squad at the landing zone. Blightling kills are optional: they
give mutation, and mutation levels cut through the carapace of the apex.

## Screenshot mode

```sh
cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --seed 4 --actions moves.txt --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --market --screenshot /tmp/bb.png
```

The first command shows the ship screen, and the last command shows the market view. To see the map, use an actions file: the line `launch` alone
shows the start of expedition 1. The PNG shows the state after the last action. After the end of an
expedition this is the result screen; a ship action after it shows the ship screen.

This mode is for the asset reviewer agents. It needs no user input and no display: it does not
open a window (it works without `DISPLAY` or `WAYLAND_DISPLAY`, for example over SSH), renders
into an offscreen 1600x900 image, waits at least 120 frames and 1.5 seconds (so that the sprite
shaders are compiled; with a shorter wait only the text shows), saves one PNG and exits with code 0. It still needs a
GPU driver that `wgpu` can use (Vulkan, for example); without one, Bevy stops with an error and
the exit code is not 0.

Exit codes: 0 = saved, 1 = rendering or saving failed, 2 = bad arguments or a bad actions file.

## Sprites

The sprites are plain data in `game/sprites` (crate `brassblight-sprites`): one file per asset in
`game/sprites/src/sprites/<id>.rs`, with rows of palette characters (`.` = transparent). The
palette and style rules are in `assets/style.toml`, the list of assets in `assets/manifest.toml`.
`cargo test -p brassblight-sprites` checks sizes, palette keys, the outline rule and the manifest.

The sprite sheet is for the human review:

```sh
cargo run --release -p brassblight-render -- --sprites --screenshot /tmp/sprites.png
```

The image shows each sprite at a large whole-number scale on the ground colour, with its id and its status
from the manifest. It shows no game state, so `--seed`, `--actions` and `--market` do not change it. A
human changes a status to `approved`.
