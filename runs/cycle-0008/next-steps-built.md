# Next step: Mine — a 1-AP basic action that breaks an adjacent rock into rubble

## Why
- **I found no engine bugs this cycle.** I checked every report claim against the four session logs, and the logs show the rules working as written:
  - p1 asks where the flank came from on Blightling a's 95% attack on Cog (p1 line 10). Cog attacked Blightling b in round 2 without moving (p1 line 13), so b at (0, 2) stood next to Cog. That gives `flank +20`, which is correct.
  - p4 says enemies ignore cover and flank. This is wrong. Enemy attacks show `cover -25, height +15` (p1 line 28), `flank +20` (p1 line 10) and `brace -20` (p1 line 36, p4 line 22).
  - p1 says Blightling a "did nothing with 1 HP left" in round 1. It had 8/8 HP at that point and moved twice (p1 line 1). It only dropped to 1 HP during Cog's turn (p1 line 6).
  - p4 says the reshuffle was "not visible". Nobody's draw pile ran out while their hand had room. Brask held `brace, brace` and drew nothing. The reshuffle is covered by `reshuffle_when_draw_pile_empty`.
  - Distance works: p1 lines 3, 11 and 29 show -10 and -20, and p4 line 2 shows -20. Out-of-reach and low-AP rejections are clear (p4 line 14).
- **The last 1 AP is wasted in almost every turn.** Attacks cost 2 AP and units have 3 AP. The only 1-AP choices are a move or a card.
  - 12 squad turns ended with `1 AP unused, lost` (p1: 3, p2: 1, p3: 5, p4: 3).
  - 7 more turns used the last AP on a filler card that did nothing (`AP left: 0` after `play brace` or `play aim`). Examples are p1 lines 17 and 32, p2 lines 23 and 39, p3 line 27, and p4 lines 4 and 15. In p4 line 15, Ada played Aim with 0 AP left, so it could never be used.
  - p3: "Half the squad's AP was often lost to end-of-turn with nothing to spend it on." p2 and p4 complain about dead brace cards.
- **MVP 1 is not complete.** Design §3.3 lists five basic actions: move, mine, climb, flank and basic attack. With distance done, all four hit-chance factors work. **Mine** and the **flank action** are still missing.
  - Mine is the clearer of the two. It is the source of "minerals from the environment" (§3.1) and "materials collected" (§6).
  - At 1 AP, mine gives the lost AP a real use. Turning the rock into rubble gives it a tactical point too: it opens a path and creates cover (scrub, -25).
- **Balance is context only.** All of these are not for this step:
  - p2 and p3 call Ada too strong and Brask weak.
  - All four players call the Blightlings weak.
  - p1 and p3 report wasted aims.

## Tasks
1. **Action** (`game.rs`):
   - Add `Action::Mine { at: Hex }` with the doc comment "Break an adjacent rock into rubble (scrub)".
   - Add `Action::MINE_AP = 1`.
   - `parse` accepts `mine <q> <r>` and `mine (q, r)`. If the coordinates are missing, it returns an error with help text: `Use 'mine <q> <r>' with the absolute coordinates of an adjacent rock, e.g. 'mine 1 -1'.`
   - `Display` gives `mine q r`.
   - Add `mine` to the list of valid verbs and to the example text of the unknown-action error.
2. **Legality** (`legal_actions_raw`):
   - **Only squad units can mine.** Enemies never get mine actions, so the AI and its legal list do not change.
   - Mine is legal when the unit has AP >= 1 and the hex is a map hex next to the unit with terrain `Rock`.
   - One action per adjacent rock, in `neighbors()` order.
   - New order of the list: moves, climbs, mines, attacks, card plays, `end_turn`. Update the doc comment.
3. **Rejection reasons** (`illegal_reason`):
   - These reasons are returned alone:
     - Off-map hex: `(q, r) is off the map`.
     - Enemy unit: `Blightling a cannot mine`.
   - All other failed checks are listed together:
     - Too little AP: `X has 0 AP, mining needs 1`.
     - Not adjacent: `(q, r) is not adjacent to X at (..) (distance d)`.
     - Not rock: `(q, r) is not rock (plain)`, with the terrain name.
