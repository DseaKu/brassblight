<!-- player 3 | seed 361167623 | ok true | agent turns 38 | 85 s -->
## Result

- Expedition 1 on Rustmoor, still running when I stopped. Rounds played: 10. Actions done: about 55 tool calls, including ship setup, moves, attacks, salvage, mines and mutations.
- Kills: 2 Blightlings (Blightling f in round 7, Blightling a in round 7). Brassback not engaged.
- Errors: no crash. Several rejected inputs gave clear messages.
- Stopped at the call budget. The squad was not extracted, so no VICTORY or RETREAT.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch` (worked in one call).
- Move and `go` to a wreck, salvage, and `mine` of rocks.
- `end_turn` with cards in hand, and `end_turn` with AP left.
- Illegal inputs: `move 9 9` (off map), `repair` at full HP. Both rejected with clear text.
- Attacks: `attack`, `play jab`, `play harpoon`, `play aim` + `attack`, `flank` + `attack`.
- Batches: `attack 9; play jab 9` and `mine -4 5; mine -5 6; end_turn`.
- Mutation offers: Cog and Brask chose bonuses (`mutate eye`, `mutate hide`, `mutate plates`). Ada chose `mutate regrow`.
- Healing: `play patch 1`, then `repair` on the same unit in one turn.

## What worked

- Batching worked well. Batches stopped on real events (a new enemy in sight, a death, a mutation level).
- `go` gave clear stop reasons ("out of AP", "enemy now in sight", "reached").
- Threat lines were useful. Example: round 4, "Blightling f will attack Ada: 90% to hit (base 75, height +15)". The height bonus was clear.
- Flank worked. Round 6, Cog: "flank +10" raised the hit chance and the kill followed.
- Aim plus attack was strong. Round 5, Brask: "play aim; attack 4" gave 95% and a hit.
- Shuffle of the discard pile worked. Round 6, Cog: "shuffles 5 discarded cards into a new draw pile".
- Mutation bonus `hide` (+4 max HP and +4 HP at once) saved Brask at 2 HP in round 7.

## Problems

1. **Apex sign and sight do not match.** Round 9, after Cog's end turn: "APEX SIGN: the Brassback is to the NW of Brask [2], 1-3 hexes away", but the line says "in sight: 0". The apex was close and hidden. The state did not say why it was not in sight.
2. **Repair allowed with the apex close.** Round 9, Brask: `repair` was legal while the Brassback was 1-3 hexes away. The rule says "no awake enemy in sight within 6 hexes". Because the apex was not in sight, the rule let the repair run. This may be intended, but it is not clear to the player.
3. **Hunting apex does not approach.** Round 8 to 9: "APEX hunting" for two rounds. The Brassback moved only 1 hex per round, and it did not go toward Brask, who was 3 hexes away. The threat line said "walks toward the nearest squad unit" but it did not happen. Its speed is 4, so this is either a bug or unclear pacing.
4. **Card costs in the action text are unclear.** `play harpoon 4` costs 1 AP. The text "an attack costs 2" in the hand note is correct for `attack`, but a new player may not know which cards cost 1 AP. The hand note helps only after a card is in hand.
5. **Discarded cards from `end_turn`.** Round 4, Ada: `attack 9` missed, and then "discards the unplayed hand: patch, patch". Patch cards were dead, because no squad unit was hurt. The state did not warn about this before the end. The hand note says only "patch needs this unit or an adjacent squad unit with less than max HP" when the card is still in hand.
6. **Aim shown with no target.** Cog round 4 and 6: `play aim` was listed as legal with "[no target in range now: aim ends with this turn]". Playing it wastes the card. The list should hide it or block it.
7. **Salvage discards the whole hand.** Round 2 and round 3: "salvage ... discard the hand (brace, jab)". The rule is in the action text, but the cost is high. A player may not expect the loss before the click.
8. **Turn order text is long.** The "Turn order" line with "acted" and "still to act" is hard to read in fights with 9 units.
9. **Enemy counts.** "7 remain" then "5 remain" after 2 kills is correct. The "in sight" count sometimes disagreed with the map, as in item 1.

## Balance

- **Blightlings hit hard on ridges.** Blightling f on a ridge at height +15 hit Ada at 90% three times in a row (rounds 4 to 6). Ada hit back at 60%. The ridge advantage is large and feels unfair.
- **Enemy first strikes.** Dormant Blightlings woke fast. Brask alone at the front took 4 damage in round 5, then 4 more in round 6 and 4 more in round 7. The squad was split too far apart.
- **Lens and aim are strong.** Cog's `eye` bonus (+10) and aim (+20) made the hits reliable.
- **Patch and repair.** Patch (1 AP, +4 HP) and repair (2 AP, +4 HP) are both useful. Sabeth's repair (+6) was not tested.
- **Never used:** `play jab` on a 2 HP enemy with more AP (worked, but low value), `climb` for Ada and Brask (listed but not used), and the upgrades `plating`, `lens`, `piston`, `piercer` (I did not buy them; only plating was on Ada).
- **Blight rate.** Blight rose 1 per round (0 to 5 by round 10). It is slow, but two kills add 2 each, so the rate is easy to read.

## Fun

- **Interesting:** the flank and focus-fire turn in round 6 and 7. Two units hit Blightling f, and the kill gave a mutation level.
- **Interesting:** the hide mutation at 2 HP. It changed the state of a near-dead unit in one move.
- **Interesting:** the Brassback arrived near Brask while the squad was split. It created real pressure.
- **Boring:** rounds 1 to 3 had no contact. Each unit walked and mined. Little choice was needed.
- **Boring:** the cards in hand often went to waste at end of turn (patch, jab, brace, aim). The hand is hard to use with few enemies in reach.
- **Unclear fight:** many rounds passed with enemies "out of sight" and the apex "hunting" but not visible. The player cannot plan well.