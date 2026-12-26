# brassblight-render

The render mode of Brassblight: a window with placeholder pixel art and mouse input, for human players. It plays the
same campaign as the text mode (the headless MCP server): the ship, then an expedition, then the ship again. All rules
live in `brassblight-core`. This crate only draws the state and turns input into the same actions that the text mode
uses (`analyse minerals`, `launch`, `move 1 0`, `attack 4`, `end_turn`, ...).

## UI goals of the owner

These goals apply to all UI steps:

1. The game feels like a regular XCOM game, but from the top.
2. The game is easy to control. The mouse alone is sufficient. There are few key bindings.
3. A click on a tile opens a radial menu with all available actions for this tile. The UI uses the radial menu a lot.
4. A log like in Baldur's Gate 3 opens and closes. The player can check there what happened.
5. The art style stays as it is. The style comes later.
6. The window is larger.

## Build and run

From the workspace root:

```sh
cargo run --release -p brassblight-render              # seed 1
cargo run --release -p brassblight-render -- --seed 4  # another map and enemy setup
```

The first release build compiles Bevy and takes a few minutes. The same seed and the same actions always give the same
game. The window opens maximized. The player can resize it; the smallest size is 1280x720 points. Texts and buttons
have the same size in points on each screen.

Options:

| Option | Meaning |
|---|---|
| `--seed N` | Campaign seed (default 1, as in the headless mode). Expedition 1 uses the same seed. |
| `--actions FILE` | Apply these actions first: one action text per line, as in the text mode. The file can have ship actions and more than one expedition. Empty lines and lines starting with `#` are skipped. The program stops with an error at the first illegal action. |
| `--market` | Open the market view of the ship, after the actions. The program stops with an error when the squad is on an expedition. |
| `--card KEY` | Select this card or one-use item of the active unit, after the actions, for example `--card leap`. The map then marks the targets. The program stops with an error when the unit does not have the card or when the card has no target. |
| `--menu Q,R` | Open the radial menu of this hex, after the actions, for example `--menu 3,-2`. The camera moves to the hex when the window does not show it. Only in an expedition. |
| `--ship-menu KEY` | Open the radial menu of this tile of the ship, after the actions. The keys are `mech1`, `mech2`, `mech3`, `analysis`, `research`, a model key (for example `tinker`) and a pilot key (for example `agna`). A model key or a pilot key also opens the market. Not in an expedition. |
| `--log` | Open the log, after the actions. It works on the ship, in the market and in an expedition. |
| `--details` | Open the details panel, after the actions. Only in an expedition, and not together with `--log`. |
| `--overview` | Show the full map (the smallest scale). |
| `--help-screen` | Open the help screen, after the actions. (`--help` prints the options.) |
| `--anim SECONDS` | Only with `--screenshot PATH`: draw the playback of the last action of the actions file at this time, for example `--anim 0.3`. After the end of the playback the image shows the normal state. The program stops with an error when the last action has no visible effect. |
| `--tips` | Only with `--screenshot PATH`: show the tip of the current state. A screenshot has no tips without this option; the window always has them. |
| `--screenshot PATH` | Do not open a window: render the state to a PNG at `PATH` and exit (see below). |
| `--size WxH` | The size of the screenshot in pixels, from 320x200 to 8192x8192 (default 1920x1080). Only with `--screenshot PATH`. |
| `--sprites` | Only with `--screenshot PATH` (otherwise exit code 2): render the sprite sheet and not the state (see "Sprites"). |

**Rule for the start of an actions file:** if the first action is an expedition action (for example
`move 1 0`), the program does `launch` first. If the first action is a ship action, the program adds
nothing. This rule is only for the first action: after the end of an expedition, the file needs its
own `launch`. A file without actions stays on the ship.

## Mouse control

The mouse is sufficient for the full game.

