<!-- player 3 | seed 709136009 | ok true | agent turns 32 | 64 s -->
## Result
- Reached round 12 of expedition 1 on Rustmoor, using about 43 of the 80 tool calls. No SESSION OVER.
- Ada extracted in round 9 with 0 kills. Brask and Cog were still alive on the map when I stopped, so the run never ended and no victory or materials result was reached.
- Killed 1 Blightling (Cog, round 5). Two other Blightlings were seen; one was dormant and never woken. The Brassback was never reached.
- No engine errors. Several illegal inputs were rejected with clear messages.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch` as suggested.
- Movement: `go` to caches and wrecks, `move` to adjacent hexes, an off-map `move 9 9` (rejected), and a batch with a blocked second `go`.
- Cache: `search` on a perk barrel (Ada, range 4→5) and a perk boiler (Cog).
- Rock mining: `mine` for minerals, twice.
- Wreck: `salvage` (Cog, +2 minerals).
- Combat: `attack` (ranged, distance 4 and 5), `play jab`, `play aim` + attack, `play brace`, `flank` (Cog flanked a Blightling, then jabbed it), `attack` at distance 6 (rejected correctly).
- Repair: Brask repaired itself twice (2 AP, +4 HP).
- Mutation: chose hide/plates/eye/claw/heart/regrow options as they came up.
- Extract: Ada extracted at the landing zone alone, to see the partial-extraction flow.
- Turn flow: several `end_turn` batches, including batches that ran through several units.
- Not tested: absorb, steam trap, climb, escape, harpoon, patch, springs, hire/buy, and the ship research beyond plating.

## What worked
- Batch actions ran cleanly and stopped at the right moments (AP run-out, enemy wake, mutation level).
- The HAND NOTE and "NOTE: 1 AP left; an attack costs 2" lines helped.
- Flank and aim were clear and fun: "flank +10", "aim +20" and the hit chance shown in every line made the choices easy to read.
- `repair` and the search rewards were straightforward.
- The THREATS line (who the Blightling will hit, and "(lethal)") was very useful.

## Problems
1. **My own mistake, round 3:** I sent `end_turn` for Brask while I meant to attack. Brask lost 3 AP and discarded `aim, jab`. The HAND NOTE was shown before the end, but I had not read it. Worth a confirm for `end_turn` when AP is unused and cards would be discarded.
2. **Salvage wastes cards:** Cog's `salvage` (round 4) took 1 AP and drew `patch, patch`, but Cog had 0 AP left. Both cards were discarded at end of turn unused, and Brask (6/10 HP, adjacent) could not use them either. The state does not warn that new cards cannot be played this turn.
3. **Conflicting signs:** In round 9, FAR SIGN said "Brask senses a trace to the NE, 7–9 hexes" while APEX SIGN said "the Brassback is to the NW of Brask, 10–12 hexes". A player cannot tell which is the apex.
4. **Boiler perk:** `mutate`/perk boiler gave "-2 speed at once" but "+1 AP from next turn". Cog showed `AP -/4` and speed 2 immediately, so the speed drop is harsh and easy to miss. The perk text should say when the drop applies.
5. **Blight clock:** Units with no kills still gained mutation every round (Brask went 0→7 by round 12 with no kills). Cog reached "turns in 6 rounds". There is no pressure to move, so idle play is punished only by the clock, and the first real fight came in round 3.
6. **Extract text:** `extract` says "The Brassback is alive (RETREAT (not a win) if the run ended now)", but the state does not say what happens to the squad's materials when only some units leave. The 4 minerals and 1 bio stayed listed, with no clear status.
7. **Cog mutation text:** "reaches mutation level 3 ... all 3 bonus levels reached, 1 bonus to choose" is hard to parse.
8. **Mutation log wording:** "(each mutation level, with any bonus: its hits now ignore 1 carapace point of the apex)" appears on every level for Cog, Ada and Brask, though no piercer was researched. This looks wrong or at least confusing.

## Balance
- **Blightling:** 12 HP, 4 damage, 75% to hit, speed 5. It hit Brask (bulwark, 10 HP) twice in a row (10→6→2). Damage is high for a 10-HP mech and makes the bulwark feel fragile.
- **Player hit rates:** 75–85% with flank or aim. Combat is easy; the Blightling died after 5 attacks by three units.
- **Never used by me:** escape, springs, seismograph, piercer, absorb, trap. The trap and escape would be useful to see.
- **Ship:** a 3-mineral pilot or a 6-mineral rampart was out of reach after the opening (only 4 minerals).

## Fun
- Flanking and then jabbing a hunting Blightling to kill it was the most satisfying moment (round 3–5).
- Searching caches for perks was a nice choice (range +1 vs. AP +1).
- Watching the blight clock tick and mutation levels pop up made the squad feel alive.
- Idle rounds were boring: no enemy came in sight for rounds 6–12 while the squad waited for the apex, and the map offered little to do besides `end_turn`.