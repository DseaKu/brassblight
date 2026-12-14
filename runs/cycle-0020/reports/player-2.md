<!-- player 2 | seed 311679077 | ok true | agent turns 42 | 117 s -->
## Result

- Rounds played: 11 (session not over, no SESSION OVER message).
- Kills: 1 of 3 needed. Blightling c died in round 5.
- Blightling e is at 9/12 HP and still alive. Four more enemies were never seen.
- Nobody extracted. Ada 7/10, Brask 10/10, Cog 10/10. BLIGHT is at 8/12.
- Tool calls used: about 46 of 50.
- Game errors: none from the game itself. Rejected inputs were deliberate tests or my own mistakes (see Problems).

## What I tried

- Moved Ada, Cog and Brask with `go`, `move` and `climb`.
- Attacked with `attack`, `play jab`, `play aim` and `play brace`.
- Ran a flank check. Brask mined rock at (-2,-2) and stepped onto it.
- Read SIGNS and woke a Blightling from out of sight.
- Tried illegal inputs: `attack` on a non-adjacent enemy, `go` to an unseen hex, and `move` onto rock.
- Ended turns with `end_turn`, with and without unplayed cards.

## What worked

- Kill of Blightling c with focused fire. Ada, then Brask, then a final jab. Round 5: c went 12 → 0 HP.
- Hit chance lines were clear. Examples: "95% (aim +20)", "85% (flank +10)", "55% (flank +10, distance -30)".
- The THREATS section gave the exact hit chance before each enemy turn.
- The SIGNS line gave a useful direction and band for hidden enemies (round 8, Brask: "senses movement to the SE, 4-6 hexes").
- `actions` lists showed "[wakes Blightling c]" before a move. That warning worked as described.
- Batch `act` calls saved many tool calls.

## Problems

1. **Batch `end_turn` ends the next unit's turn.** I wrote `go 0 -3; end_turn` (round 3) and `go 1 -9; end_turn` (round 6). Each `go` used all AP and ended that unit. The `end_turn` then ended Brask's turn with 3 AP unused, and his cards were discarded. The tool does not warn about this. Suggestion: reject or warn on `end_turn` when the active unit has already ended.
2. **Unclear error for `go`.** `go -1 -4` gave "no known free path". The map showed that hex as plain. The reason (rock, unseen route, or unit) is not stated.
3. **Turn-order text after an auto-end is easy to misread.** In round 4 the state text said "Brask [2] > unknown enemy" while Brask had 3 AP. This is correct, but the layout is hard to scan.
4. **Cards are lost often.** Unplayed cards are discarded whenever an awake enemy is in sight at turn end. Ada lost "brace" and "jab" in rounds 3, 5 and 11. The HAND NOTE helps, but the rule is easy to forget.
5. **Enemy reach is not shown.** THREATS shows one move and one attack. It does not show whether an enemy can reach a unit next turn from out of sight.
6. **No way to see enemy HP while hidden.** Not a bug, but a gap for planning kills.

## Balance

- **Blightling (12 HP, 3 damage)** takes four or more hits to kill. Each squad unit deals 3 damage per attack. Kills are slow.
- **Aim (+20)** was the strongest card. It made Ada's attack 95% in rounds 4 and 5.
- **Brace** was never tested in a fight it mattered for. Blightling e hit Brask at 50%, and brace on Brask had already expired.
- **Jab (1 damage)** was weak. It was useful only to spend 1 AP at the end of a kill.
- **Blightling e** used 3 moves and missed twice in my tests.
- **BLIGHT** rises by 1 each round. Exploring a radius-12 map at 3 hexes per turn leaves little time. The limit (12) arrives around round 15.

## Fun

- Finding and attacking Blightling c was tense. Ada's ranged attacks from 1–4 hexes gave good choices.
- The flank bonus with Brask on the rock hex (-2,-2) was satisfying.
- Waking enemies by walking into range felt clear and fair.
- The SIGNS system made hidden enemies a real puzzle.
- Long scouting turns with no enemies were boring. Little happened for several rounds (rounds 6–9).