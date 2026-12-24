<!-- player 2 | seed 194672465 | ok true | agent turns 46 | 109 s -->
## Result

- Rounds played: 11. I stopped at about 70 of 80 tool calls. The run did not end.
- Kills: 2. Blightling d (round 5, Cog, jab) and Blightling c (round 9, Brask, basic attack).
- Squad losses: none. All 3 units were alive at round 11.
- The Brassback was not engaged. No extract was made.
- Game errors: only rejected inputs that I entered on purpose. The game did not crash.

## What I tried

- Ada: `go` toward a wreck, `mine` a rock, `go` with a salvage chained after it, salvaged a harpoon wreck, `play aim`, `play harpoon`, `attack` at range 4, `move` next to a dormant enemy, `mutate hide`, `end_turn`.
- Brask: `go` long routes, `play aim`, `play jab`, `attack`, `mutate plates`, `mutate eye`, `end_turn` with cards in hand.
- Cog: `salvage` plus `play harpoon 7` in one batch, `play aim` plus `attack 7`, `play jab 7`, `mutate regrow`, `mutate hide`.
- Illegal inputs: `extract` off the landing zone, `move` into rock, `go` onto an occupied hex, `salvage` for a unit not on a wreck.
- Turn order: checked the enemy moves between squad turns and the hand discard at end of turn.

## What worked

- The `[wakes ...]` warning on a move gave a clear risk signal before I moved into range.
- The hit chance line showed each modifier (cover, flank, distance, aim). I could check the math.
- `go` walked units over several steps and stopped at the right point.
- Harpoon from a wreck reached range 3 and ignored the enemy cover rules as described.
- Regrowth healed Cog by +1 each turn, as the text says.
- A mutation kill gave +2 mutation, as the text says. The level 1 offer opened at the right time.

## Problems

1. **Wrong unit in an error text.** In round 2, the batch `go 1 -5; salvage` ran for Ada. Ada had 0 AP, so the turn passed to Cog. The error said: "'salvage' is not a legal action now: Cog at (-3, 4) is not on a wreck." The text is correct, but it names the wrong unit for the player's action. A note in the batch result would help.
2. **Pending mutation offers are unclear.** Brask reached level 2 and level 3 in the same round. The state showed one offer list, "claw, eye, heart", for both levels. After I chose `eye`, the message said "Brask also has the bonus of mutation level 3. Choose: hide, claw, regrow." The number of open choices is not shown. Ada's level 2 offer also stayed open for a full round.
3. **Harpoon text is unclear.** The card text says "only from a wreck". In round 9, Ada played a harpoon 2 hexes from the Blightling. No wreck was near. The text should say that "from a wreck" refers to where the card comes from.
4. **Salvage cost is hard to see.** Salvage discards the whole hand. In round 3, Ada's hand held aim and jab. Both were lost. Two harpoons were then discarded unused at end of turn, because no enemy was within 3 hexes.
5. **Enemy climb rule conflicts.** The THREATS line says an enemy moves "never a climb". In round 2, Blightling d moved and then "climbs onto the ridge at (-5, 8)". The planning text and the actual move do not match.
6. **Extract is always listed on L.** Any squad unit on L can extract at any time. A player can end a run with RETREAT by mistake. A warning on the first extract option would help.
7. **Minerals have no use.** Mining gave 1 mineral in round 1. The state says minerals "not used in this fight". Nothing else used them in my run.
8. **Blight speed.** Kills add +2 mutation to the killer. Brask reached mutation 10 at blight 8 (round 11). At blight 12, each unit loses 1 HP per turn. A unit with 2 kills reaches that point early. The BLIGHT WARNING did not appear yet, so I could not test it.

## Balance

- **Too strong:** Harpoon (4 damage, range 3, ignores carapace). It was my best attack in all rounds.
- **Too weak:** Jab (1 damage). In round 8, Brask's jab did 1 damage to a 12 HP Blightling.
- **Costly:** Aim costs 1 AP, and the attack after it needs 2 AP more. Often the 3 AP turn could not use it.
- **Discarded often:** Aim and jab were discarded at end of turn in 6 turns. With an awake enemy in sight, unused cards are lost.
- **Blightling damage:** 4 damage at 75% hit chance. Cog dropped from 10 to 6 HP in one hit. Enemy attacks hurt more than I expected at round 4.
- **Never used:** Scale Plates and Brass Claw were chosen only once each. I did not test the full mutation tree.

## Fun

- **Interesting:** The first contact in round 2. A Blightling woke near the wreck. Cog, Ada and Brask had to choose between salvage and defense in the same turn.
- **Interesting:** Round 5. Cog harpooned a Blightling from 2 hexes, then jabbed it for the kill. The mutation offer followed right away.
- **Interesting:** Round 8. The dormant Blightling c woke when Ada moved near it. The squad then fought it over 2 rounds with harpoon, attack and jab.
- **Boring:** Long walks with `go` over 6 to 9 hexes. Several rounds had no contact at all. The squad spent 3 AP each turn walking.
- **Boring:** The Brassback sign changed only a little for several rounds. Then it moved to 4-6 hexes from Brask in round 9. I could not tell whether it was hunting or roaming.