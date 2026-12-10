<!-- player 2 | seed 423405776 | ok true | agent turns 36 | 37 s -->
## Result
Victory in round 3. All 3 Blightlings were destroyed and no squad unit died. I used about 40 of the 50 tool calls. No errors from the game. The session is over.

## What I tried
- Round 1: Ada moved (-1,1) and attacked Blightling a (8→5). Cog moved (-1,2) and attacked a (5→2). Brask moved (1,-1) and attacked Blightling b (8→5). Each of these was a 1-AP move plus a 2-AP attack.
- Round 2: Blightling a attacked Ada from (-2,2) and was killed by Ada's attack. Cog attacked Blightling c (8→5). Brask attacked b (5→2). Enemies then hit Cog and Brask.
- Round 3: Ada moved (0,1) and attacked c (5→2). Cog killed c. Brask killed b, which ended the game.
- Illegal inputs: `attack 6` from a non-adjacent hex and `move 5 5` (off-list target) both returned clean "not a legal action" errors. Game state was not changed.
- Ended turns with unused AP several times, to see the "AP lost" behaviour.

## What worked
- The `actions` list is accurate. Every move and attack I tried was listed, with its AP cost and target HP.
- Adjacency, attack damage, and kill handling were all correct. Enemy turns ran automatically after `end_turn`, and the event log showed each enemy move and attack.
- The turn order matched the speed list, and the round header showed the upcoming order.
- Rejected inputs returned a clear error.

## Problems
- **Blightling a skipped its round-1 turn with no event.** It was first in the round-1 order, but the log has no entry for it. Its first logged action is in round 2. Either it did nothing or the log dropped the turn. This is unclear.
- **Enemies can act during a round they have no path to.** In round 2, Blightling a attacked Ada, but the event said "AP left: 1" and then "ends the turn (1 AP unused, lost)". That is fine. The issue is that its 3 AP do not show movement, so it seems to have attacked without moving first. Not a bug, but the rules are unclear.
- **Enemies do not seem to be able to attack at range.** Blightling b moved 3 hexes to (1,-2) in round 1 and then did nothing toward Brask until round 2. It left 1 AP unused each time, which suggests the AI has no way to spend it.
- **The AP-lost message is shown in too many places.** "Rule: unused AP is lost..." appears in every state block, which adds clutter.
- **The map legend does not explain tile costs.** Scrub and plain both cost 1 AP to enter in my tests, so "scrub" costs the same as "plain". Nothing says whether it blocks line of sight or gives defence.
- **No damage or defence shown.** Every attack was a flat 3 damage with no roll, so the state gives no hit chance or modifiers.

## Balance
- Each Blightling had 8 HP and dealt 2 damage. Three 3-damage attacks were needed per Blightling. A squad of three could kill one enemy per turn, so the fight was easy.
- The squad took only 4 damage total (Ada 2, Brask 4, Cog 2 — 8 total across the fight). The enemies were too weak to threaten a 10-HP squad.
- Speed had little effect. Every squad action happened in order and no enemy got a free turn before Ada.
- Cards and special actions did not appear in the prototype, so I could not test them.

## Fun
- The first round was the most interesting. The squad had to decide where to step so that it could attack a Blightling on the same turn, and the 1-AP move plus 2-AP attack pattern was clear.
- Once the enemies were damaged, the fight became repetitive: each turn was just "move next to the weakest enemy, attack". There was no tension after round 2.
- The victory came quickly, around round 3. The map was not used. No terrain, rocks, or scrub affected the fight beyond blocking a path.