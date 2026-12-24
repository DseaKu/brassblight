<!-- player 4 | seed 223911285 | ok true | agent turns 37 | 87 s -->
## Result

- Expedition 1 ended in RETREAT in round 7. Ada and Brask extracted. Cog was destroyed. The Brassback was alive (26 HP max, 25 HP at the end).
- Expedition 2 started and is still open. It stopped at round 4 because I ran low on tool calls. Ada, Brask and Tilda are on the map. No enemy has come into sight yet.
- Actions done: about 55 tool calls. Ship actions: analyse minerals, analyse bio, research plating, research lens, fit plating, fit lens, launch. Expedition actions: go, move, salvage (2 wrecks), play brace, play aim, play jab, play harpoon, attack, flank was not used, extract (Ada and Brask), end_turn.
- Errors: none caused by the game. All rejected inputs gave clear messages.

## What I tried

- Ship: analyse and research in one batch. Tried `fit lens 2` before its research. It was rejected, as expected.
- Ada: `go` to a wreck, salvage, harpoon twice at the Brassback (both missed), move away, extract at L.
- Cog: `play aim` with no enemy in sight (rejected). `attack` on a Blightling. `play aim` then `attack`. Salvage on a wreck near a dormant Blightling.
- Brask: `play brace`, `play jab` on the Brassback after a `move`, and `flank` in the legal list. Tried `play brace` with no brace card (rejected). Used Brask as a bait for the Brassback.
- Illegal inputs: `move 99 99` (off map), `move 2 2` (not adjacent), `repair` at full HP. All rejected with a clear reason.
- Turn order: several `end_turn` calls in one batch with three units.

## What worked

- The batch rule works. A rejected action stops the batch and lists the legal actions.
- The threat lines were accurate. The Brassback target choice matched the printed threat, for example "will attack Brask [2]: 75%".
- Hit chances matched the printed modifiers (flank +10, cover -25, brace -20, aim +20).
- Salvage gave the 2 cards and +2 minerals, as the text says.
- Extract at L worked the same turn when a unit had AP left.
- The ship recruit path worked: Cog died, Tilda took the place with a basic mech.

## Problems

1. **Salvage discards the whole hand.** Ada lost `aim, jab` and Cog lost `aim, aim` when they salvaged. The action text says "discard the hand", but it does not warn before the action. The warning should show in the actions list.
2. **Discard at end of turn.** The HAND NOTE appears, but Cog still lost `patch, patch` and `jab, brace` at end of turn. The note is clear, but there is no way to keep a card unless you play it.
3. **Apex sign and hidden Brassback.** In round 3 the APEX SIGN said "the Brassback is to the SW of Ada, 1-3 hexes away". The Brassback was not shown on the map or in the enemy list until it moved. The sign is correct but confusing when the unit is next to you.
4. **Hunting started by a wreck walk.** Ada walked to wreck (-5,2) in round 2. The event said "the Brassback starts hunting" while Ada was at distance 1-3. The rule says a squad unit within 4 hexes starts the hunt. The text does not say which unit or which distance caused it. It also ended Ada's batch early.
5. **Draw pile reshuffle.** Cog's draw pile went to 0 with 8 cards in discard. The reshuffle came at the next draw, not at the end of the turn. The state line does not say a reshuffle will happen.
6. **Blightling wake range.** Moving Cog to (5,1) woke Blightling d at distance 4. The `[wakes Blightling d]` tag was shown in the legal list. This worked well.
7. **Event log order.** In the RETREAT output, the ship events show `[round 0]` after `[round 7]`. This is confusing in the log.
8. **Brassback roaming.** In expedition 2, the squad stood still for 3 rounds. The APEX SIGN moved from 10-12 to 7-9 and back. There is no hint on how to find it.
9. **Ada's extract line.** The extract text says "RETREAT (not a win) if the run ended now". This is helpful but long. It appears in every legal list.

## Balance

- **Brassback too strong at this stage.** It has 26 HP. Its carapace takes 2 damage from a normal attack, so `attack` did 1 damage. It hits for 6 at 75%. Two hits from it defeat a 13 HP unit.
- **Harpoon too weak for the cost.** It ignores the carapace and does 4 damage. It costs 1 AP. Two misses at 50% in round 4 wasted the turn of Ada.
- **Blightling too strong for a 3-unit squad.** A Blightling (12 HP, 4 damage, speed 3-6) hit Cog 3 times in a row. Cog had 10 HP and no healing in the fight.
- **Repair not used.** I did not test `repair` in a legal state. It was only checked at full HP.
- **Aim.** `aim` (+20) was useful. It gave a 95% hit in round 6. It costs 1 AP and needs 2 AP left, so the attack has to come after it.
- **Brace.** Brace (-20) worked. Brask used it as bait, but the Brassback still chose the unit with the higher chance, which is correct.
- **Never used:** piston and piercer (no bio or apex parts were found). The ship had 0 bio left after analysis.
- **Materials.** RETREAT carried 4 minerals home. Salvage gave +2 each. Mine was not used.

## Fun

- **Interesting:** the Brassback chose its target by hit chance. The threat line showed it before I acted. This made the bait choice clear.
- **Interesting:** the salvage choice. The new cards (harpoon, patch) gave new options, but the lost hand made the choice hard.
- **Interesting:** extract under fire. Ada and Brask left the planet with 1 AP left. This was a good escape.
- **Not fun:** the squad waits in the landing zone with `end_turn`. The Brassback sign moves but nothing happens for several rounds.
- **Not fun:** the first fight. Cog took 4 hits from two Blightlings and died in round 7 with no healing. I could not heal in time because the enemies were in sight.
- **Not fun:** the ship text repeats the full stock line each time. This is long for a simple check.