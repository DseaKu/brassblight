<!-- player 1 | seed 862483760 | ok true | agent turns 38 | 95 s -->
## Result

- Expeditions: 2. Expedition 1 ended in RETREAT in round 9. Expedition 2 is still open (round 1, Ada at (-1, 3), Brask and Tilda on the landing zone). I stopped here to save tool calls.
- Actions: about 52 tool calls used. Attacks, jabs, aim, search, mine, absorb, mutate, trap, repair, extract, and seismograph-go were all used at least once.
- Errors: one rejected input (`move 5 5`, not adjacent, not seen). The message was clear. No crashes.
- Losses: Cog died in round 9 (Brassback hit, 5 damage after Scale Plates).

## What I tried

- Ship: analyse minerals, research plating, fit plating 1, launch. Later: research seismograph, fit plating 2.
- Movement: go to caches, move onto a pod, mine a rock, climb (not used).
- Combat: attack, jab, play aim then attack, attack then jab on the Brassback.
- Cards and items: play aim, play brace, play trap (Brask, three times), search for trap and barrel.
- Mutation: absorb a blight pod (Ada, round 2), choose plates, hide, eye, regrow.
- Recovery: repair (Cog, round 5, +4 HP).
- Ends: extract (Ada, Brask), end_turn, batch end_turn.
- Illegal input: one non-adjacent move.

## What worked

- Trap on the Brassback's path worked. Round 6: "The trap at (-2, 7) snaps: Brassback takes 6 damage."
- Kill on a Blightling gave +1 bio material and +2 mutation to the killer (round 4).
- Batch stops worked as documented (apex hunting, enemy wakes, unit HP loss).
- Retreat flow worked. Materials came home after two extracts. The stock updated and the roster showed the new recruit (Tilda) after Cog died.
- Seismograph gave the exact apex hex ("seismograph: at (-1, 9)"). `go -1 9` walked toward it.
- Hit chance lines showed each modifier (cover, distance, aim, carapace). This made choices easy.
- Scale Plates reduced an apex hit from 6 to 5, as shown in the log.

## Problems

1. **Aim with no target.** `play aim` with no enemy in range shows "[no target in range now: aim ends with this turn]". It is unclear if the card is wasted or kept. I did not test the result.
2. **Hand discard is easy to miss.** Many turns ended with "discards the unplayed hand". The HAND NOTE helps, but the rule (awake enemy within 6 hexes) is hard to track across turns.
3. **Blight starts early for the apex fight.** Blight rose from round 6. Ada reached mutation 6 by round 9 with no kills. The text says "turns in 19 rounds" but this does not show the real deadline for a fight.
4. **Trap does not stop an adjacent attack.** An enemy already next to a unit attacks without moving, so no trap triggers. The THREATS line says "[trap stops it]" only when the move is needed. This is correct but could be clearer in the rules text.
5. **Mutation level-up text.** "Cog reaches mutation level 1 (mutation 3 = blight 1 + 2 from kills + 0 from pods)" is clear. But the offer for Brask came up in round 8 with no action. The player may not expect a blight-only level-up.
6. **Brassback reach.** It moved 2 hexes and attacked in the same turn when it had AP. The THREATS line said "moves toward ... no attack" when a trap stopped it. When a unit was retreating, the threat line was accurate, but I could not check the full AP rule in time.
7. **Turn of extracted unit.** After Ada extracted in round 7, the message said "The Brassback is alive." The run did not end until all units were gone. This is correct but the name "RETREAT" at the end is easy to confuse with a win.

## Balance

- **Brassback too strong for the squad.** Carapace 1 cut our basic hits to 2 damage. The squad needed about 14 hits to kill it. Our three units did 3 to 4 hits in six rounds. Only the trap did big damage (6).
- **Units die fast.** The apex hit for 6 (5 with plates). A 10 HP mech died in two hits. Cog took 18 damage over the fight.
- **Blightling is weak.** One Blightling took four hits from three units to die. It hit back for 4 each turn.
- **Traps are strong.** A steam trap did 6 damage with no carapace. It is the best item in this prototype.
- **Aim is good.** +20 to hit made the difference on several attacks.
- **Never used:** escape, springs, piston, lens, harpoon (no wreck reached), surge (no cache reached), Sabeth, Agna, Corvin, and the Regrowth and Lens Eye bonuses (Brask had the offer only).

## Fun

- Interesting: the trap plus attack plan on the Brassback (rounds 5 to 6). The apex took trap damage, then the squad got three more hits.
- Interesting: the choice between absorbing a pod (power now, time lost) and waiting.
- Tense: Brask at 4 HP with a lethal threat. Retreat was the only safe move. That choice felt real.
- Boring: the early Blightling duel took four turns for one kill. Many rounds were just walking to caches.
- Boring: the Brassback sat still at the ridge while the squad walked in. The first 5 rounds had little pressure.