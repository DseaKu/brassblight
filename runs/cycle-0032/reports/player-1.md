<!-- player 1 | seed 52296120 | ok true | agent turns 52 | 137 s -->
## Result

- Expeditions: 2. Expedition 1 ended in RETREAT in round 10. Expedition 2 was still open when I stopped at the tool limit (round 8).
- Actions: about 75 actions in total, including ship actions, moves, attacks, cards, mutations and extractions.
- Errors: 4 rejected inputs. All gave clear reasons. No crash or stuck state.
- Tool calls: about 78 of 80 used.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`. Then `analyse bio; research lens; fit lens 1`.
- Ship: `fit plating 1` a second time, to test a duplicate upgrade. It was rejected.
- Expedition 1: `go` to wrecks, `mine` a rock, `play brace`, `play aim` with no enemy (rejected), `play aim; attack 10` on the apex, and `end_turn` with AP left.
- Expedition 1: `flank`, `play jab` on the apex, and a retreat across 3 hexes followed by `extract` on a landing-zone hex.
- Expedition 1: `mutate hide` when the mutation offer opened.
- Expedition 2: `climb` onto a ridge, `attack` and `play jab` on a Blightling, `end_turn` on a landing-zone hex with 0 AP, `move 9 9` (off the map, rejected).
- Expedition 2: `mutate claw`, then `attack 10` on the apex.

## What worked

- Batch actions ran in order. They stopped at the right events, such as a new enemy in sight, a unit death, or a rejected action.
- `flank` added +10 to hit. The hit preview showed this clearly.
- `extract` in the same batch after 3 moves worked. Ada left at 1 HP and the run ended as RETREAT with the materials.
- Hit previews showed each modifier, for example `height +15`, `cover -25`, `brace -20`.
- Card reshuffle worked. The log said "shuffles 6 discarded cards into a new draw pile".
- Mutation offers and the kill bonus appeared in the state and in the events.
- The ship recruit rule worked. The lost pilots were replaced by new recruits with the start mechs.

## Problems

1. **Unclear attack text on the apex.** Ada's preview said `carapace -1, mutation ignores 1`. Her bonus list said `none` at that time (expedition 2, round 6). The text does not say where the ignore comes from. After `mutate claw`, the text still said `mutation ignores 1`. Claw only gives +1 damage.
2. **Jab text is unclear.** The preview says `carapace -0, minimum 1 damage`. It does not say that jab ignores carapace. The result was 1 damage on the apex in every jab I made.
3. **No text for the apex threat on the same turn.** The THREATS line said the apex "will move to (-1,-5), then attack". It did not say that the apex can climb ridges. It then climbed a ridge at `(-2,-5)` and gained `height +15`.
4. **Card state before draw looks empty.** After round 5 a unit showed `draw pile 0, discard 6`. The shuffle happened only at the next draw. The state does not say that a shuffle comes next.
5. **Mutation rise is not explained.** Ada gained mutation from hits she took and from attacks. The rule text says only "blight + 2 per own kill". The source of the other mutation points is not shown.
6. **Batch error text.** After a rejected action, the output repeats the whole ship list. This makes the result long.
7. **`go` and dead units.** A `go` for a unit that already had 0 AP in the same batch ran for the next unit. The rules say this. It is still easy to miss.
8. **Apex hit numbers.** The apex has `carapace 2`. A strider with 3 damage does 1 damage per hit. The result is about 26 hits to kill the apex. The state does not warn that the squad cannot win this way.

## Balance

- **Brassback (Rustmoor) is far too strong for the start squad.** It hit for 6 at 90% in many turns. It killed Cog in round 6 and Brask in round 7 of expedition 1.
- **Brassback carapace makes the squad damage weak.** Strider and bulwark hits did 1 damage. Lens and flank did not change this. The piercer upgrade (needs apex analysis) is needed to matter.
- **Blightlings are weak but useful.** A Blightling took 3 to 4 hits to kill. It hit for 4 with 75–85% chance.
- **Plating and Thick Hide helped.** Thick Hide gave +4 HP at once. This kept Ada alive one extra turn.
- **Pilot upgrades were not tested.** I did not hire Agna, Corvin or Sabeth.
- **Never used:** `repair`, `harpoon`, `play patch`, `research piston`, `research piercer`, `buy ripper`, `buy rampart`, `select fumefen`.

## Fun

- **Boring:** Most turns were "attack the apex for 1 damage". The apex is 20+ HP with carapace 2, so the fights feel slow.
- **Boring:** Round 1–3 of expedition 1 were mostly moving toward wrecks and the apex. Nothing happened until the apex noticed the squad.
- **Interesting:** The apex hunts at a fixed speed. Planning a "flank with a second unit" move was a real choice.
- **Interesting:** The mutation offer (Thick Hide, Brass Claw) gave a real choice mid-fight.
- **Interesting:** The retreat move (3 moves to the landing zone and `extract` at 1 HP) saved the one unit and gave a result.
- **Frustrating:** Units with 1 AP left could not do anything useful. The cards cost 2 AP for aim and attack.