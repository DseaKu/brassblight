<!-- player 1 | seed 534099529 | ok true | agent turns 43 | 60 s -->
## Result
- Rounds played: 5 (stopped mid-round 5, after Cog's turn, with Blightling c still alive at 2/8 HP).
- Enemies destroyed: Blightling a (round 2, Cog's attack) and Blightling b (round 3, Brask's aim + attack). No squad unit died.
- Squad HP at stop: Ada 10/10, Brask 6/10, Cog 4/10.
- Errors: one rejected input, `attack 6` with 1 AP left. The message was clear: "Ada has 1 AP, an attack needs 2."
- I stopped because I believe I reached the 50-tool-call budget. I did not see a SESSION OVER message, so the game may still be running.

## What I tried
- Aim then attack (Ada, round 1): aim (1 AP) then attack 4 (2 AP). Hit chance went from 65% to 85%, and the hit landed.
- Mine (Cog, round 1): mined a rock at (-2,0) for 1 AP. The result was scrub and +1 mineral.
- Movement to flank: Cog moved next to a Blightling. Brask walked 2 hexes to reach b, then jabbed it.
- Jab with brace in hand (Brask, round 1): jab hit for 1 damage. The unused brace was discarded at end of turn.
- Chained attacks: Brask attacked then jabbed in the same turn (round 2). Cog attacked then jabbed (round 3).
- Aim plus attack with the squad on an enemy inside cover (Brask round 3, Cog round 4 and 5). Hit chance went up to 95% at best.
- Walking with insufficient AP: Brask moved 1 hex and ended its turn with 2 AP unused.
- Illegal input: `attack 6` with 1 AP. Rejected with a clear message.

## What worked
- Hit chance breakdown in the action list was clear and matched the rules. Example: "85% to hit (base 75, distance -10, aim +20)".
- Flank bonus showed up correctly. Example: round 2 Ada on a, "flank +20" with Cog adjacent to the target.
- Cover worked. A Blightling standing on scrub showed "cover -25".
- Turn order matched the printed order. The Blightlings acted between squad turns as shown.
- Enemy behaviour was readable. Blightlings moved to the squad and attacked the nearest unit.
- The round log was easy to follow.

## Problems
- **Unused cards are wasted every turn.** Ada drew 2 jabs in round 3 and 2 more in round 4. She had 1 AP left and no adjacent enemy, so both were discarded unused. The same happened to Cog's aim, Brask's brace, and others. Hands fill up with cards that cannot be used.
- **Draw and reshuffle timing is unclear.** In round 3 Ada's observe showed "draw pile 0, discard 6" at the start of her turn. Round 4 then reported "Ada shuffles 6 discarded cards into a new draw pile" and drew 2. This works, but the state text does not say when a reshuffle will happen.
- **Jab is only offered when adjacent.** That is correct, but the action list gives no hint that a unit holding a jab card should move next to an enemy. Holding cards without the right position is an easy trap.
- **Attack shows 'distance' but jab does not.** Attack lists "distance 2" and "distance -10". Jab lists "distance 1" with no penalty note. Not wrong, but inconsistent.
- **Brask's status after aim.** The state shows "status: aimed", but the rules say aim lasts only "this turn". Nothing in the state says when it clears. Minor.
- **Brask had no visible path plan.** Brask's 3-AP move from (2,-1) to c at (-2,0) would have needed several turns, and the actions list gave no range or path hint.

## Balance
- **Too strong:** aim plus attack gave reliable hits. Two aims in one turn never came up, but a single aim plus attack reached 80-95%, which made the squad very accurate.
- **Too weak:** jab did 1 damage for 1 AP, which is inefficient next to a 2-AP attack for 3 damage. Jab only makes sense for finishing or when the attack has already been spent.
- **Enemy hit rate:** the Blightlings hit 75% on open ground, and Cog took 2 damage from c on scrub at 50%. Their 2 damage per hit adds up over 5 rounds.
- **Never used:** brace. It was drawn several times and always discarded. I never saw the enemy attack a unit with brace active.
- **Climb:** I never climbed a ridge, so I could not judge the +15 height bonus.

## Fun
- **Interesting:** the flank bonus and cover interacted well. Ada's attack was 85% with Cog adjacent. Cover from scrub made Blightling c hard to hit, so Cog and Ada had to combine.
- **Interesting:** choosing between aim-then-attack and attacking straight away was a real choice, given the AP budget of 3.
- **Boring:** the end of the fight. Blightling c on scrub at 2 HP took several turns of 50–80% attacks with misses. Every squad unit had to walk back and forth, and there was nothing else to do in those turns.
- **Boring:** waiting for enemies to walk into range. Enemies took several turns to close, and squad units spent their AP on walking with no attack.