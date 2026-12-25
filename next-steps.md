# Next step: UI 3: animations for moves and attacks, a help screen, tips, and four clear texts

## Why
- **UI 2 is complete.** `runs/cycle-0042/build-attempt-1.md` says that build, clippy and all tests pass. UI 3 was the planned next step.
- **The player cannot see what happens.** Enemy turns run inside one action, and the window then shows only the new state. The player must read the log to know who moved and who was hit. This does not agree with UI goal 1 (XCOM from the top).
- **The window has no help and no tips.** A new human player gets no explanation of the radial menu, cover, flank, mutation or extraction.
- **The player reports show no crash and no rule bug.** Three sessions end in VICTORY and one in RETREAT (the logs agree). No balance change is necessary.
- **Confirmed text problems:**
  - Players 2 and 3 think that the carapace effect of a mutation level is missing from the offer. The event says `reaches mutation level 1 (...) (its hits now ignore 1 carapace point). Choose: ...`. It does not say that the level gives this, with any bonus.
  - Player 4: Brask starts the turn on the landing zone and uses the last AP (`attack 10; play brace; extract`). The turn ends, and `extract` does not run. The rule is correct, but no warning tells it before.
  - Player 1 reads `turns in N rounds` as a fixed countdown. Players had the same problem in cycle 41.
  - Cycle 41: `go` shows two step counts without a clear difference.

**The UI goals of the owner.** They apply to all UI steps:
1. The game feels like a regular XCOM game, but from the top.
2. The game is easy to control. The mouse alone is sufficient. There are few key bindings.
3. A click on a tile opens a radial menu with all available actions for this tile. The UI uses the radial menu a lot.
4. A log like in Baldur's Gate 3 opens and closes. The player can check there what happened.
5. The art style stays as it is. The style comes later.
6. The window is larger.

## Priority
Do the parts in the order A, B, E, C, D, F. The gate must pass at the end. If the step is too large, complete the parts in this order and report clearly which parts are open. Do not leave a part half done.

## Tasks

### A. A record of visible effects (`game/core`, new module `cue.rs`)
1. Add a list of cues to `Game`. Clear it at the start of each `act`. Fill it in the order of the effects, also during enemy turns and `go`. Use at least these kinds:
   - a step of a unit
   - an attack (attacker, target, hit or miss, damage)
   - a trap that snaps
   - a unit that leaves the map (death, extract, escape)
   - a pilot that turns
2. A cue tells only what the squad can see at that moment. A hex out of sight is `None`. An effect fully out of sight makes no cue. Use the same visibility rule as `log_step`.
3. Cues are only for display. They do not change rules, RNG use, events, `snapshot` or the text mode.

### B. Animations (`game/render`, new module `anim.rs`)
4. Make a timeline from the cues. It is a pure function of the cues and the elapsed time, so tests need no window.
5. Use only the existing sprites and simple shapes:
   - A step: the sprite slides to the next hex, about 0.12 s. A unit without a start hex or end hex appears or disappears.
   - An attack: a short line or lunge from the attacker to the target, then the damage number or `MISS` above the target, about 0.4 s. An attacker out of sight has no line.
   - A unit that dies or leaves stays on the map until its cue, then fades.
   - The HP bar of the target changes at its hit, not before.
6. One playback takes a maximum of 6 s. If it is longer, make all parts faster.
7. The camera rules do not change. A cue fully outside the window takes no time.
8. During a playback, a click, a right click or a key only finishes the playback. It does nothing else. Hide the threat lines and the rings during the playback. Draw them after it.
9. If the action ends the expedition, show the result view at once, as now.
10. Add the option `--anim SECONDS`, only with `--screenshot`. It draws the playback of the last action of the actions file at this time.

### C. Help screen (`game/render`, new module `help.rs`)
11. Add a button `Help` in the top bar, on the ship, in the market and in an expedition. `H` also opens it. `Esc`, a right click, the button `Close` or a click outside closes it and does nothing else.
12. The help is one centered box with short sections: goal, mouse control and radial menu, turns and AP, hit chance (cover, flank, distance, height), mutation and blight, extraction, ship loop (analyse, research, fit). Take all numbers from the core constants.

