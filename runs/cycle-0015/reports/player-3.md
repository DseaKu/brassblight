<!-- player 3 | seed 97257555 | ok true | agent turns 42 | 59 s -->
## Result
- Played to victory in round 6. All three Blightlings were destroyed (b in round 2, c in round 4, a in round 6).
- Squad losses: Ada was destroyed in round 6 by Blightling a. Brask ended at 4/10 HP, Cog at 10/10.
- About 45 tool calls used. No errors, rejected actions, or crashes.

## What I tried
- Aim then attack (Ada, Cog, Brask), and a jab without aim (Ada, round 3).
- Attacks with flank bonus, including a flank move (Cog, round 5, `flank -1 -1`).
- Brace, both by squad units that expected to be hit and to wait a turn.
- Mining a rock (`mine -1 1`, `mine 1 -1`), then moving through the new scrub.
- Movement through rock tiles, and checking which tiles were reachable with the AP left.
- Ending a turn with AP unused, and playing cards that could not affect anything this turn.

## What worked
- Aim (+20) and flank (+20) stack as described. Example: Cog round 2, `play aim` then `attack 5` on a scrub-standing Blightling showed "90% (base 75, cover -25, flank +20, aim +20)" and hit.
- Hit-chance breakdowns in the attack text were accurate every time I checked them against the rolls.
- THREATS predicted enemy targets and hit chances correctly. Brask at 95% in round 2 (double flank) was reported and then happened.
- Brace expiry worked as documented: Ada's brace from round 3 showed as "braced" in round 4 and was gone at round 5's start.
- The "flank" action worked on the first try, and `mine` gave minerals (2 by the end).
- Hands and draw/discard counts updated correctly, and the reshuffle happened when the draw pile ran out.

## Problems
- **Ada's death was my positioning and a mistake of mine.** In round 3 I used `play jab 4` intending an attack, without aim. The jab did 1 damage at 50%, and Ada was left at 1 HP at the front. In round 5 Ada's turn had no card to spend, and Blightling a hit her at 75% in round 6 after her brace had expired. The THREATS line for round 5 already showed Ada at 75%, so the warning was there.
- **Unclear wording on flank.** The action text says "(already next to it: Ada [1], Cog [3])" for the flank target. It is not clear whether the bonus needs a squad unit next to the target, or whether the flanking unit itself must end adjacent. Cog's flank in round 5 gave no bonus line on the event (the result said only "flanks"), so I could not confirm the flank bonus from the output alone.
- **Brace is hard to use well.** Brace lasts until the unit's next turn starts, so it is only useful on the enemy turn. I used it when a unit had AP left but nothing to attack, which made it look like a filler card.
- **Unused cards are discarded silently.** A second `aim` was discarded at the end of Ada's round 1 turn with no warning before I committed. The end-turn action lists the discards, which helps, but the warning comes after the choice.
- **Minerals have no use.** The state says so ("no use in this fight yet"). I spent AP on mining (round 5) for a number that changes nothing.
- **Reachability is not shown until you ask.** Cog in round 1 could not reach a Blightling in one turn because the path went through Ada. Legal actions listed only 3 moves and no mention of blockage. A short hint would help.

## Balance
- **Enemies are strong against the squad.** Base 75% for Blightlings, and 95% with a flank, is high for 3-damage attacks against 10 HP units. Brask went from 10 to 4 HP in two enemy turns.
- **Enemy focus on the front unit.** Blightling a chose Ada every turn (she was the only unit in its range), and she lost 9 HP across 4 turns. The squad needs to keep the front unit on a ridge, or rotate, to survive.
- **Squad damage is fine when stacked.** Aim + flank gave 80–90% hits, and each Blightling took about 4 hits (12 HP at 3 damage). One unit could kill a Blightling in about 2 turns.
- **Cover matters.** Blightlings on scrub (cover -25) were the main source of my 50% attacks.
- **Brace was rarely worth a card** on the squad side.
- **Enemies never used their extra AP well.** Blightling a ended several turns with 1 AP unused and did not step to a better tile, though the THREATS line never offered a better move.

## Fun
- **Interesting:** the aim-then-flank setups, and turns where two squad units could both hit the same Blightling. Round 2 (Cog plus Ada on b) and round 6 (Cog's aim then Brask's finishing hit on a) felt satisfying.
- **Tense:** Ada at 1–4 HP in rounds 3–5, with a hit chance I could not change. The health math was readable, and that made the choices feel real.
- **Boring:** long stretches of the same aim → attack pattern. The enemy's moves were simple (walk in, attack, stay), so few decisions came from the enemy side.
- **Frustrating:** Cog's turn in round 1 had no attack option at all, and mining was the only useful thing it could do.