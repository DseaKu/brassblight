<!-- player 2 | seed 516919508 | ok true | agent turns 43 | 112 s -->
## Result

- Expedition 1 on Rustmoor: VICTORY in round 12. The Brassback died. Ada extracted and carried 2 minerals, 2 bio material and 2 apex parts home.
- Expedition 2 on Rustmoor: started. It stopped at round 1 because I reached my tool-call budget. Ada, Sabeth and Orrin are on the map.
- Losses: Cog died in round 7. Brask died in round 11. Both losses came from my own choices (see Problems).
- Actions: about 45 game actions in total. No crash. Three illegal inputs were rejected, and each rejection message was clear.

## What I tried

- Ship: analyse minerals, research plating, fit plating, launch. Later: fit plating, hire sabeth, launch.
- Movement: go to a hex, move to an adjacent hex, climb to a ridge (listed, not used), mine a rock (+1 mineral), flank an apex.
- Cards: play brace, play aim, play jab, attack.
- Supply and pods: search a perk barrel cache (barrel gives range +1), absorb a blight pod (+3 mutation, +1 bio).
- Mutation: chose plates, eye, hide and regrow offers at levels 1 to 3.
- Illegal inputs: move off the map, mine a hex that was already scrub, attack with 1 AP.
- Ended turns with cards in hand, with and without an awake enemy in sight.
- Apex fight: ranged attack from distance 4, melee with flank, aim combined with attack, and final kill with 2 HP left.

## What worked

- Rejected inputs gave clear messages. Each message named the reason and listed legal actions.
- The "[wakes ...]" tag on moves near dormant or hunting enemies helped planning.
- Hit chance lines showed each modifier: cover, distance, flank, aim, brace, mutation.
- The THREATS line gave the exact hit chance and "(lethal)" warning. This was accurate. Cog died exactly as the line predicted.
- Flank (+10 to hit for squad attacks) was clear and useful.
- Mutation offers, the level bonus list and the "unstable" warning at kill time were clear.
- The ship stock and the "Lost:" and "New recruits:" lines after the expedition were clear.
- Hiring a pilot kept the mech and its plating, as the text said.
- Reshuffling of the discard pile happened at draw time, and the log said so.

## Problems

1. Batch stop on mutation level blocked my extract. In round 10 I ran "attack 10; play jab 10; extract". The batch stopped after Brask reached mutation level 3. The extract did not run, and Brask died in round 11. The stop reason is correct, but it is easy to miss. Consider a clearer warning that the rest of the batch did not run.
2. Cog attacked at 4 HP next to the apex (round 7). The apex hit it for 6 and it died. The "lethal" flag was shown on the previous turn. I chose to attack anyway. A clearer "extract now" hint on the landing zone would help.
3. Cards are discarded at end of turn with no warning in the event text. In round 5, Ada and Cog lost unplayed cards. The HAND NOTE line appears only in the actions output, not in the act result. The end_turn line says "kept" or "discarded" depending on whether enemies are in sight. That rule is not stated anywhere in the header.
4. The end_turn text reads: "no awake enemy in sight was within 6 hexes at the start of the turn". This wording is hard to follow.
5. The "Rules: call observe." line appears in act and actions outputs. It gives no information.
6. The state output is very long on each call. The map, wrecks, caches and pods repeat every time. This costs much context. A shorter summary mode would help.
7. Draw pile shows 0 and discard shows 4 at round start for Cog. The reshuffle happens only on the next draw. The state does not say that a reshuffle is pending.
8. Jab on an apex with carapace 1 shows "1 damage, carapace does not reduce this hit (minimum 1)". The attack shows 2 damage. The jab text does not say that a jab does less base damage than an attack.
9. The mutation text at level 1 says "its hits now ignore 1 carapace point". The offer does not list this bonus, so the player cannot see it as a choice. It is unclear whether the carapace bonus is part of every level.
10. Not seen in this run: the six Blightlings never appeared in 12 rounds. Bio material came only from pods. No trap or surge item was used. No escape device or springs upgrade was tried.

## Balance

- Brassback (Rustmoor apex) is strong for a turn-1 squad. It hit 75% for 5 to 6 damage, and it killed Cog in two hits.
- Cover and distance cut the ranged hit chance to 20% at distance 4 with no aim. Ranged attacks were weak until aim or flank was used.
- Aim (+20 for 1 AP) gave the best damage per AP. It was used on almost every attack.
- Jab (1 AP) did only 1 damage against carapace. It was almost useless against the apex.
- Pods were strong. One absorb gave +3 mutation at 1 AP, and each mutation level gave a useful bonus (+4 HP, +10 to hit, damage reduction). The cost came later: mutation rose fast. Ada reached "unstable" at 12 by round 12.
- Blight rose by 1 each round from round 6. It added to mutation for every unit.
- Iron Reach and the other ship upgrades (lens, piston, springs, seismograph) were not tested.
- Mechs: the bulwark (range 1) felt weak. Brask took 14 damage and did not deal much.

## Fun

- Interesting: the apex duel. The apex stayed in reach and hit hard. Each turn had a real choice: attack, flank, aim, or pull back.
- Interesting: flank plus aim. Ada, Brask and Cog took turns to wear the apex down from 28 HP to 0.
- Interesting: the mutation offers at each level gave a real choice (plates or eye or hide).
- Interesting: the kill-time warning ("kill gives mutation 12: unstable") gave a clear risk signal.
- Boring: rounds 2 to 4 had no enemy contact. The map had no Blightlings in reach. Most time went to walking.
- Boring: the long state output after each action made the game slow to read.