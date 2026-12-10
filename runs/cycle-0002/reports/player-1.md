<!-- player 1 | seed 768970028 | ok true | agent turns 52 | 51 s -->
## Result
- Reached round 4 with the session limit hit mid-turn. Two of three enemies were destroyed (Blightling a in round 3, Blightling b in round 4). Blightling c was left at 2/8 HP at (1,-2).
- Squad: Ada 2/10, Brask 4/10, Cog 10/10 at the cutoff. No outcome was reached.
- Actions taken: about 45 act and actions calls, with no crashes. Three of the calls were illegal-input probes that returned errors.

## What I tried
- Round 1: Ada moved twice to (2,-2) next to Blightling a, then ended the turn with 1 AP unused. The attack was not offered at that point.
- Attacking from the `actions` list: Ada, Brask and Cog each attacked for 3 damage. Kills came from focused fire (Ada then Cog on a; Brask on b).
- Movement across all units. Cog moved (1,1) → (2,0) → (2,-1) and Brask moved (1,0) → (0,0) → (-1,0).
- Illegal inputs: `attack 4` while the attack was not listed (error), `move 9 9` (error). Both errors were clean.
- Round 4 Ada retreated to (3,-2) at 0 AP, then Cog moved to (1,-1) and hit c.

## What worked
- Action lists are clear and show AP cost per action. Attacks show the target's HP and the damage they will do.
- Turn order and enemy turns were logged clearly, including who attacked whom and HP after each hit.
- Errors on illegal input are clean and point back to `actions`.
- The "SESSION OVER" message was clear.

## Problems
- **Attack option missing in round 1.** Ada was adjacent to Blightling a at (3,-2) with 1 AP left, and `actions` offered only moves and end_turn. From round 2 on, attacks cost 2 AP and appeared. The round-1 case is not explained, and the rule is not stated anywhere.
- **Blightling a never acted in round 1 and no log explains it.** It is first in the turn order (speed 6), but the round 1 log has no entry for its turn. The first event for it is in round 2. The round 2 log says "Round 2: Blightling a's turn", so it looks like its turn was skipped silently.
- **Attacks from an adjacent hex with AP left can be unavailable.** Cog at (2,-1) was adjacent to a at (3,-2) but had only 1 AP, and no attack was listed. That is expected for 2 AP, but the UI gives no hint of why.
- **Cog attacks not reported as adjacent-only.** The attack text does not say whether range is 1 hex. I assumed adjacency and it held.
- **Enemy HP reporting.** "Blightling a HP 0/8" then "is destroyed" is fine, but the actions text still listed "attack 4" as a valid target earlier in the same state. This seems harmless.
- **Missing information.** The state has no marker for which enemy acts next, no per-unit attack range, and no damage reduction or armour info. Enemy intent is not visible, so it is hard to plan around blocking.
- **Unused AP is lost every turn, with no carry-over.** This is stated in the rule text, but I could not test whether it matches the planned design.

## Balance
- Enemies hit hard relative to the squad. Ada took 2 damage from a in round 2, 2 from a in round 3, 2 from c in round 3 and 2 from c in round 4, and was down to 2 HP by round 4. Ada was targeted in almost every enemy turn.
- Squad damage (3) kills a Blightling (8 HP) in three hits, so each kill took about three unit-turns. Enemies appeared to focus Ada. That may be AI targeting rather than balance, but it made Ada the weak point.
- Brask's attacks ended the fight on b. Cog was never damaged and was underused in the second half.

## Fun
- The round 3 focus fire on Blightling a was the best moment: Ada hit it to 2 HP, then Cog finished it with the same turn's budget.
- The retreat decision for Ada at 2 HP (move out of reach, Cog takes over) was the only real choice in the session.
- Long stretches were just move-and-end-turn with no decision, especially rounds 1–2 where units walked up to enemies before anything could attack.