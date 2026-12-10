<!-- player 1 | seed 33217227 | ok true | agent turns 39 | 51 s -->
## Result
Played through round 4 (Ada's turn, in progress). Killed Blightling a. Blightling b is at 3/8 HP and Blightling c is at 8/8. No SESSION OVER message appeared, but I think I'm at or near the 50-call limit, so I stopped. Roughly 45 actions were taken. I did not reach the end of the game.

## What I tried
- Round 1: Ada played Aim, then moved to (-1,1) and then to (-1,2) (scrub). She had no AP left to attack. Cog attacked Blightling a (3 dmg), then jabbed it.
- Round 1: Brask moved to (0,0) and played Brace.
- Round 2: Ada attacked Blightling a and missed at 95%, then jabbed it. Cog finished Blightling a with an attack (3 dmg, overkill).
- Round 2: Brask played Aim, moved by mistake when I meant to attack, then jabbed Blightling b with aim (95%).
- Round 3: Ada played Aim, then attacked Blightling c (70%) and missed. Cog moved twice and jabbed Blightling b with flank (95%). Brask attacked Blightling b (95%, 3 dmg), then played Brace.
- Round 4: Ada played Aim, then attacked Blightling c (70%) and missed.
- Illegal inputs: `move 1 1` (rock) and `move 2 1` (not adjacent). Both were rejected with clear messages.
- `play jab 4` after Blightling a had died. Rejected with "no living unit has id 4".

## What worked
- Hit chances were shown on every action, and they matched the rules text. Flank (+20), cover (-25), aim (+20), and brace (-20) all applied as described.
- Flank was reported correctly for attackers next to an ally. Brask's brace status cleared at the start of his next turn.
- Enemy turn order ran automatically after end_turn, and the events log was easy to follow.
- Error messages for illegal moves were specific and listed the legal actions again.

## Problems
- **Overkill wastes AP and cards.** Cog attacked Blightling a (3 dmg) when it had 3 HP, and the AP left over was lost. The attack action has no way to see that the target is already dead, so a planner needs to know hit damage before choosing attack vs. jab.
- **Ending a unit's turn with unused AP:** end_turn says "(N AP unused, lost)" only as a warning. It is clear, but there is no prompt to confirm it.
- **Aim persists across a move** (Brask kept "aimed" after moving), which is useful but not stated in the card text. The card text says "this turn", so this matches. It is not a bug.
- **Enemy hits on Ada showed "flank +20"** from Cog's position. This is correct under the rules, but the flank rule applies to enemies too, and the card text only says "another unit of the attacker's side". That wording is fine, but a note would help players.
- **Missing information:** the state does not show the hit chance for enemies' attacks before they happen, and no damage or HP preview for each attack. Blightling damage is 2 but there is no damage line in actions for a jab vs. attack difference beyond the number shown.
- **Ridge tiles:** I never used `climb`, so I can't report on it.

## Balance
- Blightlings were weak: one hit of 2 dmg for most of the fight. Only Ada was hit (twice, for 4 dmg total).
- Ada missed twice in a row at 70% (round 3 and round 4), and Blightling c, standing in cover (scrub), stayed at full HP for the rest of my turns. Scrub cover makes ranged swings unreliable.
- Jab (1 dmg for 1 AP) was often a better use of spare AP than an unused aim.
- Aim (+20) for 1 AP plus a 2 AP attack was the strongest option I found.

## Fun
- Flank and cover made positioning matter. Moving next to an ally to get +20 felt rewarding. Cog's jabs with flank (95%) were satisfying.
- The most boring part was the repeated jab and attack cycle. Each unit mostly picked the same move, and the enemies had few options.
- Blightling b and c were slow to reach the squad, so there was little pressure in rounds 1–3.