| Input in an expedition | Result |
|---|---|
| Left click on a hex | Open the radial menu of this hex. While a card waits for a target: play the card on this hex. |
| Left click on an entry of the menu | Do this action. |
| Left click outside of the menu, right click, `Esc` | Close the menu without an action. |
| Right click on a hex | Do the usual action at once: `attack` on an enemy, else `move` or `go`. If the action has a warning, or if there is no such action, the radial menu opens. |
| Drag with the left or the middle button | Move the map. A drag never opens a menu and never does an action. |
| Mouse wheel over the map | Change the scale. |
| Mouse wheel over the log or the details | Scroll the text. |
| Click on a squad card or on a sprite of the turn order | Center the camera on this unit and mark it. A second click removes the mark. If the unit has a bonus to choose (`+ BONUS`), its mutation offer shows below the cards. |
| Click on an arrow at the window edge | Center the camera on this enemy. |
| Click on a card or an item | Play it. A card with a target first marks its targets; a click on one of them plays the card. `Esc` or a right click cancels. |
| Click on a bonus (left side) | Take this bonus for the unit in the title. This works in the turn of any squad unit and costs 0 AP. |
| `End turn`, `Log`, `Details` | End the turn. Open or close the log or the details. Only one of the two is open at a time. |
| `Help` | Open the help screen. |
| `Menu` | Open a list with `Restart` and `Close`. `Restart` asks before it deletes the progress. |
| A click, a right click or a key during an animation | Finish the animation. This input does nothing else. |

| Input on the ship and in the market | Result |
|---|---|
| Left click on a mech, `Analysis`, `Research`, a mech model or a pilot | Open the radial menu of this tile. |
| Left click on a planet | Select it for the next launch. A locked planet shows its reason. |
| Left click on `Black market`, `Back to the ship` | Open or close the market. |
| Left click on `Last expedition` | Open the result view again. |
| Left click on `Launch to ...` | Start the expedition. |
| Left click on an entry of the menu | Do this action. The menu closes. A grey entry only shows its reason, and the menu stays open. |
| Left click outside of the menu, right click, `Esc` | Close the menu without an action. |
| Mouse on a tile or on an entry | Show the description, and the reason when it does not work now. |
| `Log`, `Help`, `Menu`, mouse wheel over the log | As in an expedition. |

On the result view, the first click or key closes the view and does nothing else.

### Animations

After each action the map shows what happened, also in the enemy turns, one effect after the other:

- **Step:** the sprite slides to the next hex (0.12 seconds). A unit that comes out of the fog appears, and a unit that
  goes into the fog disappears.
- **Attack:** a unit next to its target jumps at it, and a shot from a larger distance is a short line. Then the damage
  or `MISS` shows above the target (0.4 seconds). An attacker out of sight has no line. The HP bar changes at the hit.
- **Trap:** the trap disappears when it snaps, and the damage shows above the enemy.
- **End:** a unit that dies, extracts or escapes stays until its moment, then it fades. A pilot that turns changes its
  sprite.

The animations use the cues of the core (`Game::cues`). They show only what the squad sees, and they change nothing: the
action is done already. One playback has at most 6 seconds; if it is longer, all parts are faster. An effect out of the
window takes no time. A click, a right click or a key finishes the playback and does nothing else. The rings, the threat
lines and the last events show after it. The end of an expedition opens the result view at once.

### The help screen

The button `Help` in the top bar opens one box with the goal, the mouse control, the turns, the hit chance, the mutation,
the extraction and the ship. It works on the ship, in the market and in an expedition. The button `Close`, a click
outside of the box, a right click or `Esc` closes it and does nothing else.

### Tips

The first expedition of a campaign has short tips in a small box: at the first turn, the first known track of the apex,
the first enemy in sight, the first
mutation offer, the start of the blight, the apex in sight and the death of the apex. Each tip shows one time, and one
tip shows at a time. `OK` closes a tip, and `No more tips` stops all of them, also after a restart. A tip never blocks the
map, and its box hides no squad unit and no button. The box is not there while a radial menu is open.

### The camera

- The camera centers on the active squad unit at the start of its turn, after the animations. It does not move when an enemy acts, and it
  does not move during a turn.
- The scale has 6 steps: 1, 1.33, 1.67, 2, 2.5 and 3 times the smallest scale. The real scale is a whole number of
  pixels, so in a small window two steps can have the same scale. The game starts with the third step (5 pixels for
  each sprite pixel at 1920x1080).
- The smallest scale shows the full map between the bars.
- The camera has limits: the map never leaves the window. Each hex can come into the space between the HUD parts.
- An open radial menu closes when the camera moves.
- An enemy in sight of the squad has an arrow at the window edge when the window does not show it. This is also true
  when a part of the HUD, for example the open log, hides the enemy.

### Optional keys

The UI shows no key other than `Esc`, but these keys work: `1` - `9` (card or item), `E` (end turn), `X` (extract),
`V` (escape), `S` (salvage), `C` (search), `B` (absorb), `F` (repair), `H` (help), `Q` / `W` / `T` (bonus 1, 2, 3 of the offer below the squad cards), and on the ship
`L` (launch), `M` (market), `P` (next open planet). `R`, then `R` again, restarts the campaign. A key that does not work
now shows the reason.

