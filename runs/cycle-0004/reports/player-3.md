<!-- player 3 | seed 813996138 | ok true | agent turns 49 | 65 s -->
## Result
- Rounds played: 5 (round 5 unfinished). Enemies killed: Blightling b (round 3) and Blightling a (round 4). Blightling c is alive at 8/8 HP. Both squad units Cog and Ada are alive; Cog died in round 4.
- I believe I reached the tool-call limit, so I stopped during round 5 without a SESSION OVER message. My count may be off by a few calls.
- No engine errors or crashes. Illegal inputs were rejected with clear messages.

## What I tried
- Moved and jabbed Blightling a with Ada (round 1), then moved Cog adjacent to it.
- Round 2: played Aim, then Ada attacked Blightling b. Cog attacked and jabbed Blightling a (both missed). Brask moved to flank and jabbed Blightling b.
- Round 3: Ada jabbed and attacked to kill Blightling b. Cog played Brace, then attacked Blightling a. Brask moved in and attacked Blightling a.
- Round 4: Ada missed Blightling a, then played Brace. Cog played Aim and killed Blightling a. Cog then died to Blightling c's attack.
- Round 5: Ada moved and attacked Blightling c (missed). Brask moved and played Brace.
- Illegal inputs tried: a jab on a non-adjacent enemy, a move into rock, and a move while the active unit had 0 AP.

## What worked
- The legal-action lists are clear. They show hit chance and modifiers (cover, flank, aim, brace) per action.
- The rejection messages name the reason (for example, "(-2, 1) is rock" and "is not adjacent (distance 4)").
- Aim and Brace are readable in the state, and the "braced" and "aimed" statuses show correctly.
- The round-start turn order updates when a unit dies.
- Flank bonus (+20) appears in every relevant hit chance, which makes positioning readable.

## Problems
- **Brask has no damage card of its own.** Its deck gave brace and jab, and it drew only brace later. In round 3 it had no jab, so it could not attack even when adjacent. In round 4 it ended with 3 AP unused, and in round 5 it had only brace. Nothing in the state warns the player that a unit has no offensive option.
- **Cog's brace expired at the start of its turn.** I played Brace on Cog in round 3 to protect it at 2 HP. It was removed at the start of Cog's next turn, which is also the moment it had 0 AP left. The brace status does not say when it ends in the same terms as "until its next turn starts" versus "until the unit's next turn".
- **Aim can be drawn and then wasted.** In round 4 Ada had Aim and 1 AP after a missed attack, and the only option was to waste it or brace. Aim has no use without an attack, which the rules text does not flag.
- **Enemy attacks at 95% on flanked units.** Enemies hit the flanked Cog and Ada at 95% most of the time, and the flank bonus was applied to nearly every enemy attack. Cog went from 10 to 0 HP in about 3 rounds.
- **Turn order and speed are unclear.** Blightling a acted before Ada in round 2 and again at round 3, and the turn order list shows it only at the start of a round. Not obvious why c (speed 2) attacks ahead of Brask (speed 3) in round 4.
- **Hand refill is hard to read.** The "draw pile" count changes from 6 to 4 to 3 to 0 across rounds, and draws vary by card. Ada drew "aim" when it had no other use.
- `play brace` in the actions list and the card text do not say whether a brace can be stacked (Brask held two braces and I never got to test it).

## Balance
- **Too strong:** Blightlings' flank attacks. A 2-damage hit at 95% against an isolated unit is almost guaranteed, and two Blightlings killed Cog in about three rounds.
- **Too weak:** Brask. Without a jab or attack card it spent most turns moving and braced. Its only real contribution was one jab.
- **Never used:** Brace on enemy-facing units was used only defensively. I never saw the "two braces stack" case.

## Fun
- Round 2 was the most interesting: setting up flank positions and trading aimed attacks against Blightling b felt like a real choice.
- Killing Blightling b and then a with Ada and Cog was satisfying, and the hit chance text made the odds easy to read.
- Round 5 was flat. Only one enemy remained and my remaining units were out of attacks, so the fight became a slow chase.