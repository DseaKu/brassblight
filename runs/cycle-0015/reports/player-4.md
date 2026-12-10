<!-- player 4 | seed 751693310 | ok true | agent turns 38 | 43 s -->
## Result
Won the fight: all three Blightlings destroyed in round 6, with all three squad units alive (Ada 10/10, Cog 7/10, Brask 1/10). I used 33 of the 50 tool calls. There were no crashes or engine errors. The only rejections were two deliberate illegal inputs.

## What I tried
- **Aim then attack:** Ada played aim and then attacked Blightling a (4) from adjacent. The result showed 95% to hit (base 75 + aim 20), which hit for 3.
- **Flank:** Cog used `flank -1 0` next to a, then attacked. The flank bonus showed as +20 and hit.
- **Climb then jab:** Brask climbed to a ridge at (1,-1) for 2 AP, then jabbed a with +15 height and +20 flank (95%).
- **Move and attack:** Brask moved to (0,-1) to flank b, then attacked for 3 AP total.
- **Brace:** Ada and Brask both braced. Enemy hit chance dropped to 55–75% and the state showed the -20 clearly.
- **Mine then move:** Cog mined the rock at (0,-2) for +1 mineral, then moved into the new scrub to reach c.
- **Illegal input:** `move 1 -2` into an occupied enemy hex was rejected with a clear message that named the distance and the occupant.
- **Card runs out:** Brask and Cog sometimes held only aim, or aim and brace, with no attack card, so their attack options were limited.

## What worked
- The THREATS section made enemy intent easy to read every turn. It correctly predicted the enemy's move-then-attack (e.g. "will move to (0,-2), then attack Cog").
- Hit-chance breakdowns name every modifier (flank, cover, height, aim, brace, distance). This made the odds easy to check.
- The round/turn log is clear. Enemy moves and attacks appear in order.
- Mine-then-move worked in one turn and the mineral was counted.
- Turn order (speed-based) was visible and matched the events.

## Problems
- **Wasted aim.** Cog spent aim on a turn where it had no attack left (round 3: aim played with 1 AP left, nothing to use it on; it was discarded). The UI offers aim with no sign that it is wasted when no attack remains.
- **Aim buff doesn't carry.** Brask's aim in round 5 went to an attack, but on that same turn it had only 2 AP left, so it could not also jab. The rules say aim applies to "the next attack or jab", which is fine, but the state gives no hint about this.
- **Discarded hand.** Ada, Brask and Cog repeatedly ended turns with unplayed cards discarded (e.g. "Ada discards the unplayed hand: jab"). Easy to miss when planning.
- **Deck state is unclear.** The state shows "draw pile 0 | discard 6" with no hint that the next draw will reshuffle. The reshuffle appeared in the log, but nothing forecasts it.
- **Flank rule ambiguity.** The `flank` option was offered on c (round 4) even though Brask was already adjacent. The rule says flank is for "another unit already adjacent," so that is allowed, but the bonus does not stack, and the UI does not say so.
- **Blightling c leaves scrub behind.** When c dies, the map keeps the scrub tile but the state did not mention this. Minor.
- **Enemy never moved toward the squad at round 1** except through its own turn. Blightling b and c walked in slowly; nothing unusual.

## Balance
- **Too strong:** Aim plus any attack (+20) and flank (+20) together gave 95% hits almost every time. The squad won without losing a hit point to misses in the early rounds.
- **Too weak:** Blightlings deal 3 damage at 75% and 12 HP. Even so, they got almost no hits on the squad until Brask was low. Enemy damage felt too low for the threat level.
- **Jab:** Never a good choice. It deals 1 damage and only costs 1 AP, so it's worth it only when the attack is already 95%+.
- **Brace:** Used twice. It did reduce enemy hits (75% → 55%), so it has some value.
- **Climb:** Costs 2 AP and was worth it on Brask's turn: +15 height made a 95% jab.

## Fun
- **Interesting:** Setting up a flank, then a height-boosted jab, then an aim+attack in a row felt like tactics. Positioning matters.
- **Interesting:** Mining a rock to open a path to the last enemy was a good tactical detour.
- **Boring:** Rounds 4–6 were mostly one enemy alone. Ada and Cog each made a small move and an attack, with little decision making.
- **Boring:** Aim cards felt automatic. Playing aim and attacking every time is the best line, so there was rarely a real choice.