`Esc` first cancels a card or closes the radial menu. Then it closes the log or the details, or the
market view.

## The ship screen

A normal start opens the ship screen. From top to bottom it shows:

- **Top bar:** the stock of the three materials, the ship upgrades, the number of finished expeditions, and the buttons
  `Log`, `Help` and `Menu`.
- **Squad:** one tile for each mech: the sprite, the pilot, the mech model, the trait, the start values and the two
  slots. A slot shows its upgrade or `free`.
- **Stations:** `Analysis`, `Research`, `Black market` and `Last expedition`. `Last expedition` is grey before the end of
  the first expedition.
- **Planets:** one tile for each planet: the sprite and the name of its apex monster, the level and the state (`SELECTED`,
  `open` or `LOCKED`).
- **Message:** the result of the last input, in at most 2 rows. The tooltip has the full text when it is longer.
- **Launch button:** it names the selected planet.

The long texts are in the tooltips: the effect of a trait or an upgrade, the deck, the values of the apex, the rewards of
a VICTORY and the reason of a lock.

The mech tiles, `Analysis` and `Research` open a radial menu, as a hex of the map does. Each entry shows its name and its
cost. An entry that is not legal is grey, and its tooltip shows `Not now: <reason>.`

- A mech: `Fit` for each of the 6 mech upgrades.
- `Analysis`: `Analyse` for each of the 3 materials.
- `Research`: `Research` for each mech upgrade and for the ship upgrade `seismograph`.

The selection of a planet costs nothing and stays after an expedition. Iron Reach opens after one VICTORY on Rustmoor or
Fume Fen.

The log on the ship has all events of the campaign, with the heading `SHIP` for the events between the expeditions. The
tiles become narrower while it is open, so it never covers them.

All ship screens scale with the window: at each size they show the same content as at 1280x720 points.

The upgrade `escape` is the escape device. `analyse minerals` unlocks its research, and the research costs 1 mineral.
The device works one time: after an escape the mech does not have it, and the other upgrade stays. `fit` puts a new
device on the mech.

The upgrade `springs` puts 2 cards `leap` into the deck of the mech. `analyse bio` unlocks its research, and the
research costs 1 bio material.

`seismograph` is a ship upgrade. `analyse minerals` unlocks its research, and the research costs 2 minerals. It works
at once and in each later expedition. It has no entry in the menu of a mech, uses no slot, and stays after a DEFEAT. The
goal in an expedition then also shows the exact hex of the apex. The top bar shows the ship upgrades that you
have (`Ship upgrades: seismograph`).

### The result view

The end of an expedition opens a box above the ship screen. It shows the outcome, the reason, the planet, the round, the
pay, the lost pilots and the new recruits, then one row for each squad unit with its sprite, its fate and its values. The
button `To the ship` closes it, and so does each other click or key. This input does nothing else. The station
`Last expedition` opens the box again.

### The market view

The station `Black market` opens the market. The button `Back to the ship` or `Esc` closes it. The view shows the top
bar, the three mech tiles, a tile for each of the 5 mech models and a tile for each of the 3 pilots, with their values
and costs. A tile is grey when no mech can take the offer now. A hired pilot has the word `HIRED`.

A click on a model or a pilot opens a radial menu with one entry for each mech, for example `Replace Ada [1]`. A new mech
keeps the pilot and the upgrades of the old mech. A new pilot keeps the mech and its upgrades. The mech tiles open the
same menu as on the ship.

## The expedition screen

### The map

- **Hexes:** pointy-top hexes in the same axial coordinates `(q, r)` as the text mode. Each sprite is 16x16 pixels,
  scaled by a whole number with nearest-neighbour sampling. Terrain: plain, scrub (cover), rock (blocked), ridge (high
  ground). A mined rock has its own sprite but counts as scrub.
- **Fog of war:** only what the squad sees is drawn at full brightness. Hexes seen before but not in
  sight now are dimmed and show only their terrain. Hexes never seen are not drawn. Enemies out of sight are not drawn.
