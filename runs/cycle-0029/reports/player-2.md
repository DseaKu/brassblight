<!-- player 2 | seed 212347284 | ok true | agent turns 56 | 152 s -->
## Result

- Expedition 1 ended as **RETREAT** in round 13. Ada, Cog and Brask extracted. The Brassback was alive and never damaged.
- Two Blightlings were destroyed (ids 4 and 9). Kills: 2. Bio material: +2. Minerals: +4 (1 from mining, 2 from salvage, 1 from the expedition).
- Ship phase: analysed minerals, bio. Researched plating and lens. Fitted plating (Ada) and lens (Ada).
- Tool calls used: about 65 of 80. The session is not over.
- Rejected inputs: 5 (for example `move 5 5` off-range, `play aim` with no enemy in sight, `mine` on scrub, `mutate hide` with no offer, `go` into an occupied hex). Each rejection gave a clear reason.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Later `analyse bio; research lens; fit lens 1`.
- Movement: `move`, `go` to a far hex, `go` to a wreck, `salvage`, `mine` (rock and a second mine on scrub).
- Cards: `play aim` + `attack` (several times), `play jab`, `play brace`, `play patch` (on self), `play harpoon` not reached.
- Attacks: `attack <id>` at range 1 and at range 3 (Ada).
- Mutation: `mutate hide`, `claw`, `plates`, `regrow`, `heart` offers on Ada, Brask, Cog.
- Healing: `repair` at 1 HP and at 13/14 HP (1 HP gain).
- Turn flow: `end_turn; <next action>` batches, `extract` from L, and `extract` after a move onto L.
- Illegal inputs: wrong adjacency (`move -1 0` from distance 2), a second `mine` on the same hex.

## What worked

- `play aim` then `attack` gave 95% to hit at range 1 (round 3, round 4, round 5, round 6). The hit chance text shows each modifier.
- Range hit chance text: "distance -20" and "flank +10" are clear.
- Salvage gave 2 cards and +2 minerals at once. `play patch` on self cost 1 AP for +4 HP.
- `mutate hide` (+4 max HP and +4 HP) followed by `repair` saved Ada at 1 HP.
- Extraction worked as stated. Round 13: the run went to RETREAT when the last unit left, and the materials came home.
- The "[wakes Blightling c]" tag on a move gave a useful warning.
- The "go" action stopped when an enemy came into sight.

## Problems

1. **Hit-chance and hand notes are not enough to show the threat.** Ada at 13 HP stayed next to one Blightling. It took 4 damage in each of three turns (rounds 4, 5, 6: 13 → 9 → 5 → 1). I kept attacking with aim. Nothing in the state warned that the chain would drop Ada to 1 HP.
2. **Discards at end of turn.** Cards were discarded when an awake enemy was 6 hexes or less away. Examples: round 3 `brace, aim` discarded; round 9 `patch, jab` discarded with 3 AP already used. The hand note text warns, but there is no way to keep the card for the next turn.
3. **Mutation offer text conflicts.** In round 11 Ada's UNITS line says "level 3, all 3 bonus levels reached" and still lists "offer: mutate plates, mutate heart, mutate regrow". In round 12 the offer is gone. The two lines should agree.
4. **Aim text for no target.** Cog's legal list shows `play aim ... [no target in range now: aim ends with this turn]`. The meaning is unclear. Aim should be illegal without a target, or the text should say what happens to the card.
5. **Salvage text.** The legal text reads "take patch, patch into the hand". The sentence is hard to parse. Use "take patch and patch".
6. **Repair at near full HP.** `repair` was legal at 13/14 and gave +1 HP for 2 AP. The rule says "only below max HP". This is legal but very weak. Consider a minimum gap.
7. **Walk route.** Cog's `go -2 -3` in round 5 went to (2, -4) first. It was a 9-step route for a 6-hex distance. The route is not explained, and it walked the unit next to a dormant Blightling.
8. **Turn ends hide the next step.** `go -4 -3; salvage` in round 2 stopped after `go`. The turn ended at 0 AP, so `salvage` never ran. This is correct by the rules, but a player may expect the batch to continue.
9. **Brassback not engaged.** The APEX SIGN showed "4-6 hexes" in rounds 12 and 13. It never attacked and never started a hunt. I could not test the Brassback fight.

## Balance

- **Too strong: aim + attack.** At range 1 it is 95% to hit. Every turn with a target, it was the best action.
- **Too strong: Blightling on a lone unit.** 75% to hit for 4 damage. One Blightling beat a 13-HP unit in three turns.
- **Weak: brace.** Used once. It cut the hit chance from 75% to 55% on Brask, which still took 4 damage.
- **Good value: patch card.** +4 HP for 1 AP. Repair gives +4 HP for 2 AP. Patch is clearly better when you have it.
- **Good value: Thick Hide.** +4 max HP and +4 HP made a unit survive.
- **Unclear: Brassback.** With the Blight timer at 8 of 15 in round 13, Ada at mutation 12 (unstable), and carapace 2, a Brassback fight looks very slow. I did not test it, so this is a guess.
- **Never used:** harpoon (no unit reached a harpoon wreck), piercer (not researched), piston (not researched).

## Fun

- **Interesting:** the race between blight and the Brassback hunt. The retreat decision came from the blight counter, not from combat.
- **Interesting:** the mutation choices. Scale Plates and Brass Claw changed how each unit played.
- **Interesting:** the wreck salvage. It changed the hand, and the patch card helped twice.
- **Boring:** long walks at 3 hexes per turn with no enemy in sight. Many `end_turn` calls with nothing to do.
- **Boring:** the start of the map is slow to reveal. Round 1 to round 3 showed no enemy.