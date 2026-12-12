# Next step: Expedition slice 3: readable signs, a short fight pace, a mutation counter and a legible hand

## Why
- Cycle 18 played slice 2. No session ended: 0 Victory, 0 Defeat, 0 Retreat, and one `extract` call (p3's was a rejected test on a non-landing hex). The sessions stopped at round 6–8 after 30–39 actions. All four players killed only 1–2 of the 3 required Blightlings (1, 1, 1, 2). No run has reached a win, a loss or an extraction. So there is still no data on the end of an expedition.
- The slice 2 changes work. The log confirms them (p1):
  - `go` stops on AP, walks 3 hexes and respects ridges: "go does not climb".
  - Hands are kept when no enemy is in sight ("Ada keeps the unplayed hand (no enemy in sight)").
  - There was one `go` per unit turn instead of three `move`s. Moves fell from about 22 per session to 0–5. The walking problem is solved.
  - The fog-leak fix and the readable map work, and nobody complained about them again.
  - p3: "Fog and SIGNS made the map feel empty and tense." p4: "climb a ridge for vision … changed which signs appeared."
- What blocks a finished game now is fight pace, not walking. One 12-HP Blightling took 7–8 attacks in p1 and p3 (3 units, 2 AP each, 50–85% to hit, 3 damage). A win needs 3 kills, which is about 20+ attacks and more than 12 rounds. Each round costs about 6 tool calls, so the 50-call budget ends at round 7–8, before the second kill.
  - The engine tells players only about the kill count. Nothing in the game says how long the fight "should" take.
  - The design asks for a growing squad and a mutation clock (pillars 2 and 3, §3.4: "Mutation also increases with time on the planet"). Neither exists, and time on the planet has no cost. Slice 3 adds a visible, simple clock and speeds up the pace a little, in one step.
- **Real problem, confirmed by two logs and the code: the SIGNS line is confusing.**
  - p1 and p4 report duplicate lines: `Ada [1] senses movement to the NW, 7-9 hexes away` two or three times in one state.
  - The cause is `Game::signs` (`game/core/src/game.rs:1394`): one sign per hidden enemy, with no merging. Two or three enemies in one direction and band print the same text. The players read it as a bug.
  - The builder's own measurement shows another weakness: `SENSE_RANGE = 9` gives a sign in 20 of 20 seeds at round 1, because enemies start 8–10 hexes out (min 8, median 8, max 10). So the sign carries little information at the start.
  - The sign should become an information source that changes while scouting, not a constant.
- **Cards at the end of a turn are the main complaint of this cycle** (p1, p2, p3, p4, all four). The discard rule is the original design and it is not a bug. The pain comes from three concrete problems, not from the rule itself:
  1. Ada's deck has 2 of 6 `jab` cards, which only work on an adjacent target. Her range is 4 and her role is to stay away, so those cards are "dead" (p4: "jab three times in rounds 5, 6, 7"). Cog has 2 `brace`, Brask has 3 `brace`; brace matters only when an enemy can attack.
  2. `go` stops when an enemy comes into sight with 1 AP left. Then the unit cannot attack (2 AP), and the next `end_turn` discards `aim`/`brace`. p4 called this "mid-move sighting wastes cards and AP". The state never warns that 1 AP cannot pay for an attack.
  3. The header `draw 2, discard 2` is ambiguous (p2, p4). It is the active unit's pile sizes, but it reads as "cards still to draw this turn".
  - Deck contents and hit chances are balance. They stay out of scope. The three problems can be solved by information and one small rule: keep cards that cannot be played this turn anyway (see tasks).
- Unconfirmed, so not acted on: "hit rates at range too low" (p1, p2, p4 say range 4 is 20–55%; p3 says the fight "felt fair"). "Aim too strong" (p4) against "aim often wasted" (p3). Retune after games finish. "Minerals have no use" (p4) stays a counter until the Ship layer. "`go` path unclear" (p4): the path is deterministic; the new "go" result text will list the final hex, which is enough.
- Checked and not a bug: the 55% THREATS line after brace (p1 log: "55% to hit (base 75, brace -20)"). p2's doubt about brace in THREATS is unsupported by the log. Round-1 "stale" signs (p2) are the nearest-unit attribution; it is consistent, and the merge in task 1 makes it easier to read.

## Tasks
1. **Signs: merge duplicates, shrink the range, report counts** (`game/core/src/game.rs` `signs`/`signs_text`, `game/core/src/vision.rs`):
   - Change `SENSE_RANGE` from 9 to 6. The bands become `1-3` and `4-6`. Update `vision::distance_band` and its tests. A sign appears only after the squad has scouted about 2 hexes toward an enemy, since enemies start 8–10 hexes out.
   - Merge signs with the same unit, direction and band into one: `Ada [1] senses movement to the NW, 4-6 hexes away (2 hidden)`. The `(N hidden)` suffix appears only for N ≥ 2. For N = 1 the text is as before. `Sign` gets a `count: u32` field (≥ 1). It is public in the JSON (`signs: [{unit, direction, band, count}]`).
   - Sort order stays: unit id, band, direction. The text must not give a position, an id or dormant/hunting status.
   - Update the SENSING rules line and the MCP instruction text (6 hexes, two bands, the `(N hidden)` suffix).
   - Update the render crate: the `Signs:` panel line reads `count` (shows `x2`). It must not fail if `count` is missing (old JSON is not needed, but keep `#[serde(default)]` so the render tests with old JSON still compile).
2. **A simple mutation counter, visible and deterministic** (`game/core/src/game.rs`, `game/core/src/lib.rs` if needed, the JSON snapshot, the text header):
   - Add a squad-wide `mutation: u32` (named "Blight") that rises by 1 at the start of each new round after round 3. The rise happens in the same place where the round counter increments. It is not random.
   - Add `MUTATION_PER_ROUND_AFTER = 3` and `MUTATION_LIMIT = 12` as constants. Show it in the header line as `BLIGHT 2/12 (rises by 1 each round from round 4)` and in the JSON as `blight: {level, limit}`. Show it in the rules text.
   - At `blight >= 12`: no unit mutates yet (that is a later slice). The squad is "overrun by the blight": each squad unit loses 1 HP at the start of each of its turns while the level is at the limit. Log a line: `The blight burns Ada: -1 HP.` Death by blight uses the normal death and defeat code.
   - The effect is deliberately mild. The point is a visible clock and a reason to extract. Extract still works as before. Do not add bonuses, levels, or the choice of 1 of 3 (later slice).
   - Round 12 is the limit with the formula above (round 4 → 1, round 15 → 12). Players with the 50-call budget will see the counter at 2–5, which tests that it is readable. Do not tune the numbers for the budget.
3. **Kill target is shown with the pace** (`game.rs`, text header): no change of the goal (3 kills). Add the kills left to the header as `KILLS 1/3`. Check what the header already prints and do not duplicate it. If the line already exists, say so in the final answer and skip.
4. **Warn instead of silently wasting cards and AP** (`game.rs`: the actions text, `end_turn`, the end-of-turn event):
   - In the LEGAL ACTIONS text, when the active unit has cards in hand and an enemy is in sight, add one line `HAND NOTE: at end of turn these cards would be discarded: aim, jab (jab needs an adjacent enemy)`. It lists only cards that would be lost. When no enemy is in sight it prints nothing (cards are kept).
   - When the active unit has AP left but not enough for any attack (AP < `ATTACK_AP` = 2) and an enemy is in sight, add: `NOTE: 1 AP left; an attack costs 2. Cards that cost 1 AP: jab, aim.` Print only costs that are true in the code. Check the real costs in `cards.rs` and `game.rs`; do not invent them.
   - Change the header `draw X, discard Y` to `piles: draw X, discard Y` and say in the rules text: "draw/discard = size of the active unit's piles. Hands are topped up to 2 at the start of the unit's turn."
   - Keep cards that cannot be played any more this turn when the unit did not move into view: at the end of a unit's turn with an enemy in sight, a card is kept (not discarded) if the unit has fewer than 2 AP left AND the enemy was not in sight at the start of the unit's turn. This covers the case "go stopped when the enemy came into sight". All other discards happen as before. The kept hand is still limited to `HAND_SIZE`. Write one sentence for this in the rules text and the end-of-turn event: `Ada keeps the unplayed hand (an enemy came into sight during the turn).`
   - Track "enemy in sight at the start of the turn" in the game state (a bool on the active unit set at turn start). It must be part of the replay state and not break replay determinism.
5. **Faster fights without touching hit chance or damage: the squad gets a shared "focus" effect** — NO. Instead, this step does not change fights. Fight pace is addressed only by the information changes above and by tasks 6 and 7. Do not change HP, damage, hit chance, AP, deck content, flank, ridge or range.
6. **One `go` for the whole squad is not added.** Instead, add `go` to the first line of the `actions` output so players do not need to search for it: `ALSO ALWAYS AVAILABLE: go q r (walk up to your AP toward a known hex), extract (on L)`. Check the current LEGAL ACTIONS header and extend it; do not repeat it if it is already there.
7. **Auto end of a useless turn is out of scope**, but add one line to the end-of-turn event when the unit ends its turn with unused AP and cards in hand: `Ada ends the turn (2 AP unused, lost).` This text exists; just keep it. No change.
8. **Render crate** (`game/render`): it must compile and run with the new JSON (`signs[].count`, `blight`). Show `Blight 2/12` in the side panel in the same line style as minerals. Add no sprites. Run one single-command screenshot smoke test only if render code changed, and Read the PNG.
9. **Docs:** only the in-game rules text, the MCP instruction text and `game/render/README.md`. Do not edit `docs/DESIGN.md`. Keep every new fixed text free of the words "Blightling a" followed by a letter (many fog tests assert it). Word new texts around it.

## Acceptance criteria
- The gate passes: `cargo build --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`. Do not run `cargo fmt`.
- Unit tests the builder must add (core):
  - Signs:
    - `SENSE_RANGE` is 6 and there is no sign for a hidden enemy at distance 7.
    - Two hidden enemies in the same direction and band merge into one sign with `count == 2`. The text ends with `(2 hidden)`. One enemy has no suffix.
    - Two enemies in different directions stay two signs, in the sorted order.
    - The JSON sign has `unit`, `direction`, `band`, `count` and no position or id. The six-sector test from slice 2 still passes with the two bands.
  - Blight:
    - The level is 0 in rounds 1–3, 1 in round 4, and rises by 1 per round to 12. It never goes above 12.
    - The header text and the JSON show `level` and `limit`.
    - At the limit, each squad unit loses 1 HP at the start of its turn. A unit with 1 HP dies, and the normal defeat check runs when all three are dead. Below the limit, no HP is lost.
    - Replay with the same actions gives the same blight level and HP.
  - Hand notes:
    - With an enemy in sight, the HAND NOTE lists exactly the cards in hand. With no enemy in sight there is no HAND NOTE.
    - A unit with 1 AP left and an enemy in sight gets the NOTE line. A unit with 2 AP gets none.
    - A `go` that stops because an enemy came into sight, ending with fewer than 2 AP: the end of turn keeps the hand (event text as above).
    - An enemy in sight at the turn start and a hand unplayed: the old discard still happens.
    - The hand never exceeds `HAND_SIZE` after the next draw.
  - Header: `piles: draw X, discard Y` is in the first line. Update the old tests that look for `draw X`.
- Headless MCP: tool names `observe`, `actions`, `act`, `log` unchanged. `observe` shows the BLIGHT line and a merged SIGNS line. The scripted session from slice 2 (`go` out and back, then `extract`) still passes.
- Render: the panel test shows `Blight` and the `x2` count.
- Measured numbers to report (core test API, seeds 1..20, no new agent session):
  1. In how many seeds a sign is present at round 1 from the landing zone, with all three units standing at their start hexes. (Expected: few or none; the step is good only if this is below 20/20.)
  2. For seeds where there is no sign at round 1, the number of rounds a unit needs to produce the first sign if it walks 3 hexes per round straight away from (0,0) in each of the six directions (report min, median, max).
  3. With a script that follows the sign direction with `go`, in how many seeds the first enemy wakes within 6 rounds. Describe the script.
  4. The blight level at round 8 (the usual end of a 50-call session) and the round where it reaches 12.

## Out of scope
- Any change to hit chance, damage, HP, AP, deck contents, card effects, flank, ridge bonus or range. The aim, jab and range 4 questions wait until games finish.
- Real mutation: levels, the choice of 1 of 3, a unit becoming an enemy, bonuses from the blight.
- The apex monster, resources other than minerals, points of interest, traps and other threats.
- A use for minerals, extract confirmation, auto end of turn, a squad-wide `go`, a `discard` action, changing the win condition (3 kills).
- Changes to `docs/`, `harness/`, `tools/`, `harness.toml`, new sprites, sound, menus, save games.
