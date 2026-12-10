<!-- player 4 | seed 325383957 | ok true | agent turns 36 | 50 s -->
## Result
- Played to victory in round 4. All three Blightlings were destroyed (a in round 1, c in round 2, b in round 4). The squad lost no units. Ada ended at 8/10 HP, Brask at 8/10, Cog at 10/10.
- About 46 of the 50 tool calls were used. There were no rejected actions except one deliberate test (`play aim` with no aim card in hand), which returned a clear error.

## What I tried
- **Attacks:** `attack` from range with Ada (range 4) at distance 3 (55%, then 70–90% with aim or flank). Also melee `attack` with Brask and Cog.
- **Jabs:** Cog jabbed twice (1 damage each). Brask jabbed once and missed.
- **Cards:** `play aim` and `play brace` on Ada, Brask and Cog. Aim stacked on an attack correctly (+20). Brace showed "until its next turn" and persisted through enemy turns.
- **Flank:** `flank` by Ada and Cog, and the flank bonus (+20) applied to both squad attacks and enemy attacks.
- **Movement:** `move` onto scrub for cover (Cog to (0,2) gave −25% for enemy attacks on it). Enemy climb onto a ridge (Blightling c) was observed. I did not test a squad `climb`, `mine`, or an illegal move.
- **Turn order:** Watched the initiative order each round (Blightling a moved first in round 1 because it has speed 6).

## What worked
- The THREATS block was accurate. Its predicted targets and hit chances matched the actual enemy attacks (e.g., Blightling b "75% on Ada", Blightling c "90% on Brask, height +15").
- The hit-chance breakdown in the action list (e.g., "70% (base 75, cover −25, flank +20)") made every decision easy to check.
- Deck cycling worked: unplayed cards were discarded at turn end, and the discard pile reshuffled into the draw pile at round 4 ("Ada shuffles 6 discarded cards").
- Action lists were clear about AP cost and listed flank candidates with who else is adjacent.

## Problems
1. **Jab vs attack is not obvious.** Cog spent 2 AP on two jabs (2 damage total) in round 1 when a 2-AP attack would have dealt 3. Nothing in the action list hints that jab is a weaker use of AP. A short note on the damage-per-AP trade-off would help.
2. **Cards in hand can be wasted.** Several times a card was discarded at end of turn (e.g., Ada discarded `jab` and `aim`; Brask discarded `brace`). This is by design, but the actions list shows "unplayed cards discarded" only after you have already chosen end_turn, so it is easy to lose a card without noticing.
3. **Non-active units show "AP 0/3".** In the UNITS list, squad members who are not acting show AP 0/3, which reads like they are out of action rather than waiting for their turn.
4. **Reshuffle is silent mid-turn.** Round 4's shuffle message appears only in the event log. The state does not say when the draw pile will be rebuilt, so the draw pile count of 0 in round 3 looked like a problem until the shuffle happened.
5. **Missing info:** the state does not show how many squad minerals are worth or how they are used ("no use in this fight yet"). I never tested `mine`, so I cannot say whether it works.

## Balance
- **Enemies are too weak.** Blightlings do 2 damage and have 8 HP. The squad took only 4 damage total over the whole fight (Ada −2 in round 3; Brask −2 in round 2). Enemies never threatened a unit's survival.
- **Squad too strong.** Brask and Cog could hit at 70–95% with flank, and Ada's aim-plus-attack reached 90%. Almost every attack landed.
- **Never used:** `mine` (no rock was adjacent to a unit I wanted to move), squad `climb`, and `brace` as a defensive tool had little effect because enemies rarely had good shots.

## Fun
- **Interesting:** the flank decisions. Choosing between a 1-AP flank (+20 for the whole squad) and a 1-AP aim (+20 for one attack) made real tradeoffs, especially with Ada and Cog on the same enemy.
- **Interesting:** Blightling c climbing the ridge at (2,1) and getting a +15 hit chance on Brask. It forced a repositioning choice in round 2.
- **Boring:** rounds 3–4, where the same single enemy (b) stood on scrub and the squad took turns hitting it. The fight had little pressure, and the final kill came from the last unit to act.