<!-- player 1 | seed 540236717 | ok true | agent turns 46 | 104 s -->
## Result

- Rounds played: 12 (the blight counter reached 9 of 12). The session is not over; I stopped at about 61 of 80 tool calls.
- Actions: about 75 act calls, including moves, attacks, cards, salvage, mutations and end turns.
- Kills: 2 (Blightling f and Blightling d). Blightlings e and the other hidden enemies are still alive. The Brassback was never attacked. No squad unit was lost. No unit extracted.
- Errors: 2 rejected inputs (a move to an unseen hex, and `play jab` without a jab card). Both gave clear messages.

## What I tried

- Walked Ada, Brask and Cog outward. Used `go` to walk to wrecks.
- Salvaged all three wrecks: harpoon (5,-5) by Brask, patch (0,6) by Cog, harpoon (0,-6) by Ada.
- Woke Blightling d with Brask, then harpooned it from 3 hexes (the -20 distance penalty showed).
- Attacked Blightling f with Cog, then with Ada (eye bonus). Used `play aim` (+20) for a kill.
- Used `play jab`, `play brace`, `play patch`, `mine`, and the mutation offers at levels 1, 2 and 3.
- Tested the wake warning: Ada was 5 hexes from the Brassback, and the `[wakes]` tag appeared on the move that would wake it. I moved back.
- Tested an illegal move (`move 5 5`, not adjacent). The error was clear.

## What worked

- The THREATS line was exact. Every predicted attack matched the event log (75% for 4 damage).
- The `[wakes X]` tag on moves was useful. It let me avoid waking the Brassback.
- The hit-chance text shows each modifier (flank, distance, aim, mutation, brace). This made decisions easy.
- Harpoon (range 3, ignores carapace) and patch worked as described.
- Mutation offers, kill credit (+2) and level-up messages were clear.
- `go` stops correctly on enemy sight and when AP runs out.

## Problems

1. **Silent wake of Blightling f.** In round 3, Blightling f moved from (-2,10) toward the squad. The log shows no "notices the squad" event for it. In round 4 it was already "hunting". Only Blightling d showed the wake message. The cause is unclear.
2. **Batch continued after a stop.** In round 3, `go 0 6; salvage` stopped on "enemy now in sight". The `salvage` part still ran and failed with "not on a wreck". The stop rule says the batch stops on a sight event, so this looks inconsistent.
3. **Cards lost at end of turn.** Cog lost 2 patch cards in round 4 (the only healing card), and Ada and Brask lost aim, brace and jab cards several times. The HAND NOTE warns about this, but the rule punishes units that wait near enemies.
4. **Unclear label.** At mutation 9 the unit shows "level 3, highest level". The text does not say that 9 is the last offer. A player may think the mutation has reached its maximum at 12.
5. **Brassback sign changes fast.** The APEX SIGN moved between W, NW and SW each turn, even when the squad did not move. This makes tracking hard.
6. **Dead end at 12.** The Brassback sign stayed at 4-9 hexes for many rounds, but the squad could not get in range before the blight reached 9. The timing rules are not shown in the state (the BLIGHT line says "rounds_left" only in JSON).
7. **Cog's end-turn on the landing zone.** Cog's `end_turn` at 3 AP with no enemy in sight wasted AP several times. The state does not warn about this.

## Balance

- **Too strong:** Blightlings. 12 HP, 4 damage, 75% to hit. Cog dropped to 2 HP in one round from a single hit. Each Blightling needed 2 to 3 attacks.
- **Too strong:** Harpoon from a wreck. 4 damage, ignores carapace, range 3. It was the best card in the run.
- **Too weak:** Basic attack at range. Ada's range 4 costs -10 per hex beyond 1 (at 4 hexes: -30). Ada's hit chance fell to 65% even with eye.
- **Never used:** The Brassback was not fought. The `plates` and `heart` bonuses were not tested in combat.
- **Pace:** The blight rises fast. The squad needed about 8 rounds just to reach and clear the first two Blightlings. The Brassback fight would start around round 13 to 15, when the blight is near 12.

## Fun

- **Interesting:** Killing Blightling d with a brace, attack and jab sequence over 2 rounds. Each step was a real choice.
- **Interesting:** Waking Blightling d on purpose and harpooning it from range 3. The enemy then walked into the squad.
- **Interesting:** The Brassback sign and the "move back to avoid waking it" choice created real tension.
- **Boring:** Long walks (3 to 4 rounds) with no action. Waiting units lost cards and AP.
- **Boring:** Ada's mutation offers were decided by a single kill (+2) late in the run. The level-up flow was slow when several units leveled in one round.