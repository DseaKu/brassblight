<!-- player 4 | seed 52208707 | ok true | agent turns 39 | 53 s -->
## Result
- Played rounds 1 through 4 and used all 50 tool calls. The session was not reported as over; I stopped because the call budget ran out.
- Enemies: Blightling a destroyed (round 3) and Blightling c destroyed (round 4). Blightling b survived at 8/12 HP.
- Squad: Ada 10/10, Brask 4/10 (braced), Cog 4/10 (braced). No squad unit was lost.
- No errors from the game. One rejected input (`move 5 5`) returned a clear message.

## What I tried
- Aim then attack (Ada, round 1): aim + attack at 50% from distance 3 on scrub. Missed.
- Mine a rock (Cog, round 1): gave +1 mineral; the tile became scrub.
- Jab (Brask, round 1): 1 AP, 50% on scrub, hit for 1.
- Multi-step move then jab (Brask, round 1): walked two hexes to reach an enemy, then jabbed.
- Flank (Cog round 2, Brask round 2, Cog round 3): each flank cost 1 AP and gave +20 to hit on the following attack. This worked every time.
- Focus fire with flank plus attack (round 2 and 3): Blightling a went 12 → 9 → 6 → 3 → 0 across Ada, Cog and Brask.
- Brace on a low-HP unit (Cog round 4, Brask round 4): the enemy's next attack showed 55% instead of 75%.
- Illegal move off the map (`move 5 5`): rejected with a clear message.
- Enemy behavior: Blightlings climbed a ridge (b, round 1), flanked each other (round 2 onward), and walked into melee.

## What worked
- THREATS output is very useful. It shows the target, the step, and the hit chance including flank and brace.
- The flank tool is clear. Its text names the ally that makes the flank valid.
- Flank plus attack makes a strong turn: 95% hit chance for 1 AP plus 2 AP.
- Turn order is shown each round and matches the events.
- Shuffle messages ("Ada shuffles 6 discarded cards") make the deck cycle easy to follow.

## Problems
- **Unplayed cards waste AP and cards.** Several times a unit had 0 AP left while holding a card it could not play. Examples: Cog's hand of aim, aim was discarded at end of round 2 (`Cog discards the unplayed hand: aim, aim`). Brask's brace, brace was discarded in round 2. Ada's aim was discarded in round 4. Units often ended turns with 1–2 AP unused.
- **Aim is spent even when the attack misses.** Round 1: `play aim` then `attack 4` at 50%, roll 73, MISS. Nothing in the UI warns that a card's bonus is lost on a miss, which is fine, but the 1-AP cost on a 50% shot felt punishing.
- **Wording mismatch.** The mine result says the rock "breaks into rubble", but the action text and legend call it scrub.
- **The attack list hides the AP cost of the bonus.** `attack 4` is listed as AP 2 even after aim. The aim cost is only visible from the earlier `play aim` line.
- **Threat text is inconsistent after a brace.** Round 4: Blightling b's threat line says it will attack Brask "75%" and lists Cog at "55% (brace -20)". Brask also had brace, but its own line doesn't show the -20. This is confusing when two targets are both braced.
- **Hit chance on flanked enemy attacks.** Round 2: Blightling b hit Brask at 95% because of an enemy flank. The squad has no way to see the flank cause before it happens except in THREATS, which I found helpful.

## Balance
- **Enemy flanking is too strong.** Enemies flank each other and reach 95% against Brask and Cog in rounds 2–3. Brask and Cog lost 6 HP each from enemy hits at 95%.
- **Our flanks are also very strong.** 95% hits for 3 damage made enemies die in about 3 turns. The squad clearly wins fights that start with flanks.
- **Blightlings at 12 HP and 3 damage feel tanky.** Killing one took about 4 hits of 3 damage.
- **Range 4 Ada at distance 3 on scrub is almost useless.** It showed 30% in round 1. At distance 3 on plain with aim it was 70–85% in round 3–4, so the cover and distance penalties dominate.
- **Mineral has no use yet.** The tally hit 1 and stayed there; nothing spent it.
- **Brace is strong on low-HP units.** It moved the enemy hit chance from 75% to 55%.

## Fun
- **Interesting:** the flank chain. Cog flanked and hit, Brask flanked and hit, Ada hit, and an enemy died in one round. Positioning matters.
- **Interesting:** enemies closing in on the squad's two lines. Blightling b's climb onto the ridge and its flank on Brask in round 2 made the fight tense.
- **Boring:** rounds where a unit had 0 AP and only pressed end_turn. Brask and Cog spent several rounds with nothing to do after one or two actions.
- **Boring:** several turns where the only available choice was the same attack. There were few meaningful decisions beyond "flank, then attack".
- **Not tested:** climbing by the squad, the 3-AP full-combo on a ridge, mining more than one rock, victory and defeat screens, and enemies on a ridge attacking.