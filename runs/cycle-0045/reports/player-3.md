<!-- player 3 | seed 900481849 | ok true | agent turns 44 | 94 s -->
## Result
Expedition 1 on Rustmoor ended in **VICTORY in round 11**. The Brassback died in round 10 (Brask's jab for the final point), and Ada, Cog and Brask all extracted. Pay was 3 minerals, and the run brought home 2 apex parts. Iron Reach unlocked. I used about 64 of 80 tool calls. There were no crashes or SESSION OVER. Rejected inputs were: `move 5 5` (not adjacent, unseen), `research escape` (no minerals left after plating), `play aim` with no aim card in hand, and a `go` onto a hex the unit already stood on. Every rejection message was clear.

## What I tried
- **Ship:** `analyse minerals; research plating; fit plating 1` as the opener. Ada got plating, so her max HP went from 10 to 13.
- **Movement:** multi-step `go` toward caches and wrecks, `mine` on adjacent rock (+1 mineral each), `move` with absolute targets, and the stop when a unit runs out of AP.
- **Caches and pods:** `search` at the surge cache (Ada) and the trap cache (Cog), then `play surge` (net +1 AP, confirmed) and `play trap` twice.
- **Combat:** `play aim` + `attack`, `jab`, `play brace`, `flank` (previewed only), ranged `attack` at distance 4 with the strider, and `attack` + `jab` combos.
- **Mutation:** chose claw, eye, hide, plates and heart/regrow offers.
- **Extraction:** `extract` in a batch, including the "go onto L then extract" path.
- **Not tried:** lens, piston, piercer, springs, escape, seismograph, hire, buy, absorb, repair, salvage, flank as an action, and the Fume Fen planet.

## What worked
- The BATCH STOP logic was dependable. It stopped on wakes ("enemy woke"), on a unit reaching a mutation level, and when the Brassback came into sight.
- The `[wakes Blightling b]` tag on a move appeared before I committed, and the move did wake it as warned.
- The THREATS line previewed the Brassback's move and the trap stop, and it updated correctly after my trap placement.
- The trap did what it says: the Brassback took 6 damage on entering (1,0)'s neighbour, 28 → 22.
- Distance penalty and mutation bonus were both shown in the hit-chance text (e.g. `distance -30, mutation +10`), so ranged attacks were legible.
- The RETURN hint at the end of the run ("go 0 -1; extract; extract") was exactly what was needed.

## Problems
1. **Threat preview changed after my move, with no note.** In round 7 the preview said the Brassback would "move to (1,0), then attack Cog". After Cog placed a trap, it became "attack Brask" and the Brassback attacked Brask without moving. This is probably correct, but the preview does not say why it changed.
2. **Hand discard is easy to miss.** Ada's `aim` and Brask's `brace` were discarded at turn end several times. The HAND NOTE warned each time, but a card you did not play costs you its value silently in the round summary.
3. **Trap wording.** The trap text says "completes a move to this hex or next to it". In round 7 the Brassback stood next to the trap and attacked without moving, so the trap did nothing. The rule is right, but the trap "stops it" preview only helps when the enemy has to move.
4. **Minor output noise.** When `go 0 1` reached its target after an earlier step, the error said "Cog already stands on (0,1)". That is correct but reads like a failure. Also, `end_turn` after a turn that had already ended by itself showed "Not run" as if it had failed.
5. **Mutation after extraction.** Brask's round-10 mutation offer (claw/plates/heart) came after the Brassback died and Brask was about to leave. Its choice had no effect on the ship. The mutation text does say mutations don't carry over, but the offer still asks you to choose.
6. **Hidden enemies.** The state says 6 Blightlings lurk, and only two (b and f) ever woke. The other five were never seen. That is fine, but a player cannot tell whether the rest of the map is empty or simply far away.

## Balance
- **Brassback is very hard without mutation.** Base damage is 3 minus carapace 1, so every squad hit does 2. Mutation level 1 (at mutation 3, reached by round 8) was what made the kill possible. Before that, the apex was out of reach of the squad's damage.
- **Brask (bulwark) is too fragile vs the apex.** One hit (6) takes 10 HP to 4. It took two Brassback hits in the whole fight, but both were on Brask, and the second put it at 4.
- **Ada (strider, range 4) carried the fight.** Ranged `attack` from distance 4 to the apex is safe, since the apex has range 1. Aim + attack did the most damage per AP in the run.
- **Cog's trap** did 6 damage to the apex and was worth more than a full attack.
- **Blightlings were weak.** Ada's `aim` + `attack` kills them in one or two turns, and 4 dmg hits from a blightling missed twice at 50% in cover.
- **Never used:** lens, piston, piercer, springs, escape, seismograph, the Fume Fen planet, and all hires and buys. I could not test them within the call budget.

## Fun
- **Fun:** the Brassback chase. The trap, the ranged hits, the 6-damage hit on Brask and the close finish with two units at 4 and 8 HP made the last four rounds tense.
- **Fun:** mutation levels turn a grind into a real choice. Ada's claw and eye made her the star, and the kills gave 2 extra mutation each, so the choice of kills mattered.
- **Boring:** rounds 1–4 were mostly walking to caches and wrecks, with little contact. Only two Blightlings ever met the squad.
- **Frustrating:** the round-7 turn, where Cog's trap was placed right next to the Brassback and did nothing, and Brask had to take a hit to keep the apex in range.