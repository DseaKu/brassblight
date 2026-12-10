<!-- player 2 | seed 134565266 | ok true | agent turns 42 | 61 s -->
## Result
- Reached round 5 and stopped at the tool-call limit, not at SESSION OVER. Blightling a and Blightling b are destroyed. Blightling c is alive at 3/8 HP on (0,-1). No squad unit has died: Ada 6/10, Brask 6/10, Cog 10/10.
- About 50 tool calls were used. No errors or rejected actions.

## What I tried
- Attack, aim, jab, brace, mine, move, climb (not reached), end_turn for every unit.
- Round 1: Ada attacked Blightling a (85%, hit) and played aim. The aim was wasted because she had no AP left. Cog played aim and attacked (95%, hit). Brask moved two hexes on scrub and jabbed a (95%, hit).
- Round 2: Ada killed a with a follow-up attack. Ada mined the rock at (0,-1) and got 1 mineral. Cog moved two hexes and played brace, with no attack. Brask attacked b (3 dmg) and jabbed it.
- Round 3: Ada played aim and attacked b from distance 3 (95%, hit). Cog jabbed b for the kill. Cog and Brask moved toward c.
- Rounds 4-5: Ada and Cog attacked c from a scrub hex. Results were 1 hit, 1 miss on Ada's jab, 1 miss on the attack, and one jab hit.
- Did not test: climb, illegal inputs, moving onto a rock or an occupied hex, and a unit with 0 AP trying to act.

## What worked
- Hit-chance breakdown shown in each action is clear and matched the results (flank, cover, distance, aim, height).
- Flank bonus from an adjacent ally was applied correctly (for example Brask's jab 95%).
- Enemy turn order and events were shown in full, and the log matched the state.
- Mining gave +1 mineral and turned the rock into scrub. The map updated correctly.

## Problems
- **Aim timing (round 1):** Ada spent 2 AP on an attack, then played aim with the 1 AP left. Aim had no attack to use, so the card was wasted, and the state did not warn about this. The card is only useful when you have AP left for an attack, and the UI does not show that.
- **Cog's hand (round 2):** Cog drew two brace cards and had no offensive card. Moving two hexes and playing brace used its whole turn with no attack. The move legal list does not tell you which cards you have left to use.
- **Attack vs jab:** A jab costs 1 AP for 1 damage, while an attack costs 2 AP for 3 damage. Units without a jab card cannot reach a flanked target cheaply. This is a reasonable tradeoff, but it is not explained anywhere.
- **Mine message:** The act result says "breaks into rubble" but the tool text says "scrub". Terminology mismatch.
- **Round 2 turn order:** Blightling a was removed from the turn order after it died, which is correct. But Blightling c's round-2 turn showed "moves to (0,-1)" with 0 AP but no attack, even though it was 3 hexes from Ada. Expected behaviour, but the event log does not show why it stopped.
- **Hit chance on the ridge:** Blightling c on ridge (1,-4) showed 30% to hit from Ada at distance 4 with "height -15". The rules say height +15 for attacker on ridge and -15 when the target is on a ridge and the attacker is not. That is consistent, but the result is harsh.
- **Ada's aim card lost:** Aim status "aimed" stayed on Ada through the whole turn with no clear expiry shown. It is cleared at turn end, which is fine, but the state does not say when.

## Balance
- Blightlings (8 HP, 2 damage) die in about 2 hits. Their attacks at 75% (or 50% on scrub) hit my squad for 2 each. The enemy was weaker than my squad overall.
- Aim is very strong when you have AP for an attack: it turned a 75% attack into 95%.
- Ada's range 4 hits distance-3 targets at 75-95% with flank. Very strong.
- Brask's jab (1 damage, 1 AP) was the most efficient use of AP in round 1 and 2.
- Brace on Cog felt weak; the enemy hit it only once in two rounds.

## Fun
- Coordinating the flank (two units next to the same target) turned a 75% hit into 95%. This was the most satisfying moment.
- Ada kiting from range 4 was fun.
- Round 3 felt fast: the squad cleared two enemies with almost no damage taken.
- The fight against c dragged. The ridge at (1,-4) gave it 30% to hit from range, and Ada and Cog missed several times at 50-70%. Repeated low-damage jabs were tedious.