- **Landing zone:** a white ring on each landing-zone hex (always shown, even under the fog). Squad units extract there.
- **Units:** Ada, Brask and Cog (squad), Blightlings a to f, Spitters s and t, and the apex monster of the planet
  (enemies, only when in sight): the Brassback on Rustmoor, the Sporemaw on Fume Fen, the Gearhorn on
  Iron Reach. A Spitter attacks from up to 3 hexes away. The Blightlings, the Spitters and each apex have their own
  sprite. The small label in the top-left corner is the text-mode glyph (`1`-`3`, `a`-`f`, `s`, `t`, `A` for the apex). The bar above a unit is its HP (green for the squad, red for
  enemies). A squad unit with a `rampart` or `ripper` mech has the sprite of this mech. The other mechs
  have the sprite of the place in the squad (1, 2 or 3), also with a recruit or a new pilot.
- **Open mutation offer:** a white plus on a dark square in the top-right corner of a squad unit that
  can choose a bonus, also when the unit is not active.
- **Turned pilots:** a squad unit that mutates completely becomes an enemy. All turned pilots
  have the sprite `turned_pilot`, a red ring, a red HP bar and a red label (`X`, `Y` or `Z` for unit 1, 2
  or 3, as in the text mode).
- **Rings:** brass = the active unit; teal = a legal move; ochre = a legal climb; grey = a legal
  mine; green = a legal flank; red = an enemy you can attack (or an enemy target of the card you
  picked; a squad unit that Patch can heal has a green ring); white = the landing zone. While a trap
  or a leap waits for a target, teal = a hex where you can place the trap or to which the unit can leap.
- **Wrecks, supply caches, blight pods:** the sprites `wreck`, `cache` and `blight_pod`, from the start and also on hexes
  never seen, until a unit salvages, searches or absorbs them. A unit on the hex hides the sprite.
- **Tracks:** the sprite `tracks` on each hex with a known track of the apex, also when the hex is under the fog. The
  arrow head shows where the apex went from this hex. The squad learns a track when it sees the hex, and the sprite keeps
  the last data that the squad saw. At the landing there is an old trail near the landing zone. Newer tracks are nearer to
  the apex. The sprite is below the units and all other objects. All tracks disappear when the apex dies.
- **Steam traps:** the sprite `trap` on the hex of each trap that the squad placed. It stays until an enemy triggers it.
- **Threats:** a red line from each enemy in sight (or from the hex it will step to first, shown
  with a purple ring) to the squad unit it will attack on its next turn, with the hit chance on a dark
  background. The hit chance is as near as possible to the middle of the line. It never covers an HP
  bar, a glyph, an offer mark or another hit chance. Dormant enemies and the roaming apex have no line. An enemy that a
  steam trap stops has no line.

### The radial menu

The menu has all actions that the active unit can do now for the hex:

- a hex to which the whole squad can walk, also the hex of a squad unit: `March`;
- a free hex: `Move`, `Go`, `Climb`, `Flank`, `Mine`, `Leap`, `Trap`;
- an enemy: `Attack` and each card with this enemy as a target, with the hit chance and the damage;
- another squad unit: each card or item with this unit as a target;
- the active unit: `Search`, `Salvage`, `Absorb`, `Repair`, `Extract`, `Escape`, the cards and items without a target,
  and `End turn`.

`Go` works on each hex 2 or more hexes away, also on a hex that the squad has never seen: the unit walks into the fog. It
finds a new way when new ground blocks the old one, and it stops when an enemy comes into sight or when the hex is rock
or a ridge. When the way crosses unseen ground, the menu and the tooltip of the hex show for example
`Go: 6 steps, into unseen ground`. A known rock or ridge has no `Go`.

`March` is next to `Go`. The whole squad walks toward the hex, each unit in its own turn, for up to 3 rounds: one unit onto
the hex and the others next to it. It costs rounds, and so it costs mutation time. The menu has it only when no enemy is in
sight, no unit is unstable, the active unit has no open mutation offer, the squad is not there already and known rock and
ridges do not close every way. It stops when something important happens, for example when an enemy comes into sight or
when the squad finds its first track or a fresh track after an old one. It passes the other tracks: then the end of the
result names the newest one, for example `Newest track: (2, 3) going E, before the landing.` The last events and the log
show `March toward (3, -2) stopped:` with the reasons. A right click never marches.

