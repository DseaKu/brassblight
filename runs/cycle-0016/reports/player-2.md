<!-- player 2 | seed 740547637 | ok true | agent turns 38 | 66 s -->
## Result
- Victory in round 6. All three Blightlings were destroyed; the squad lost no units (Ada finished at 1/10 HP, Cog at 4/10, Brask at 10/10).
- About 45 of 50 tool calls used. No errors except two deliberately illegal inputs.
- Actions done: 4 `play aim`, 1 `play brace`, 1 `play jab 5`, about 14 attacks, 1 `mine 2 0`, 1 `flank` (Brask, round 2 and round 5), 1 `flank 2 -1` (Brask), about 8 moves, 1 `end_turn`.

## What I tried
- **Round 1:** Ada played aim then attacked Blightling a (cover and distance applied: 70%, hit for 3). Cog mined the rock at (2,0) for 1 mineral, then moved onto it. Brask attacked a with flank from Cog (60%, hit), then played brace.
- **Round 2:** Ada aimed and hit a (80%). Cog aimed and hit c (95%). Brask killed a. Brask used its last AP on a flank next to b.
- **Round 3–5:** Attack and jab combinations on b and c. Ada took repeated hits from b and dropped to 1 HP. Cog and Brask finished c over several turns.
- **Illegal input:** `move 5 5` (off the map) was rejected cleanly and listed the legal actions again.
- **Not tested:** climb, and an enemy attacking into a ridge hex.

## What worked
- The HIT CHANCE breakdown in every attack line was accurate. Aim (+20), flank (+10), cover (-25) and distance (-10) all matched the rolled outcomes.
- Enemy target choice followed the rules: a moved to (1,-1) to hit Ada at 75% instead of Brask at 55% (braced).
- The THREATS preview was useful for planning.
- `flank` and `mine` worked as described, and the flank list named the squad unit already adjacent.
- Automatic turn end after the last AP worked as stated.

## Problems
- **Ada went down to 1 HP with no way to recover in this session.** Enemies hit Ada three times in a row (rounds 2–4). Nothing in the state explains a way to heal or retreat. The only protection was brace, and I didn't find a way to use it in time.
- **THREATS went stale after my moves.** At the start of round 2 it said c would move to (2,-1) and attack Brask at 65%. Once Brask moved, c attacked Cog at 50% instead. The preview is "if no unit moves first", so this is by design, but it is easy to misread after a move.
- **Enemy AP is lost too.** Blightling c ended several turns with 1 AP unused. Blightling b did the same. The log says "(1 AP unused, lost)", which is fine, but the walk-speed rules are not stated anywhere, so it's unclear whether this is intended.
- **Mineral has no use yet.** The state says "no use in this fight yet" and I got 1 mineral. That's expected for the prototype, but it is a dead resource right now.
- **Card discard message is confusing.** After Ada used aim, the message "Ada discards the unplayed hand: aim" appeared in rounds where aim had been played. Some hands were already empty, so the text is misleading. Only the unplayed cards should be listed.
- **Round-1 messages ordering.** "Blightling c ends the turn (1 AP unused, lost)" appeared before Ada's next round. Fine, but the flow of the round is hard to follow in the log.

## Balance
- **Too strong: aim.** It gave +20 on the next attack for 1 AP. In this run every squad attack with aim landed (80%, 85%, 95%). Aim plus attack made the 3-AP turn very reliable.
- **Enemies are slow to kill.** 12 HP at 3 damage per hit means 4 hits per enemy. That's a long fight for three enemies, and the squad needed 5 full rounds.
- **Enemy pressure was low except on Ada.** Enemies hit at 75% every time they could, but they rarely got a second attack in a turn.
- **Jab is weak.** 1 damage per 1 AP. It was only useful to finish off a 1–2 HP enemy, and I never found a good use for it otherwise.
- **Cover and height barely mattered.** Cover (-25) appeared, but I never saw height in play. The map had ridges nearby but no turn where a unit could use one.
- **Brace did not stop enemies.** Brask braced and was hit at 55% instead of 75%. It helped a little but I never needed it.

## Fun
- **Interesting:** the flank setup, where one unit's position sets up another unit's +10. Brask's round-2 flank made Ada's next attack stronger.
- **Interesting:** the round-4 moment with Ada at 1 HP and b at 1 HP. Choosing who gets the finishing hit mattered.
- **Boring:** rounds 4–6 were long, low-impact jabs and single attacks. The enemies had few options, and each of my turns was roughly the same.
- **Boring:** the map was flat for most of the fight. Ridges and rocks were only relevant at the start.