<!-- player 3 | seed 181336841 | ok true | agent turns 31 | 69 s -->
## Result
- Played expedition 1 on Rustmoor to round 10. Ada died in round 8, Brask and Cog extracted, and the run ended as RETREAT with the Brassback alive. The materials carried home were 2 minerals.
- About 39 of 80 tool calls used. No errors except one deliberately illegal input. The session was not over.
- Ship actions done: analyse minerals, research plating, fit plating 1, launch.

## What I tried
- **Ship:** analyse, research, fit, launch. The shown results and costs matched what I did.
- **Exploration (round 1–3):** moved Ada onto the surge cache at (-3,0). Brask walked to the barrel cache at (2,3) and searched it. Cog walked toward the boiler cache at (-2,6) and woke a Blightling.
- **Items and cards:** played brace (Cog), search, two mines (Ada, 2 minerals), play surge, play aim, play jab, play brace (Brask), mutate hide, mutate claw, extract (Brask, then Cog).
- **Illegal input:** `move 9 9` was rejected with a clear message. The batch stopped correctly.
- **Combat:** Ada attacked the Brassback at range with surge+attack and aim+attack. Brask and Cog attacked and jabbed at melee range.

## What worked
- The batch stop and rejection messages were clear and useful.
- Hand notes and the "no repair" note warned about discards and blocked repairs before I ended turns.
- Reshuffle was announced ("Ada shuffles 6 discarded cards into a new draw pile") and worked.
- Extract with an open turn at 0 AP on the landing zone worked, as the rules say.
- The mutation offer appeared at the right level with clear options, and the bonus took effect at once (Thick Hide gave +4 max HP and +4 HP).
- Search gave the expected rewards: surge x3, barrel perk (range 2 for Brask), and +4 HP text.

## Problems
1. **Distance and hit chance contradict each other.** At round 4, Ada at (-2,1) and the Brassback at (-4,-1) are 4 hexes apart by axial distance. The action text said "distance 2, 65%". After play surge the same attack said "distance -30, 45%". The reported distance changed without any movement.
2. **Ada's deck looked empty at round 6.** The state showed "draw pile 0, discard 6" with no reshuffle message until the next round. The hand was empty during my turn, so the mid-round state was confusing.
3. **Sign text is hard to read.** "Ada senses movement to the SW, 4-6 hexes away (2 hidden)" and "APEX SIGN ... hidden by rock or ridge" appear together. It is not clear whether the apex is hunting me at that distance.
4. **Mutation level 1 ignores carapace, but the bonus list still shows only "hide".** The attack text correctly showed "carapace 1 ignored". The unit's bonus list does not show this effect, so it is hard to see where the effect comes from.
5. **Dead-unit timing.** Ada reached "HP 0/17" and then "is destroyed" in the same enemy turn. There is no warning in the state before this, and no way to see that a single hit was lethal at 5 HP before the apex's turn, except through THREATS.
6. **"Brask ... 3 steps, now at (2,2)" with search after the move was not run.** The batch stopped correctly, but the message text "Not run: search" is accurate. Only a minor wording point.

## Balance
- **Brassback is far too strong for the start squad.** It has 28 HP, carapace 1, and hits for 6 at 75%. Each unit has 10–13 HP. It killed Ada in two hits and took Brask to 4 HP in one. Starting units with 3 damage deal 2 per hit after carapace.
- **Plating helps only a little.** Ada's 13 HP is still 2 hits from death.
- **Mutation was the best help.** Thick Hide and Brass Claw each changed a fight. Claw raised Cog's damage to 4.
- **Surge is strong.** One surge gave a full extra attack in the late fight.
- **Jab is weak against a 28-HP apex** (1 damage, the minimum). It was used mostly for its hit chance.
- **Unused:** the escape device, springs, lens, piston, and the Iron Reach planet. I could not buy or test these because the stock had only 4 minerals and 2 bio at the start.

## Fun
- **Interesting:** the apex started hunting after the squad got close (round 2), and the chase felt tense. Choosing when to extract Brask at 4 HP instead of risking a lethal hit was a real decision.
- **Interesting:** the surge plus attack in round 4, and the aim plus attack at 85–95% in round 5 and 8, felt rewarding.
- **Boring:** rounds 1–3 were mostly walking and searching, with no enemies in reach until round 2. The map was quiet.
- **Frustrating:** Ada lost 13 HP in three apex hits in a row, with no real way to get distance or cover from the apex. The run felt decided by one apex.