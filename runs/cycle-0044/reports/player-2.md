<!-- player 2 | seed 54700254 | ok true | agent turns 56 | 87 s -->
## Result
- Expedition 1 on Rustmoor, still running when I stopped. I used about 73 of the 80 tool calls, so I did not reach an end (no VICTORY, RETREAT or DEFEAT).
- Rounds played: 13. Ship setup: analyse minerals, research plating, fit plating on Ada.
- Kills: 1 (Blightling d, round 5). Cog was destroyed by the Brassback in round 13.
- Brassback (apex): 4 of 28 HP left at the last state. Ada and Brask were alive at full HP (13/13 and 10/10). Ada was adjacent to the apex with 0 AP left.
- No engine errors or crashes. Several tool rejections were my own input mistakes, and they gave clear messages.

## What I tried
- Ship: analyse minerals, research plating, fit plating, launch.
- Movement: move, go (to a far hex, to a cache, to a pod, to tracks), climb onto a ridge.
- Items and map: searched two supply caches (boiler, trap), placed steam traps (Brask at (4,2), (-2,0)), absorbed a blight pod with Cog.
- Mutation: chose eye, heart, regrow, plates, claw, hide.
- Combat: attack, jab, play aim, repair, mine a rock, end_turn, extract (not reached).
- Illegal inputs: move off the map (rejected with a clear message), attack an out-of-range enemy, attack the apex when it was not in sight, a second aim, a second attack with 1 AP.
- Apex hunt: followed the apex tracks and the APEX SIGN line; apex came into sight at round 10.

## What worked
- Batching ("attack 7; play jab 7", "end_turn; mutate regrow") works well and stops at the right moments.
- The APEX SIGN line with "1-3 hexes away, hidden by rock or ridge" was accurate: the apex was next to Cog's position at round 9, and it was found after a ridge climb.
- Hit chance breakdowns (flank +10, distance -20, height +15, mutation +10, aim +20) are very clear and helped me plan.
- Steam trap and repair (2 AP, +4 HP) work and are readable.
- The THREATS section (for example "will attack Cog: 60%, lethal") helped me see the danger.

## Problems
1. **Aim is not checked for range.** "play aim" at round 3 (Ada) was accepted with the Blightling out of range (distance 5 vs range 4). The aim was spent for nothing and then discarded. Aim should only be playable when an enemy is in attack range, or the text should say so.
2. **Aim costs 1 AP, attack costs 2.** At 4 AP, aim + attack is 3 AP, and the second attack is impossible. The HAND NOTE was helpful, but the rule is easy to miss. A line like "aim + attack = 3 AP" in the card text would help.
3. **Stacking aim is rejected** ("already aimed"), which is fine, but the reason is not stated in the card list.
4. **Boiler text is confusing.** The description says "+1 max AP from the next turn", but Ada showed AP 1/4 right after the search in the same turn, and the speed drop (5 → 3) was immediate. Pick one timing and state it clearly.
5. **Hand discards are surprising.** When an enemy is in sight, end_turn discards unplayed cards (Ada lost "aim, jab" in round 3). When no enemy is in sight, cards are kept. The rule is in the text but easy to miss.
6. **Brask's "go" stopped on a landing zone with 0 AP:** "OPEN TURN ... use 'extract' or 'end_turn'". This is correct but confusing, because the turn looks finished.
7. **Map and vision.** The apex was "hidden by rock or ridge" for several rounds at 1–3 hexes, and the map showed unseen hexes as blank. It was hard to know where the apex stood without climbing.
8. **Blight speed.** BLIGHT rose from 0 at round 6 to 8 at round 13. Cog went from mutation 3 to 11 in about 10 rounds, mostly from pods. The "turns in N rounds" counter drops quickly (19 → 4 for Cog). Players will feel this pressure, but the state does not say what happens at the mutation thresholds (for example at 12, when regrow stops working).
9. **Mutation offers stack silently.** Cog got two offers at once (level 2 and level 3 in round 11) and I could only pick one per turn. The state says "1 bonus to choose" but the bonus count is not shown as a queue.
10. **Cog's Lens Eye text:** "+10 to hit" in the mutation list, while the research lens is "+5". Different sources, so it is unclear which applies in the hit chance.
11. **Turn order text is long.** Lines with "(acted: ...; still to act: ...)" are hard to read when many enemies are hidden.

## Balance
- **Brassback (apex) was too strong for a three-unit squad at its level:** it hit Cog at 60% for 5 damage and killed Cog (10 HP) in two hits across two rounds. Our squad could deal 4–8 damage per round, so the apex fight lasted 4+ rounds.
- **Cog (tinker, 10 HP)** was too fragile for the apex. Mutation bonuses added damage but no HP.
- **Blightlings** were manageable: a single Blightling took 4 turns to kill with a bulwark and a strider.
- **Steam trap** (6 damage, ends an enemy turn) felt strong, but I placed only two, so I did not see its full effect.
- **Mechanic pilot repair** was useful for Brask (+4 HP at 2 AP), but the apex fight was too short for healing to matter.
- **Searching caches** gave good value: a boiler (+1 AP) and a trap ×3.

## Fun
- Interesting: the apex tracks and the APEX SIGN made the hunt feel real. Finding the apex next to a ridge in round 10 was the best moment.
- Interesting: the mutation choices (eye, claw, plates) gave each unit a different style.
- Boring: many rounds where Ada and Brask walked to the apex with nothing to do. The hunt was long and the map was mostly empty.
- Boring: "end_turn" was often the only useful action when no enemy was in sight.
- Tense: the blight counter and the apex's lethal threat to Cog created real pressure in rounds 12–13.