<!-- player 4 | seed 214917984 | ok true | agent turns 41 | 49 s -->
## Result
- Victory in round 5 with all three Blightlings destroyed. Ada, Brask and Cog all survived (Ada 8/10, Brask 6/10, Cog 10/10).
- About 45 tool calls used. Actions included attacks, jabs, aim and brace plays, climbs, moves and end turns. The game ended on victory, so no further actions were possible.
- One of my own mistakes: in round 2 I played Brask's brace when I meant to attack. Attempted `play aim` with no aim card was rejected correctly.

## What I tried
- Ada: ranged attack at distance 3 (55%), aim, brace, attack at distance 3 with flank (75%), jab from range 1.
- Cog: move, jab adjacent (75%), aim then attack on scrub target (70%, then 90% with aim plus flank), attack from scrub-adjacent position.
- Brask: climb onto a ridge (2 AP) then jab from high ground (95% with flank and height), brace, attack.
- Illegal inputs: `attack 6` with 1 AP left, `play aim` with no aim card. Both were rejected with a clear message and the legal list.
- Turn order: observed enemies acting between squad units, including a Blightling moving and attacking the same round.

## What worked
- Rejections are clear and repeat the legal action list, which made recovery easy.
- Hit chance breakdown in the action list (e.g. "base 75, cover -25, flank +20, aim +20") made it easy to decide whether to spend AP on aim.
- Height bonus from climbing to a ridge was shown in the preview (95%) and worked as stated.
- Brace status clears at the start of the braced unit's next turn (Brask's brace from round 2 was gone at round 3 start).
- Aim is discarded at end of turn when unused (Ada round 2), matching the "this turn" text.

## Problems
- Round 1 Blightling a, the first to act, hit Brask on a ridge for 60% (height -15) and missed, which was fine. No problem there.
- Hand composition is lopsided. Brask's hand was "brace, brace" for rounds 2–5 with no attack card, and Ada's hand was "aim, aim" in round 5. Draw pile sizes fell to 0 while the discard pile held attacks; the reshuffle rule was not visible in play.
- Attacks are never blocked by terrain or units, but the card and action text don't say whether an attack from range 4 works through a rock. Not tested, so unclear.
- When Ada had 1 AP left after an attack the action list still offered `move` options with no reason. Minor.
- Blightling b and c made several attacks against squad units at 75%, and the rules text does not say whether enemies are affected by cover or flank. They were not, at least by the output I saw.

## Balance
- Ada's ranged attack (55–75%) plus 1 jab per turn was the strongest source of damage and kept enemies at range.
- Brask's climb-and-jab (95%) was the best single action in the session. A ridge is worth 2 AP.
- Brace was used three times and only reduced a hit by 20 (75% → 55% on Brask). It seemed weak, especially since a brace-only hand left Brask doing nothing useful.
- Aim was reasonably strong (50% → 70%, 70% → 90%) but single-turn only.
- Enemies were weak: 2 damage per hit, 8 HP each. The fight was over in 5 rounds with no squad unit close to death.

## Fun
- The flank and height bonuses made positioning feel meaningful, e.g. Cog stepping next to a target so Brask could jab with flank.
- The brace/aim choice was a real decision with AP trade-offs.
- Low enemy damage and fast kills made the fight feel low-stakes. The game ended before any tension built.
- Watching enemies move and attack between squad turns was clear and readable.