# Brassblight – Game Design Document (draft)

> Owner: human. AI agents can read this document, but they must not change it.
> All agent proposals must agree with the pillars in section 1.
> Title: Brassblight.

## 1. Pillars

1. **Hunt the apex.** Each expedition has one goal: track and kill one large apex monster.
2. **Grow before you hunt.** At the start, the squad is too weak. It must collect advantages on the planet first.
3. **Mutation is power and danger.** The planet makes the squad stronger and kills it slowly. Time on the planet is the main risk.
4. **Every step is tactical.** The game is always turn-based. Exploration and battle are the same mode.
5. **Steampunk mutant.** Brass, steam, and pipes, changed by alien biology. All names, characters, and art are original.

## 2. Setting

- A human alliance fights a spreading alien species across many planets.
- The player leads a team of mercenaries. The alliance pays them to clear alien planets.
- The mercenaries are pilots of steam-powered mechs.
- The planets are alive with alien biology. It mutates machines and people.

## 3. Game layers

### 3.1 Ship (base, meta progression)

- The base is a spaceship.
- The player analyses collected materials. Analysis unlocks research.
- Research gives new gear, new cards, and ship upgrades.
- Each mech gets individual upgrades.
- Each mech has equipment slots. Devices use slots (for example the escape device).
- **Black market:** The player buys new pilots and new mechs here.
- **Mission selection:** The player selects a planet and its apex monster. At the start, only easy planets are available.
- **Quarantine:** At the return, all mutations are removed. Mutations never enter the ship.

### 3.2 Expedition (one run)

- The squad (3 pilots in mechs) lands on a large random hex map with fog of war.
- The game is always turn-based, from landing to extraction. There is no separate battle screen.
- The apex monster roams the map. Knowledge of its location is valuable (tracks, signs, sensors).
- The map has other threats, resources, and points of interest.
- The squad can split up. This explores faster, but it is more dangerous. Other units can join a fight as reinforcements.
- After the kill, the squad must return to the landing point to extract.

**Run rewards (roguelike, lost at the end of the run):**
- Random extra cards.
- Perks, for example: less speed, but more action points per turn.
- One-use items, for example traps.

**Permanent rewards (taken to the ship):**
- Materials: minerals from the environment, bio material from monsters, parts of the apex.

### 3.3 Turns and actions

- Each entity has its own turn. The **speed** stat sets the turn order.
- Each unit has **action points (AP)** in each turn.
- **Basic actions** are always available and cost AP: move, mine, climb, flank, basic attack.
- **Cards** are extra actions and cost AP. Each unit has its own deck. The mech class and the gear set the cards.
- Attacks have a **hit chance**. Cover, distance, height, and flanking change it.
- All random values use a seed. A session with the same seed and the same actions gives the same result.

### 3.4 Mutation

- Kills and other actions on the planet increase the mutation of a unit.
- Mutation also increases with time on the planet.
- At each mutation level, the player selects **1 of 3** random bonuses. This is the leveling system of the run.
- If the mutation of a unit is too high, the pilot mutates completely. The pilot is lost and becomes an enemy on the map.
- At the return to the ship, all mutations are removed.

## 4. Fail states and death

- **Permanent death:** A dead pilot is lost.
- **Escape device:** A unit can use it to escape a very bad situation. It uses one equipment slot.
- **Squad lost:** If all units die (or mutate completely), the expedition fails. The player loses the mechs and all materials of this expedition.

## 5. MVP order

1. **MVP 1 – Tactical core:** One small hex map. 3 units against 3 enemies. Speed order, AP, basic actions, cards, hit chance. Text mode only.
2. **MVP 2 – Expedition:** Large map with fog of war, resources, threats, one roaming apex monster, mutation, extraction.
3. **MVP 3 – Ship:** Materials, analysis, research, mech upgrades, black market, mission selection.
4. **MVP 4 – Graphics:** Pixel-art render mode for human players. Assets from internal code modules.

## 6. Requirements from the harness

- The full game state must be available as text and JSON. Agents must see everything that a human can see.
- Each action is one line on stdin. The game answers with the new state on stdout.
- The game advances only on an action, never in real time.
- Logic and rendering are separate. The text mode and the render mode use the same game state.
- Measurable results for each session: win or loss, turns used, damage taken, mutation level, materials collected.

## 7. Open points

- Names of the alien species, factions, and mech classes.
