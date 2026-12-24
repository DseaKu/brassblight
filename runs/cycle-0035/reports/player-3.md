<!-- player 3 | seed 619369992 | ok true | agent turns 43 | 95 s -->
## Result

- Rounds played: 11 of expedition 1 (Rustmoor). The expedition was still running when I stopped.
- Actions done: about 65 successful actions on the ship and in the expedition. About 71 tool calls used.
- Kills: 1 Blightling (round 6, by Cog).
- Apex status at stop: Brassback alive, 25/28 HP, hunting, at (-3, 5).
- Errors: none from the game. Each rejected input (ship and expedition) gave a clear message.
- Not reached: extraction, victory, a second expedition, Fume Fen, Iron Reach, and the hire and buy actions.

## What I tried

- Ship: analyse minerals, research plating, fit plating 1, analyse bio, launch. Also tried analyse apex with 0 apex parts (rejected).
- Movement: go to hexes, climb a ridge (listed, not used), flank a Blightling, move with explicit hexes.
- Caches: search on all four caches. Got perk barrel (Cog), bore x3 (Brask), perk boiler (Ada).
- Cards: play jab, play aim, play brace, play bore (listed only), play surge (not seen), harpoon (cards drawn, no target in range).
- Mining and salvage: mine rocks (3 times), salvage the wreck at (-7, 0).
- Mutation: chose eye, heart, regrow, hide, plates for different units.
- Repair: used it twice. Tried it once with an awake enemy adjacent (rejected, correct message).
- Attacks: attack at range 1, 2 and 4 against the Blightling and the apex.
- Turn order: watched enemy turns after each end_turn.

## What worked

- The turn order and the per-unit AP were clear in every state.
- The THREATS line showed each enemy's next attack, hit chance and "(lethal)". This helped me move Brask out of danger in round 10.
- The hit-chance text lists each modifier (cover, height, flank, aim, distance). This helped explain each result.
- Hand warnings ("at end of turn these cards would be discarded") appeared before each end of turn.
- The repair rule error named the blocking enemy and its distance.
- Route text on "go" ("Route: 7 steps (straight distance 6)") helped plan.
- Caches gave clear, useful rewards. The "searched" state updated in the CACHES line.
- Flank worked. "Flank +10" appeared in the hit chance.

## Problems

1. Cache use costs an extra turn. "go" onto a cache spends all AP on the move. Ada and Cog then needed a new turn to search. Nothing in the text warns about this. Suggest a hint, or let "go" stop one hex short.
2. "go" can walk a unit into an unseen apex area. In round 6, "go -3 6; salvage" moved Brask two hexes toward a wreck. The batch stopped when the Brassback came into sight. Brask was then 4 hexes from the apex, and it woke. Route choice does not avoid unseen danger.
3. Carapace text is unclear. The apex line says "carapace 1: no effect (mutation level 1 ignores it)" for Ada and Brask. It also says "(mutation level 2 ignores it)" for Cog and Ada. The rules do not describe this mutation effect. The reader cannot tell if piercer and bore still matter against mutated units.
4. Range penalty is not explained. "distance -30" at range 4 and "distance -10" at range 2 appear with no formula. Ada hit 20% at range 4 with a strider. Players cannot plan range without this.
5. Two timings for Steam Heart. The offer says "+1 max AP from the next turn on and -2 speed from the next round on." The two timings differ, and the text does not explain why.
6. Speed is unclear. Each move costs 1 AP. Speed only seems to set turn order. Ada's speed fell from 5 to 3 after the boiler, and I saw no effect on movement. Say what speed does on the map.
7. The mutation counter rises each round with no kill. Ada went from 0 to 6 by round 11, and each unit got a bonus offer. The rise comes from the BLIGHT counter. The state line shows "turns in N rounds without kills" but not why the number rises. One line of text would help.
8. Mutation offers wait for the unit's own turn. The text says "chooses in the turn of Cog (0 AP)". This works but feels slow. Offers from other units are shown at the wrong moment.
9. The "(-7, 0) harpoon" wreck label is hard to read. It means the wreck content, but the word "harpoon" also names a card. Use "wreck: harpoon card".
10. Ada's Ada has "speed 3" in the state while the perk line says "boiler". The state shows the -2 speed only as a number. The cause is not shown in the UNITS line.
11. Unplayed cards are lost at end of turn. This happened four times (jab, brace, aim, harpoon). The HAND NOTE warns, but the player has no way to keep them. Maybe allow one card to stay.

## Balance

- Brassback (apex) is strong. It hit Brask for 5 (75% on plain) in round 10. That took Brask from 10 to 5 HP. Two more hits would kill a bulwark.
- Blightling on a ridge is very strong. "Height +15" made its hit chance 90% against Cog, and Cog lost 8 HP in two rounds.
- Ranged attacks on the apex are weak. Ada's strider (range 4) hit 20–60%, and most shots missed. Melee and flank seem better.
- Cog's perk barrel (range +1) made Cog's attacks reach 2 hexes. It helped in round 3.
- Ada's perk boiler gave 4 AP. It was strong, but the speed loss made Ada slow for the apex fight.
- Brask's bore (3 uses) was never played. Its value is still unknown.
- Harpoon cards were drawn twice and never used. There was no target in range.
- Aim (+20) helped. It was the best single action against the apex (60% at range 2).
- Repair (+4 HP for 2 AP) was useful. Cog healed twice. The rule that blocks repair near enemies is strict but fair.
- Turns often ended with 1–3 AP unused. That AP is lost. The units had nothing useful to do.

## Fun

- Interesting: the ridge and flank rules. A unit on high ground changes the odds. I could plan around it.
- Interesting: the cache choice. Each cache gives a different tool (range, AP, bore). I had to choose where to go.
- Tense: the blight counter. Units gain mutation each round, so waiting is costly.
- Tense: the apex hunt in round 8. It woke, and Brask had to retreat with 5 HP.
- Boring: long apex fight with low hit chances. Many turns were one or two attacks with misses.
- Boring: lost AP at the end of many turns. Units with nothing in reach just ended turns.
- Frustrating: a card drawn with no target was discarded at turn end. Harpoon was discarded twice.