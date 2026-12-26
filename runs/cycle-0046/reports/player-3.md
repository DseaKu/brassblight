<!-- player 3 | seed 710950015 | ok true | agent turns 45 | 78 s -->
## Result
- Expedition 1 on Rustmoor ended in **VICTORY in round 12**. The Brassback died in round 11 and all three units extracted. The pay (3 minerals) and 2 apex parts went to the stock.
- About 53 tool calls used. Actions included roughly 30 expedition moves/attacks, 6 card plays, 4 searches/mines, 5 mutations, 3 extractions, and 2 ship actions.
- One rejected batch: `move 9 9` (off-map) was refused cleanly. A few other rejections were my own mistakes (wrong unit active, AP too low for an attack).

## What I tried
- Ship: analysed minerals, researched and fitted plating on Ada, then later researched seismograph and fitted plating on Brask.
- Movement: `go` toward caches, `move` to adjacent hexes, `flank` next to the apex, `climb` was listed but not used.
- Caches: searched a trap cache (got trap x3) and a perk barrel (range +1 on Cog).
- Traps: placed a steam trap at (3,1); it fired on the Brassback for 6 damage in round 8.
- Mining: mined a rock for +1 mineral.
- Cards: jab, aim, brace, and the trap item. Repeated `play aim` + `attack` combos for 85–95% hits.
- Combat: killed Blightling f (round 6) with three units. Killed the Brassback (round 11) with Brask, Ada and Cog across rounds 8–11.
- Mutations: took Thick Hide, Lens Eye, Brass Claw, Scale Plates, and offered-but-unused options.
- Repair: Brask repaired itself (+4, then +4 more from Thick Hide).
- Extraction: used `go` then `extract` in one batch for all three units.

## What worked
- Batching with `;` behaves as documented: batches stop when the turn ends, an enemy wakes, or an enemy comes into sight.
- Turn-end info is clear. "unplayed cards kept" vs. "discarded" lines and the HAND NOTE warned about discards ahead of time.
- THREATS lines were accurate. The trap prediction ("[trap at (3, 1) stops it]") matched the real trap trigger.
- Hit-chance breakdowns (base, cover, flank, distance, aim, mutation) made every shot easy to read.
- The RETURN hint gave the exact extraction order.
- Mutation level 1 arrived at blight 3, so the choice came early.

## Problems
1. **Hand discarded at end of turn when an awake enemy was in sight.** Round 3, Cog's aim and jab were discarded because Blightling f was awake nearby. Round 5, Ada's aim and jab were discarded the same way. The rule is visible in the state, but a player would not expect the draw to be lost.
2. **`end_turn` with a multi-unit batch can apply to the wrong unit.** In round 4 I wrote `end_turn; move 2 3; end_turn`. Ada ended, then `move 2 3` moved Cog and spent its AP. Batches run for whichever unit is active, so this is by design, but it is easy to misfire.
3. **Ada on the landing zone with 0 AP:** the state said "OPEN TURN ... use 'extract' or 'end_turn'". The hint is helpful, but the turn is shown as still active in the UNITS list, which is confusing.
4. **Mutation offer appears for the wrong reason:** Ada got a mutation choice at mutation level 1 at blight 3 (round 8). The text says "mutation 3 = blight 3 + 0 from kills + 0 from pods", which is correct but makes the level threshold look arbitrary.
5. **Ship roster line vs. unit state:** after hiring nothing, "max HP 13" for Ada and Brask showed up in the ship roster while the in-expedition max was different. Not wrong, but the values in ROSTER and in the expedition use different sources.
6. **Brassback hunting logic:** after `roams` it moved 1 hex per turn. The move text said "moves toward the squad up to (4,1), no attack [trap at (3,1) stops it]" — very clear and useful.
7. **Flank into an adjacent enemy:** `flank 3 2` said "already next to it: Ada [1]" and still worked. Worth a note: a flank that doesn't add a new adjacent hex still costs 1 AP.
8. **Jab damage shown as "1 damage"** — very low; jab is worth 1 AP for 1 damage, which makes it nearly useless against the apex.

## Balance
- **Brassback (apex):** tough. 28 HP with carapace 1 took 6 hits from 4 units across 4 rounds, and it hit Ada and Brask for 6 and 5 per turn. Without the trap it would have been a long fight.
- **Blightling (regular):** 12 HP, 4 damage, speed 2–3. Took 5 separate attacks (50–75% hit) to kill one. It hit Brask for 4 in rounds 3 and 5.
- **Trap item:** strong. 6 damage for 1 AP, and it stops the apex.
- **Aim (+20):** very strong. It turned 45% shots into 85–95%.
- **Jab:** weak. 1 damage per card, and the cards are discarded if no enemy is adjacent.
- **Lens Eye / Brass Claw (mutations):** clearly helpful for Cog (95% hit chance vs. the Brassback).
- **Blight pace:** blight rose by 1 per round from round 6. Cog reached mutation 11 by round 12 with only 2 kills, so units near a 15 threshold get little margin on a long fight.
- **Brask (bulwark):** took most of the damage (13 total) and was at 1 HP twice. Bulwark's brace felt weak next to its damage output.

## Fun
- **The trap-and-chase on the Brassback** (rounds 7–9) was the most interesting part: the apex walked into a trap, then into the squad's range, and the team focused it.
- **Flanking the apex** with a second unit (Brask) to get +10 to hit was satisfying to set up.
- **Cog's kills and mutations** (Lens Eye, then Brass Claw) gave a visible power jump.
- **Extraction batch** — three units walked to the landing zone and extracted in one call.
- **Dull stretch:** rounds 1–5 were mostly walking and waiting for enemies to come into sight. Movement cost (3 steps per unit per turn) made exploring slow.