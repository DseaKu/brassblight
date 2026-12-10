<!-- player 1 | seed 480129518 | ok true | agent turns 37 | 58 s -->
## Result
Won. All three Blightlings were destroyed in round 5, with no errors. I used about 47 of the 50 tool calls. Squad losses: none (Ada 8/10, Brask 6/10, Cog 8/10 at the end). Minerals: 0 (I never mined).

## What I tried
- **Round 1:** Ada attacked Blightling a from range 2 (85%, hit for 3). Ada then tried `move 1 0` onto Brask's hex, which was rejected with a clear message. Cog moved in two steps and jabbed a (95% from flank). Brask attacked a (95%, flank).
- **Round 2:** Ada killed a from range 2. Cog attacked b on a ridge from below (60%, height -15). Brask moved toward b and ended adjacent to it with 0 AP.
- **Round 3:** Ada attacked c in melee (75%), then jabbed c. Cog attacked b (80%), then jabbed b. Brask attacked b and missed.
- **Round 4:** Ada attacked c and then jabbed c, which missed. Cog attacked b and missed. Brask attacked b and killed it (80%).
- **Round 5:** Ada attacked c (75%) and killed it. Victory.
- Other actions used: `end_turn` with unused AP, `aim` and `brace` (Cog, Brask), and an out-of-range jab attempt that was not offered.

## What worked
- The hit-chance breakdown in each action line (base, flank, height, distance, cover) made every roll easy to check.
- Flanking was easy to read and felt rewarding: with Brask or Cog next to the target, a jab went to 95%.
- Rejected actions (e.g. moving onto an occupied hex) returned a clear error plus the legal action list.
- Ranged attacks from Ada across the map worked as described.
- The ridge height modifiers were correct: a Blightling on a ridge hit Brask at 90% and was hit by Cog at 60% and 80%.

## Problems
- **Ambiguous AP cost on `attack` vs. `jab`:** the `attack` line says "AP 2" and the jab line says "AP 1". With a card in hand (jab), an adjacent target is cheaper to hit, but the legal action list never says whether Ada's `jab` cards (which she holds) can be used from range. They cannot; this should be stated.
- **Stale unit state in the output:** after Ada's round 2 "attack 4" killed Blightling a, the next round listed "Ada … distance 2" in the action text, which was correct. No problem here, but the "Turn order this round" line kept listing units that had already died in earlier turns of the same round; that is fine.
- **Missing info:** the `actions` list shows "(3 AP unused, lost)" and "(1 AP unused, lost)" on end_turn. That is informative, but there is no hint that a squad unit with no card in hand and no target in range wastes its AP. Players will need to learn this.
- **Card draw:** Brask held brace, brace all game long and never played either one. The draw pile logic (draw 2 per turn, with a hand that keeps growing) was not visible enough to understand why. Brace in particular had no visible use case in this map.
- **Jab hand mismatch:** Ada held two jabs at the start of round 1, but only had one in hand after playing one. The second was not drawn again until round 5. I could not tell from the output when the discard pile would be reshuffled.

## Balance
- **Too strong:** Ada's range-4 attacks from safety. She got kills on a in round 2 and damaged the others from range without retaliation.
- **Too weak:** Brace never helped. Cog and Brask spent turns on jabs and attacks that missed as often as they hit.
- **Never used:** `mine` was never used. I had no reason to: the map had rocks, but I was focused on the fight, and there was no visible payoff for minerals in this prototype.
- **Enemies:** Blightlings hit for 2 and had 8 HP. They were weak enough that the squad lost only 4 HP total.

## Fun
- **Interesting:** Flanking. Setting up a second unit next to a target so a 75% jab became 95% was the most satisfying choice of the fight.
- **Interesting:** Ridge height. Blightling b on the ridge at (3,1) was hard to hit (60%) but could hit Brask at 90%. That made a real positional choice.
- **Boring:** Blightlings walked up to attack one at a time, and the fight ended with almost no enemy pressure. The last rounds were three different units missing the same 1-HP target.
- **Boring:** Brace and aim were not worth playing, so the card choice felt empty.