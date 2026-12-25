<!-- player 3 | seed 126500007 | ok true | agent turns 43 | 88 s -->
## Result
- Ran expedition 1 on Rustmoor to round 14. Outcome: RETREAT, not a win. Brask extracted in round 9, Ada extracted in round 14, and Cog died in round 11 (Blightling/Brassback attacks). The Brassback survived at 16/28 HP.
- Ship: analysed minerals, researched plating and fitted it to Ada. Ship stock ended at minerals 4, bio 5.
- About 57 of 80 tool calls used. No SESSION OVER message. No tool errors except three deliberately illegal inputs, which were rejected cleanly.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Illegal moves: `move 5 5` (not adjacent, rejected with a clear reason), `go 4 -1` on a ridge (rejected, told me to walk next to it and `climb`).
- Movement, `go` to caches and pods, `move` batches, and `flank 4 3` to get the +10 flank bonus.
- Attacks: `attack`, `play aim` then `attack`, `play jab`, `play brace`, `play aim; attack` on the apex.
- Mining rocks with `mine`, `search` on a supply cache (got trap x3 and +4 HP), `absorb` on a blight pod (+3 mutation, +1 bio), `mutate` choices (hide, eye, claw, regrow, plates), `repair` (+4 HP, worked while only dormant enemies were in sight), `play trap` (worked, see below), `extract` (Brask, then Ada from a landing-zone hex).
- Not tested: `climb`, `escape`, `play leap`, `play harpoon`, `salvage`, `play surge`, `play patch`, and all ship purchases other than the first line.

## What worked
- The steam trap: Ada placed `play trap 3 -2` next to the Brassback. In round 13 the Brassback moved to (4,-2), next to the trap, and took 6 damage ("The trap at (3, -2) snaps"). It ended the apex's turn, as documented.
- Extraction when losing: Ada moved three hexes onto L and extracted with 2 HP. The RETREAT message clearly said materials came home, and the ship received them.
- Enemy-wake warnings (`[wakes Blightling b]`) and the batch-stop behaviour were helpful and predictable.
- Hit-chance text was detailed: "75% to hit (base 75, flank +10, distance -30, aim +20)". It made decisions easy.
- The threat lines ("will attack Cog: 85%, 6 damage (lethal)") were accurate every time.

## Problems
- **Undocumented mutation passive.** At mutation level 1 the hit text says "carapace 1 ignored: Brask has mutation level 1", but the offer lists only claw, eye and heart. The carapace-ignore effect of a level is never listed in the offer or the level-up message.
- **Aim wording.** `play aim` with no target shows "[no target in range now: aim ends with this turn]". It is unclear whether the card is spent and whether it has any effect.
- **Hand discard rule is inconsistent.** The end-turn text says "unplayed cards kept" in some turns and "discarded" in others. The difference depends on whether an awake enemy was within 6 hexes at the start of the turn. The HAND NOTE says this, but the discard happens with no visible reason at the time of the action.
- **Draw pile at 0.** Ada showed "draw pile 0, discard 4" and drew normally after the next reshuffle message. This is fine, but the state does not say a reshuffle is coming.
- **Open turn on L.** After Brask spent its last AP on the landing zone, the line "OPEN TURN... stays open for 'extract'" appeared even though `end_turn` worked. It is confusing whether to extract or end the turn.
- **Losing the mutation level-up is hard to track.** "mutation 6 = blight 3 + 0 from kills + 3 from pods" is useful, but the overall rule that a unit turns into an enemy at 15 gets no per-unit countdown in the action list. The "turns in N rounds" text in the UNITS list was the only clue.
- **Trap placement.** `play trap 3 -2` was legal while the apex stood next to that hex. I could not tell whether a trap triggers on an enemy that is already adjacent, since it was not tested.
- **Ship.** The Cog-to-Tilda replacement message was clear. I did not check the market or the pilots.

## Balance
- **Brassback is far too strong for a starter squad.** It has 28 HP and carapace 1. My squad's basic hits did 2 damage after carapace, and it hit for 5–6 at 75–85%. The squad could not kill it in 14 rounds. Only the trap (6 damage, which ignores carapace) did real work.
- **Blightlings hit very hard.** Enemies on ridges got +15 to hit ("90% to hit, height +15"), and flanks added +10. Cog was killed by a Brassback flank at 85%.
- **Mutation pressure comes too fast.** Ada reached mutation 15 in about 13 rounds with just two kills and one pod. The blight rise from round 6 on looked fine, but kills add +2 each, so an active unit turns into an enemy within the expedition.
- **Brass Claw, Scale Plates, Lens Eye.** The mutation bonuses were all useful, but Lens Eye (+10 to hit) mattered most.
- **Never used:** escape, leap, harpoon, salvage, surge, patch, climb (I didn't try it, so "never used" is about the squad, not the rules).

## Fun
- The first kill on Blightling f, with Ada's aim, Brask's pod absorb and jab, and Cog's mining, felt like a real team turn.
- Choosing between extracting Brask and fighting on was the best decision point. Extracting banked the materials.
- The steam trap flipped the fight for a turn. A placed trap that hits an apex for 6 is the most satisfying moment in the prototype.
- The worst moments: Brask at 4 HP on the landing zone with the apex adjacent, and Cog going from 10 to 0 in two turns with no way to escape. No escape device was fitted, so there was no way out except extraction.