Each entry shows its name and its AP cost. An entry with a warning also has a third row with the short reason, for
example `3 AP lost` or `wakes an enemy`. `no extract after` means that the action uses the last AP and ends the turn on
the landing zone, so the unit cannot extract in this turn. `new cards lost` on `Salvage` means that no AP are left for the new cards and that the
end of this turn discards them. `Aim` is in the menu only when the unit can hit an enemy from its hex after it: move into
range first. The mouse on an entry shows the full description and the full warning. A hex
without an action shows the reason, for example `Out of range`. The menu of a hex with a known track shows the line
of the track, for example `Tracks: the Brassback went NE, 2 rounds ago`.

### The HUD

- **Top bar:** the turn order (`?` for an enemy out of sight, a brass border for the active unit), the round, the goal,
  the blight counter and the buttons `Help` and `Menu`. The goal names the apex of the planet. While it is alive and out of sight,
  the goal shows its sign: direction, nearest squad unit and distance band, for example `NE of Cog 10-12`. `hidden by
  rock or ridge` means that the apex is near, but the terrain blocks the line of sight.
- **Left side:** one card for each squad unit: sprite, name, HP, AP, mutation, and the time until the blight makes it an
  enemy, for example `blight: enemy in 19 rounds`. This number counts only the blight: each kill or pod makes the time
  shorter. From mutation 12 on, the word is `unstable`, and Regrowth stops. A unit that is not active shows
  `AP -/3`, because its AP has no use now. A card with
  `+ BONUS` has a bonus to choose. Below the cards is the mutation offer of one unit, with its name in the title: at the
  start of each squad turn the active unit, or else the first other unit with an offer. A click on a card with
  `+ BONUS` shows the offer of this unit. After a choice, the next open offer shows.
- **Bottom bar:** the active unit, its cards and one-use items, and the buttons `End turn`, `Log` and `Details`. A grey
  card does not work now: its tooltip and a click on it show the reason, for example `Not now: no target.`
- **Right side:** the warnings (a `BLIGHT WARNING`, a lethal attack, the way back) and, for a short time, the last events
  and messages. The messages have at most 4 rows. The log has all events.
- **Tooltips:** the mouse on a hex shows the terrain and its effect, the content (wreck, cache, pod, trap), the
  known track of the apex and the unit with its values. For an enemy it also shows the next attack.
- **Log:** all events of the expedition with a heading for each round. The newest event is at the bottom. The colours
  show squad actions, enemy actions, damage and warnings.
- **Details:** the full state as text, for example the 2 newest tracks of the apex below the goal, the units with perks and items, the threats, the signs of hidden
  enemies, the wrecks, caches, pods and traps with their hexes, the notes of the text mode for the active unit, all legal
  actions with their warnings, the last 10 events and the result of the last input.

### The end of an expedition

The outcome is VICTORY (the apex is dead and at least 1 squad unit extracted), DEFEAT (all squad units are destroyed or
turned) or RETREAT (all other cases with at least 1 unit that extracted or escaped; not a win). An escape does not count
for VICTORY. The materials (minerals, bio material, apex parts) go to the ship only when at least 1 unit extracted at the
landing zone. An escape alone or a DEFEAT loses them, but the stock of the ship stays. A VICTORY also gives the pay of
the planet.

Enemy turns run automatically after your turn ends, exactly as in the text mode. Goal: destroy the
apex monster of the planet, then extract the squad at the landing zone. Kills of other enemies are optional: they
give mutation, and mutation levels cut through the carapace of the apex.

## Screenshot mode

```sh
cargo run --release -p brassblight-render -- --seed 4 --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --seed 4 --actions moves.txt --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --seed 4 --actions moves.txt --menu 3,-4 --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --market --size 1280x720 --screenshot /tmp/bb.png
cargo run --release -p brassblight-render -- --ship-menu research --screenshot /tmp/bb.png
```

The first command shows the ship screen. The last two commands show the market view and the menu of `Research`. To see the map, use an actions file:
the line `launch` alone shows the start of expedition 1. The PNG shows the state after the last action. After the end of
an expedition this is the result view; a ship action after it, or `--log`, shows the ship screen.

This mode is for the asset reviewer agents. It needs no user input and no display: it does not
open a window (it works without `DISPLAY` or `WAYLAND_DISPLAY`, for example over SSH), renders
into an offscreen image of 1920x1080 pixels (or `--size`) at scale factor 1, waits at least 120 frames and 1.5 seconds
(so that the sprite shaders are compiled; with a shorter wait only the text shows), saves one PNG and exits with code 0.
It still needs a GPU driver that `wgpu` can use (Vulkan, for example); without one, Bevy stops with an error and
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
