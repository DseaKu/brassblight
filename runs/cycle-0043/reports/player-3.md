<!-- player 3 | seed 657561607 | ok true | agent turns 40 | 86 s -->
## Result
- Played expedition 1 on Rustmoor to round 13 (RETREAT). Cog extracted in round 5, Ada died in round 13, Brask died in round 10. The Brassback was left at 9/28 HP.
- About 40 tool calls used. No SESSION OVER, no crashes. Two rejected actions were my own mistakes (see Problems). Expedition 2 was not launched.

## What I tried
- **Ship:** analyse minerals, research plating, fit plating 1, research seismograph (rejected: not enough minerals), launch.
- **Movement:** move, go to a known hex, go onto a cache, go toward a pod, climb (listed, not used), flank.
- **Attacks and cards:** attack, play jab, play aim, play brace, play trap (once, it triggered), attack at range 4 and 2.
- **Items and perks:** search on a trap cache (Ada got trap x3) and on a barrel cache (Cog got barrel, range shown as 2), mine (rock to scrub, +1 mineral, twice), absorb (Brask, pod, +3 mutation, turns-in dropped from 12 to 8).
- **Mutation:** claw, eye, hide, plates, all chosen from the offers.
- **Extract** from the landing zone (Cog, with the open-turn rule), end_turn, go with the target occupied, move to a hex 9 away, and an unseen hex.
- **Not tried:** repair, harpoon, patch, surge, escape, leap, salvage, buy/hire, select fumefen.

## What worked
- The steam trap is very satisfying. Round 8: Ada placed a trap at (-2,5), and the Brassback moved onto it: "The trap at (-2, 5) snaps: Brassback takes 6 damage. HP 22/28."
- Open-turn extraction on L works. Cog went from 2 HP to the landing zone and extracted with 0 AP.
- The turn-end hand note ("at end of turn these cards would be discarded: aim, jab") and the cache and pod hints are clear.
- Mutation feedback is good: "Brask reaches mutation level 1 (mutation 3 = blight 1 + 2 from kills + 0 from pods)". The "turns in N rounds" counter drops visibly after a kill and after an absorb.
- Lens Eye and aim work well: with Eye plus aim, Ada's attack on the Brassback was 80%, and the carapace was ignored at mutation level 2.

## Problems
- **My mistake, but the rules could say more:** the ship analysis and plating used my minerals, so seismograph (2 minerals) became unaffordable. The error text is clear, but the planning cost is not visible on the first ship screen.
- **`go` on a cache uses all AP:** Ada's `go 1 -3` walked 3 steps and stopped on the cache with 0 AP, so the search had to wait a full turn. A short note or a "stop with 1 AP" option would help.
- **`mine` repeated on a cleared rock:** my second `mine 2 -4` was rejected with "not rock (scrub)". That is correct, but my batch had already been cut off.
- **Brask's offer after a level-up:** the message says "Choose ... Brask chooses in the turn of Brask (0 AP)", but the bonus does not change the hit chance until the next attack, so the timing is easy to miss. Clear enough, but worth a line.
- **Ship state after defeat:** Ada and Brask are listed as "lost" with new recruits (Tilda, Orrin), but the recruits keep the same id. The log states this, but the roster line does not mention that the new recruits are "untested".
- **Ada's last turn:** the state showed Ada at 8/13 HP, Brassback at 12/28, and both enemies able to hit her for lethal damage over two turns. I attacked instead of retreating; there was no visible "retreat" option except extract, which is off the landing zone. The actions list gave no warning about this risk.

## Balance
- **Too strong:** the Brassback. 28 HP with carapace 1 and 6 damage. Three Bulwark/Strider-class mechs with 10–13 HP lost two units in 10 rounds to it and the Blightlings.
- **Too strong:** Blightlings. They hit at 75% for 4 damage, and most enemy attacks in rounds 4–6 landed.
- **Too weak:** range. The strider's range 4 gave 30% at distance 4 (distance -30 penalty), which made Ada's attacks almost useless without aim.
- **Good:** the steam trap, 6 damage with no carapace check, is the strongest item I saw.
- **Never used:** repair, harpoon, patch, surge, escape, leap, salvage.

## Fun
- **Boring:** rounds 1–3 had no enemies in sight, and the units just walked and searched. A lot of `end_turn` with nothing to decide.
- **Interesting:** the trap ambush on the apex in round 8. The mutation choice after a pod absorb (3 mutation, +1 bio, shorter turns-in) was a real trade-off.
- **Tense:** Brask at 4 HP in round 9, with two lethal threats, and the decision to brace and attack.
- **Frustrating:** the late game, where one unit had to fight the apex alone with no way to retreat or heal (repair is blocked with an awake enemy within 6 hexes).