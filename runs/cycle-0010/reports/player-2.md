<!-- player 2 | seed 216051790 | ok true | agent turns 45 | 66 s -->
## Result
- Rounds played: 5 (the session was not over; I stopped at about 48 of 50 tool calls).
- Actions: about 45 `act` calls, including 2 rejected moves. Blightling a and Blightling c were destroyed. Blightling b was at 4/8 HP when I stopped.
- Squad state at stop: Ada 4/10, Brask 8/10, Cog 6/10. No squad unit was lost.
- Errors: two rejected moves. Both were my mistakes (I misread the map), and the rejection messages were clear.

## What I tried
- Ranged attacks with Ada (range 4) at distance 2–4, plus aim before an attack.
- Melee attacks and jabs from Cog and Brask. Jab then attack in the same turn worked.
- Mining rocks for minerals (three times).
- Moving across the map, including climbing toward enemies.
- Flank listings: the game offered a flank once an ally stood next to an enemy.
- Playing cards with no AP left, and ending turns with AP unused.
- Illegal inputs: a move into a rock and a move to a non-adjacent hex. Both were rejected.

## What worked
- The hit-chance breakdown on every attack (base, flank, height, cover, distance, aim) made it easy to see why a shot was 20% or 95%.
- Flank was shown with a clear note: "already next to it: Brask". Ada's attack on Blightling a went from 65% to 85% with that bonus.
- Killing enemies removed them from the turn order and the map. The log was clear.
- Illegal moves gave a clear error and the full legal list.
- Jab plus attack in the same turn (1 AP + 2 AP) worked as expected.

## Problems
- **Unused AP is lost, and cards are discarded.** This hit me repeatedly. Ada ended round 1 with 2 AP unused and a jab hand discarded. Ada ended round 4 with an aim card discarded after she had 1 AP left. Cog ended round 5 with an aim and a jab discarded, and 2 AP unused. The rules text says this, but nothing in the state warns the player before the end-turn choice that cards will be thrown away.
- **Cards are hard to use.** Cards cost AP to play, but drawing happens at turn start. Cards drawn at the start of a turn often could not be used because the unit had no adjacent target. Example: Cog drew aim and jab in round 5 while two hexes away from the enemy.
- **Adjacency is not obvious from the map.** Cog moved to (0,1) in round 4 thinking it was next to Blightling b at (-1,0). It was not, since those two hexes are not neighbours. The map shows the grid, but the state does not list neighbours of each enemy.
- **Blightling attacks cost 2 AP, but this is not stated.** In round 2, Blightling a moved next to Brask with 1 AP left and ended its turn with the 1 AP unused, so it never attacked. The rules should say the enemy also needs 2 AP to attack.
- **The jab card and the jab action overlap in text.** "play jab 6" costs 1 AP, while "attack 6" costs 2 AP and deals 3 damage. Both are listed, but the difference is not explained next to the list.
- **Deck reshuffles are announced only when they happen.** The "shuffles 6 discarded cards" message appeared in the middle of a draw. This is clear enough, but the draw pile count drops to 0 with no warning.
- **Hit chance on attacks from enemies is shown only in the event log.** I could not see that Blightling b was going to hit Ada at 90% until after it happened.

## Balance
- **Enemy damage is high relative to the squad's HP.** Blightling b hit Ada for 2 in rounds 3, 4 and 5, from 10 HP down to 4 HP, always at 90% from the ridge (height +15). Ada was never able to kill it.
- **Ranged Ada is strong when flanked.** At 85–95% to hit she dealt 3 damage almost every turn when Brask was adjacent to the target.
- **Ridges are strong.** A unit on a ridge gets +15 to hit against units below. Blightling b sat on a ridge at (-1,0) for four rounds and was hit at 60%. I could not reach it effectively with melee.
- **Cover from scrub is small (-25).** Blightling a stood on scrub for a while and was still hit at 75% by Brask.
- **Minerals have no use yet.** I had 2 minerals at the end, and the state says "no use in this fight yet". That is fine for a prototype, but it means mining is only a cost in AP.

## Fun
- Interesting: the flank and height numbers made tactical decisions visible. Moving Brask next to Blightling a turned Ada's shot from a 65% chance into 85%.
- Interesting: the moment Ada's aim plus attack put Blightling a at 2/8 and then Ada killed it next round.
- Boring: waiting for the squad to walk to the enemy. Several rounds were just one move per unit toward a target that then moved away.
- Boring: the cards I drew at turn start were often unusable, so the card part of each turn felt like it did nothing.
- Frustrating: the lost AP and discarded cards at end of turn. It punished me for not knowing the exact reach of each unit.