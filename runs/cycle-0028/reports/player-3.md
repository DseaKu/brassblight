<!-- player 3 | seed 569475537 | ok true | agent turns 46 | 113 s -->
## Result

- Expedition 1 ended in RETREAT in round 10. Ada, Cog and Brask extracted. The Brassback was alive.
- Materials carried home: 11 minerals, 2 bio material.
- I used about 60 of 80 tool calls. I played rounds 1 to 10, then did one ship test.
- Two Blightlings were destroyed. Two wrecks were salvaged. About 8 rocks were mined.
- No crash. Three actions were rejected, all because of my own input.

## What I tried

- Ship: analysed minerals and bio, researched plating and lens, fitted plating on Ada. Later researched piston and fitted piston, plating and lens.
- A 7-action batch (rejected, max is 6). Illegal moves to non-adjacent hexes. `play aim` with no enemy in sight.
- `go` to wrecks, to occupied hexes and to the landing zone.
- Attacks, jabs, `play aim` before attacks, `play brace`, `play harpoon` (twice).
- Flank, `mine`, `repair`, `salvage` on two wrecks.
- Mutation choices (claw, eye, regrow, plates) and a wrong-unit `mutate` call.
- Extraction of all three units, one at a time.

## What worked

- Batch actions with `;` ran in order and stopped with clear reasons.
- Hit chance lines showed each modifier (cover, flank, distance, aim). I could check the math.
- `go` walked along the path and stopped at enemy sight.
- Wrecks gave useful cards. Harpoon did 4 damage, ignored carapace and cost 1 AP.
- The mutation offer appeared at the right level and `mutate <key>` worked.
- OPEN TURN on the landing zone was clear. Extraction at 0 AP worked.
- The ship text showed locked actions with the reason.

## Problems

1. **Roll rule is not written.** In round 3, Blightling a had 75% to hit and rolled 75. The result was MISS. The other rolls fit "hit when roll is below the chance". The rule should say this.
2. **`observe` output is very large.** Each call returns a full tile list of about 250 entries. The same map is also in text. This cost much context on every call.
3. **Cards are lost fast.** Round 2: Brask lost `jab` and `brace` at end of turn. Round 3: Ada lost `aim` after one attack. The discard rule is in the hand note, but a player can miss it.
4. **Mutation offer is unclear after level 3.** At mutation 9, Brask showed "all 3 bonus levels reached" but still had an open offer. It is unclear whether more offers come.
5. **Patch cards were never used.** Ada held two `patch` cards from round 6 onward. No unit was hurt while Ada could reach it. The card's use is unclear to me.
6. **Ship event labels.** Expedition events after the end show `[round 0]`. The RETREAT event shows round 10, then ship events show round 0. This is confusing.
7. **Round count and mutation.** Blight rises from round 6. Kills add 2 mutation each. The clock is tight. The squad could not reach the Brassback before the run had to end.

## Balance

- **Brassback: never met.** It has 26 HP and carapace 2. A level 0 attack did 1 damage. Level 1 did 2 damage. The squad could not realistically kill it in 10 rounds. The Brassback looks too strong for this clock.
- **Blightling: strong.** It has 12 HP, 4 damage and speed 6. It hit Brask for 4 in round 4. It needed 4 to 5 attacks to die.
- **Jab: too weak.** It does 1 damage. Two jabs were needed to finish one Blightling.
- **Harpoon from wreck: very strong.** It did 4 damage and cost 1 AP. It ignores carapace.
- **Distance penalty: harsh.** Ada at range 4 had 30% to hit. This makes range 4 mostly poor.
- **Bio material is a bottleneck.** Only kills give bio. Two kills gave 2 bio. Lens and piston cost 1 and 2 bio.
- **Patch: never played.** Its value is unclear.
- **Brace: weak in my tests.** It was played on Cog once, with no visible effect.

## Fun

- Interesting: the Blightling fight at round 3 to round 4. The squad used flank, aim and harpoon. Each choice had a visible hit chance.
- Interesting: the salvage of the harpoon wrecks. A new strong card changed the fight.
- Boring: rounds 5 to 7 had little contact. Most turns were walking and mining.
- Boring: the Brassback never showed up. Only the APEX SIGN text changed. Ten rounds passed without a real threat or goal.