4. **Effect** (`apply`):
   - The hex becomes `Terrain::Scrub`, the unit spends 1 AP, and the squad's mineral count goes up by 1.
   - Add a `minerals: u32` field on `Game`, starting at 0. It is squad-wide.
   - Event and result text: `Brask mines the rock at (2, -1): it breaks into rubble (scrub: passable, cover -25). Squad minerals: 1. AP left: 0.`
   - Mining uses no rng.
5. **Action list text:** describe the mine action as `Mine the rock at (2, -1): it becomes scrub (passable, cover -25 for a unit on it), +1 squad mineral. Arguments are absolute target coordinates.` `hit_chance` is `None`.
6. **Rules and state** (`render_text`, `snapshot`):
   - Add this to `RULES:`, built from the constants: `mine = 1 AP, squad only, turns an adjacent rock (#) into scrub (") and gives the squad 1 mineral`.
   - Add the text line `SQUAD MINERALS: N (collected by mining; no use in this fight yet)`.
   - Add `minerals` as a top-level field in the JSON snapshot.
   - Update the `hit_chance` doc and the `ActionInfo.hit_chance` doc ("None for moves, climbs, mines, …").
7. **Headless** (`game/headless/src/main.rs`):
   - The `actions` and `act` tool descriptions and the MCP `instructions` mention `mine <q> <r>`: 1 AP, adjacent rock, which becomes scrub, +1 mineral.
   - Do not rename any tool.

## Acceptance criteria
- `cargo build`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo test --workspace` pass.
- These tests pass without changes to their expected values:
  - `SEED_7_MAP`
  - `three_enemies_spawn_deterministically`
  - `deck_shuffle_deterministic`
  - `defeat_when_all_squad_dead`
  - all existing AI tests
- Existing tests may change only where this step changes text: the RULES line, the unknown-action help, and the action order when a rock is adjacent.
- **New core tests:**
  - `parse_mine`:
    - `mine 1 -1` and `mine (1, -1)` parse to `Mine { at: (1, -1) }`.
    - The round trip through `Display` works.
    - `ap_cost() == 1`.
    - `mine` alone is an error that contains `mine <q> <r>`.
  - `mine_rock`, on a cleared map with rock next to Ada:
    - `mine q r` is in `legal_actions_raw`, after the climbs and before the attacks.
    - After it: the hex is `Scrub`, Ada's AP went down by 1, `minerals == 1` in the snapshot, and the event text contains `breaks into rubble` and `Squad minerals: 1`.
    - `move q r` onto that hex is then legal.
    - An enemy attack on a unit on that hex shows `cover -25`.
  - `mine_rejections`. Each case gives the listed text:

    | Case | Rejection text |
    |---|---|
    | Not rock (plain) | `is not rock (plain)` |
    | Rock at distance 2 | `is not adjacent` |
    | 0 AP | `mining needs 1` |
    | Off the map | `is off the map`, alone |

  - `enemies_never_mine`:
    - An active Blightling next to rock has no `Mine` in `legal_actions_raw`.
    - The AI never returns `Mine`.
  - `render_shows_mine`:
    - `RULES:` contains `mine = 1 AP`.
    - The text contains `SQUAD MINERALS: 0` at the start of a game.
    - The snapshot has `"minerals": 0`.
  - **Determinism:** a fixed script that contains at least one `mine` gives identical events and snapshots on two runs with the same seed. Extend `replay_is_deterministic`, or add `replay_with_mine_is_deterministic` with a seed where a squad unit starts next to rock.
- **Headless:** existing tests pass. A test checks that the `act` tool description contains `mine`.

## Out of scope
- The `flank` basic action. Mining any terrain other than rock. A new terrain type or glyph (rubble is plain `Scrub`).
- Any use for minerals: spending, cards, upgrades, carrying them to a ship. Materials other than minerals.
- Enemy mining. AI changes, for example these:
  - using the spare enemy AP
  - avoiding Ada
  - targeting by hit chance
  - seeking cover or high ground
- Changes to any of these:
  - HP, damage, AP, speed, range
  - enemy count
  - card values, deck contents, `HAND_SIZE`
  - the cover, flank, height, distance, aim or brace values
  - the map generator or rock frequency
- Warnings for wasteful plays (aim with no attack left, end turn with unused AP). Showing deck contents.
- Line of sight.
- Changes to the harness crate, metrics, call limits, `harness.toml` or `tools/`. Renaming the MCP tools `observe`, `actions`, `act` or `log`.
- Anything from MVP 2 or later. Changes to `docs/DESIGN.md`.
