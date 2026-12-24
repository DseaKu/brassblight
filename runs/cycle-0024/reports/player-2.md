<!-- player 2 | seed 291269611 | ok true | agent turns 44 | 107 s -->
## Result

- The run ended in RETREAT at round 11. Three squad units extracted (Brask, Ada, Cog). The Brassback stayed alive.
- I used about 52 of 80 tool calls.
- Three Blightlings died (kills: Blightling a, b, e). Four Blightlings remained.
- No tool errors came from the game. Three of my own inputs were rejected, and the messages were clear.
- I did not fight the Brassback. It started to hunt at round 10, and I extracted the squad at round 11.

## What I tried

- Scouted with move and `go`. Used `go` to walk several steps at once.
- Tested an illegal move (`move 5 5`). It was rejected with a clear reason.
- Played aim with no target in range. The card was used and the AP was spent.
- Mined a rock (`mine -1 4`). The rock became scrub and the squad got 1 mineral.
- Used flank (Brask, round 4). Attacked, jabbed, and played brace. Used aim plus attack for a higher hit chance.
- Took mutation offers (claw, eye, plates, hide, regrow, heart was not chosen).
- Tested `extract` on a hex that was not L. It was rejected correctly.
- Extracted Brask (round 9), Ada (round 10) and Cog (round 11) from L.
- Fought Blightling a at round 3 to 5, Blightling b at round 5 to 7, and Blightling e at round 4 to 9.

## What worked

- The hit chance line on each action shows every modifier (height, cover, flank, aim, distance). This made choices easy.
- The THREATS line gave the enemy's next target and hit chance. It helped me pull Cog and Brask out of danger.
- The turn-end HAND NOTE warned me before cards were discarded.
- The attack cost (2 AP) and the flank rule were clear in the action list.
- Mutation offers came with clear effect text.
- The apex sign tracked the Brassback at each round. Its move from NE to E to the squad was easy to follow.
- The mine action worked as described.

## Problems

1. **Aim with no target wastes the card.** Round 1, Cog: `play aim` with no enemy in sight. The card was played and the "aimed" status was lost at the end of the turn. The warning text said "aim ends with this turn", but this was not clear before I played it.
2. **Mutation above the limit.** The state showed "mutation 13/12" (round 10) and "14/12" (round 11) for Cog. The label "at the limit" and the number above 12 do not match.
3. **Regrowth stops at the limit.** Cog had Regrowth. At 13/12 the HP went down by 1 per turn with no regrow. The rule text says "stops when the mutation of the unit is at the limit", so this is by design. The state does not say that regrow is off, though.
4. **Turn order text is hard to read.** The text "acted: ... ; still to act: ..." is long. Units and unknown enemies are mixed in one line.
5. **No confirmation before the run ends.** Extracting the last squad unit ended the run at once with RETREAT. The action text says this, but there is no warning in the state before the extract.
6. **"Stays on map" status is unclear.** After Brask extracted, the state still listed Brask on the L hex for one step. It is not clear that the unit is gone until the next state.
7. **Hidden enemy signs can be confusing.** The SIGNS line said "1-3 hexes" for a sign to the SW, but no enemy was in sight. The distance band is correct but gives no clue which enemy it is.

## Balance

- **Blightlings too strong for early squad fights.** Blightling a hit Brask for 4 damage at 95% on round 5, with flank and height. Brask lost 8 of 10 HP in two turns. Brask needed to leave the fight.
- **Squad too weak on open ground.** Squad units had 40% to 60% hit chance against a Blightling on a ridge. Height (-15) and distance (-10 per hex) made most attacks poor.
- **Jab is weak but useful for finishing.** Jab did 1 damage. It was useful only to finish a Blightling at 1 or 2 HP.
- **Brass Claw and Lens Eye were both good picks.** Lens Eye made the attacks at 3 hexes reliable (95% with aim).
- **Regrowth was weak in practice.** It gave only +1 HP per turn, and Cog did not get it back once it reached the limit.
- **Heart was never chosen.** I could not judge it.
- **Brassback never fought.** I cannot judge its strength from this run.

## Fun

- **Interesting:** the flank rule. Moving a second unit next to a target gave +10 to hit. It made the positioning choices feel real.
- **Interesting:** the mutation offers. The choice between hide, eye and plates changed how I played each unit.
- **Interesting:** the extract choice. Ending the run early (RETREAT) or staying to fight the Brassback was a real trade-off.
- **Boring:** the long scouting in rounds 1 and 2. No enemy was in sight for many turns.
- **Boring:** the repeated `attack` then `jab` turns. The best damage play was almost always the same.