### D. Tips in the first expedition (`game/render`, new module `tips.rs`)
13. Show one tip at a time in a small box that hides no squad unit and no button. Each tip has the buttons `OK` and `No more tips`.
14. Show each tip a maximum of one time, only in the first expedition of the campaign:

| Trigger | Content |
|---|---|
| The first turn | Click a hex to see the actions. |
| The first enemy in sight | Cover and flank. |
| The first open mutation offer | Choose a bonus; 0 AP, in the turn of this unit. |
| The blight starts to rise | Mutation and turning. |
| The apex comes into sight | Carapace; a mutation level ignores 1 point. |
| The apex is dead | Go to the landing zone and extract. |

15. A tip does not block the map or the actions.

### E. Four clear texts (`game/core`; the window shows the same texts)
16. Level-up event: say that the level itself gives the carapace effect, with any bonus. Example: `(each mutation level, with any bonus: its hits now ignore 1 carapace point of the apex)`.
17. Add a warning to each action that uses the last AP and so ends a turn on a landing-zone hex: `[ends the turn: no extract in this turn]`. Show it only when the turn does not stay open (see `may_extract_at_zero_ap`). Include `move`, `go` if it has a description, attacks and cards. The radial menu shows the short reason `no extract after`.
18. Mutation time: replace `without kills or pods` with words that say that the number counts only the blight, and that each kill or pod makes it shorter. Use the same meaning in the BLIGHT WARNING or rules text where it is necessary.
19. `go` summary: make the two counts clear. Example: `Whole route: 4 steps, 3 done (straight distance 2).`

### F. README
20. Update `game/render/README.md`: animations, skip, help, tips and the option `--anim`.

## Acceptance criteria
- The gate passes:
  - `cargo build --workspace`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo test --workspace`
- Do not run `cargo fmt`.
- The tool names stay `observe`, `actions`, `act`, `log`.
- No rule and no game value changes. `slice11_measurements_rush_and_grow` and `slice15_measurements` pass with no change.
- Each render test needs less than 25 s.
- **Core tests to add:**
  - A move and a `go` give step cues in the correct order.
  - A hit and a miss give attack cues with the same damage as the event.
  - Enemy turns after `end_turn` give cues.
  - In several seeded games, no cue has a hex that the squad does not see at that moment.
  - The last-AP warning shows for a turn that starts on the landing zone with a living apex. It does not show when the turn stays open.
  - The new level-up, mutation-time and route texts.
- **Render tests to add** (no window):
  - The timeline gives the start position at time 0 and the end position at the end. It is never longer than 6 s.
  - A target that dies stays on the map until its cue.
  - A click or a key during a playback does not change `campaign.snapshot()` and finishes the playback.
  - Help opens and closes without a campaign change.
  - Each tip shows one time. No tip shows after `No more tips` or in expedition 2.
  - The help box, the tip box and the button `Help` stay in the window and overlap no button at 1280x720, 1920x1080 and 3024x1800, also at scale factor 2. All texts fit.
- **Screenshots** at 1920x1080 and 1280x720: help on the ship, help in an expedition, the first tip, and a playback in the middle of an enemy attack. Look at each one. Report what you see. Correct overlaps and cut text.

## Out of scope
- New sprites, sprite frames, particle art and sound.
- Saved games and saved tip settings.
- Changes to rules, values, AI, cards, enemies, research or market offers.
- Changes to the camera rules.
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`.

## Note for the lead agent
- The player agents use only the text mode. Their reports say nothing about the UI.
- After this step, decide if MVP 4 is complete. If it is, slice 24 (apex tracks) is the next candidate. It is postponed, not cancelled. Its text is in commit `759161c`, file `next-steps.md`.
- Open small point from cycle 42: a mech with a new model keeps the sprite of its place in the squad (except `rampart` and `ripper`). This needs art.
