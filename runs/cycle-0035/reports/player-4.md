<!-- player 4 | seed 273805740 | ok true | agent turns 40 | 83 s -->
## Result
- One expedition played, on Rustmoor. It ended in VICTORY in round 10. The Brassback died in round 8. Ada and Cog extracted. Brask died in round 7.
- About 50 tool calls used. No crash or session error. Several rejected inputs gave clear error text.
- Ship actions used: analyse minerals, research plating, fit plating 1, launch.

## What I tried
- Ship: analysis, research, and fit of plating. Launch.
- Moves: `go` to a cache and to a far hex, `move` to adjacent hexes, `flank`, `mine` a rock, `go` back to the landing zone, `extract`.
- Caches: `search` on a boiler cache (Ada, round 2), `search` on a surge cache (Brask, round 3).
- Cards: `play brace`, `play aim`, `play jab`, `play surge`, and `attack`. `play aim` was rejected when no enemy was in sight, which is correct.
- Mutations: `mutate claw`, `mutate eye`, `mutate hide`.
- Repair: `repair` on Cog (round 9).
- Illegal inputs: `move 5 5` (too far, unseen hex) and `play aim` with no aim card. Both were rejected with clear reasons.
- Batched actions: `attack 10; play jab 10`, `play surge; attack 10; attack 10`, and others.

## What worked
- The error text for rejected actions is clear. It names the reason and lists legal actions.
- The THREATS section showed the exact hit chance and "(lethal)" flag. It helped me choose which unit to move.
- The batch tool stopped at the right points, for example when an enemy woke and when a turn ended.
- The turn order and the hand note ("at end of turn these cards would be discarded") were useful.
- Cache search gave a boiler, a surge item, and HP. The surge item gave 2 extra AP in a turn.
- The landing-zone return worked well. "go 1 1; extract" in one call worked for Cog.

## Problems
1. **Carapace text is unclear.** After Ada's and Cog's mutation level became 1, the messages said "carapace 1: no effect (mutation level 1 ignores it)". The rules do not say that mutation level 1 removes the apex carapace. A player cannot tell why the carapace stopped working.
2. **Boiler speed change is not clear.** Ada's `search` text said the boiler works "from the next turn". In the same turn, the state already showed AP 4/4 and speed 3 (was 5). The text and the state do not match.
3. **Flank hand loss is not warned.** Brask's `flank 5 0` used the last AP. The hand (jab, jab) was discarded at turn end. The flank action did not warn about this first.
4. **Hand discard happens on the auto turn end.** Several times, a card (aim, brace, jab) was lost at turn end. The warning appeared only after the action. A warning before the last AP is used would help.
5. **Cog's mutation choice is shown as "free bonus" on every mutation.** The choice prompt for Cog said "1 bonus to choose" at level 1, but Cog did not get a second prompt until later. This is not clear. I did not confirm a bug.
6. **Ada's `mutate eye` says "+10 to hit"**, while the lens upgrade says "+5". Both names are in the game, so a player may be confused. The text should say which one is stronger.
7. **Carapace in the attack line.** The attack text says "2 damage (carapace 1: damage -1)". Jab says "1 damage, carapace 1: no effect (minimum 1 damage)". The two lines read differently for the same rule. This makes the jab value unclear.

## Balance
- **Brassback (apex) is strong.** It hit for 6 damage at 75% in most turns. It killed Brask (10 HP) in two hits. It was the main threat.
- **Range attacks are weak at distance.** Ada's attack at distance 4 had -30 to hit (55%). At distance 3 it had -20.
- **Jab is nearly useless against the apex.** Carapace 1 reduces every hit to a minimum of 1 damage. Attack (2 AP) and aim (+20) were the best choices.
- **Brace is strong.** -20 to hit on the unit made the difference between 75% and 55% chances to be hit.
- **Surge items are strong.** One surge gave 2 extra AP. Brask used two surges to make two attacks in one turn.
- **Flank is useful.** +10 to hit for one AP. It also helped Cog's attack land more often.
- **Never used:** the perk barrel cache, the bore item, harpoon, and the `play bore` card. The sign and wreck salvage were also not tried.

## Fun
- **Interesting:** the apex hunted from round 2. The squad had to decide who stays in front and who attacks. Cog and Brask traded hits at the front while Ada shot from range.
- **Interesting:** the surge cache gave a choice between HP and an item. Using the surge in a crisis gave a real turn of extra action.
- **Interesting:** the final kill. Ada used a mutation bonus, then hit the apex for the kill and gained +2 mutation.
- **Boring:** many turns were the same attack-attack-end cycle. The apex had 28 HP and carapace 1, so each turn only moved it a few points. The fight took 7 rounds of similar turns.
- **Boring:** the blight counter stayed low for most of the fight, so it had no effect on choices.