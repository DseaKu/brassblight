<!-- player 4 | seed 549130955 | ok true | agent turns 43 | 98 s -->
## Result

- Expedition 1 (Rustmoor): RETREAT in round 8. Ada and Brask extracted. Cog died in round 8. The Brassback was never reached and stayed alive.
- Materials carried home: 5 minerals, 3 bio material. Ship stock after the run: 5 minerals, 5 bio material.
- Expedition 2 (Rustmoor) is still running. I stopped at about 57 of 80 tool calls. Ada is at 13/13 HP, Brask at 13/13, Tilda at 10/10.
- No errors from the game. Several illegal inputs were rejected with clear messages.

## What I tried

- Ship: analyse minerals, research plating, fit plating, launch. Later research seismograph and fit plating on Brask.
- Movement: move, go to a hex, go to a cache, go to a wreck, go to a pod, climb onto a ridge.
- Terrain: mine a rock (Ada and Cog).
- Wreck: salvage (Cog, round 3). Got 2 cards and 2 minerals.
- Caches: search for a perk boiler, a surge item, and a perk barrel.
- Pods: absorb (Ada round 3, Brask round 3). Mutation choice with claw, eye, plates, hide.
- Cards: aim, brace, jab, surge, patch (not played), repair.
- Combat: attack, jab, aim plus attack, surge plus two attacks (a kill).
- Extract: Ada extracted early in round 8. Brask extracted after it, which ended the run.
- Illegal inputs: a move to a hex that is not adjacent, play aim with no enemy, absorb on a pod that is not under the unit, mutate for a unit without an open offer.

## What worked

- Hit chance text lists each modifier. Example, round 5: "70% to hit (base 75, height -15, distance -10, aim +20)".
- Surge works as described. Round 6: AP went from 3 to 4 after play surge. Two attacks killed Blightling e (12 HP, 4 damage each).
- Kill and mutation: the kill added +2 mutation to Ada. The mutation offer appeared at level 2.
- Hand notes warned before the end of the turn. Example, round 4: "at end of turn these cards would be discarded: aim, aim".
- Open turn on a landing-zone hex: the text said that the turn stays open for extract. Clear.
- Seismograph (ship upgrade) gave the exact apex hex in the APEX SIGN line: "seismograph: at (1, -10)".
- Barrel perk raised Cog's range from 1 to 2 in the UNITS line.
- Brask's boiler perk gave AP 4 and cut speed from 3 to 1 at once. Shown in the state.
- Retreat result: the text listed the materials carried home and the lost unit.

## Problems

1. Round 8, Cog: "Cog reaches mutation level 1 ... Choose: mutate hide, claw, eye" was logged. The next event was "Cog is destroyed" in the same round. The unit got a bonus offer that it could never use. Unclear order of events.
2. Round 1, Tilda: "play aim" with no enemy in sight was rejected, which is correct. But on Brask's round-3 hand, "play aim" with no target was accepted and printed "[no target in range now: aim ends with this turn]". The card is then wasted. The rule is unclear: the actions list shows aim as legal with no enemy in sight.
3. Mutation offers only work in the unit's own turn. Round 4: "mutate eye" for Brask was rejected while Ada was active. The message is clear, but the state does not show that offers wait until the unit's turn.
4. Discarded cards: Cog kept two "patch" cards through round 4, then discarded both at the end of round 5 without using them. Cog was never damaged while holding them. The player has no way to save a card for later. The HAND NOTE helps, but it is easy to miss.
5. The seismograph hex changes each round (round 1: (1,-10), then (0,-10)). The text does not say that the apex moves. A player may think the hex is fixed.
6. Ada's max HP showed 13 after the RETREAT and 17 during the run (Thick Hide). The ship text explains that mutation does not carry over, but the ship roster does not mention it.
7. The "go" command stopped with an error-free message when an enemy came into sight. Some stops were silent in the batch (for example, "BATCH STOPPED after 1 of 2" with no reason for the second action). The reasons were clear in most cases, though.

## Balance

- Blightling (12 HP, 4 damage, 75% to hit on plain) is strong against 10 HP mechs. Cog (tinker, 10 HP) died in two rounds to two Blightlings. Cog hit only 1 of 4 attacks at 75%.
- Too strong: surge plus two attacks gave a kill in one turn. Repair (4 HP for 2 AP) and absorbed pods (+3 mutation, +1 bio) gave good value.
- Too weak: patch cards from a wreck were not used in my run. They need a damaged unit next to the holder.
- Never used: escape device, springs, piercer, trap cache (found but not searched), Sabeth repair (6 HP), new mechs in the market.
- Brassback was never reached in 8 rounds. The distance (7-12 hexes) and the Blightlings made the apex hunt slow.

## Fun

- Interesting: the round-6 surge kill. Two attacks took a Blightling from 8 HP to 0.
- Interesting: the chain of waking. Moving within 4 hexes of a dormant Blightling woke it. Two more woke and hunted Cog.
- Interesting: the absorb choice. Ada got claw at mutation 3 with one pod. The power is clear, and the time cost is visible.
- Boring: many rounds where the squad only walked to caches and wrecks. No enemy in sight for most of rounds 1-3.
- Boring: the Brassback never came into play in my run. The Blightlings filled every fight.