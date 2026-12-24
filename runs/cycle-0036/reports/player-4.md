<!-- player 4 | seed 654517521 | ok true | agent turns 47 | 95 s -->
## Result

- Rounds played: 11. One expedition on Rustmoor ended in RETREAT. Ada extracted in round 9. Brask and Cog extracted in rounds 9 and 11. The Brassback stayed alive at 17/28 HP.
- Actions: about 60 tool calls. Done: analyse, research, fit, moves, go, mine, search (all 4 caches), trap placement, surge, brace, aim, jab, attack, flank, climb, mutate, extract.
- Errors: 3 batches were rejected with clear messages ("move 9 9" off map, "attack 4" with no such unit in sight, "go 3 1" on rock). Nothing crashed.
- Not tested: repair, hiring pilots, ship upgrades beyond plating, lens, piston, piercer.

## What I tried

- Ship: analyse minerals, research plating, fit plating 1, launch.
- Exploration: I used go to reach caches. Ada took the perk boiler, the surge item and the trap cache. Brask took the perk barrel. Cog took the trap cache.
- Mines: mine on rock for +1 mineral (Ada, Brask).
- Turn order: I tested the batch stop rules and the open-turn rule on a landing-zone hex.
- Combat: Ada fought the Brassback from a ridge (climb 0 -4). I used surge, aim, brace, jab and attack. Brask and Cog fought Blightlings. Cog used flank 4 2 and jab. Cog placed steam traps.
- Kills: Cog killed Blightling b (round 9). The kill gave 1 bio material and +2 mutation.
- Mutations: I chose hide (Ada), regrow (Brask), claw and plates (Cog).

## What worked

- The ridge bonus works as stated. Ada's hit chance vs. the Brassback rose from 50% (plain) to 80% (ridge) at range 2.
- Surge works. "play surge" gave +2 AP and the batch ran two attacks after it.
- Steam trap works. In round 9 Blightling e moved to (3, 3) and took 6 damage. The trap stopped its move.
- Flank works. Cog's flank 4 2 gave +10 to hit, and the jab hit at 85%.
- Regrow works. Brask went from 2 HP to 3 HP at the start of round 9.
- Extract works. Each extract kept the unit's mech and upgrades.
- Hand discards are shown in the END-OF-TURN note before the turn ends.
- Threat lines were accurate. Every predicted hit chance matched the result.

## Problems

1. **Boiler speed text.** Search of the boiler cache (round 2) says "-2 speed from the next round on". Ada's speed showed 3 in the same round (was 5). The text and the state do not agree.
2. **Mutation source is unclear.** Ada gained mutation with no kills: 0 → 1 (round 6), 2 (round 7), 3 (round 8). Ada only attacked and surged. The rules text says "blight + 2 per own kill" but does not say what gives mutation without kills.
3. **Cog level 2 text is unclear.** After the kill, the event says "its hits already ignore the full carapace". Level 1 says "each level ignores 1 carapace point". The meaning of "full" is not clear.
4. **Mutation counters are confusing.** The unit line shows "mutation 3/15, level 1, next at 6". The bonus offer appears at level 1, but the counter and the level text do not match. A short label for each would help.
5. **Missed hint.** The actions list for Brask showed "jab 5" as legal, but I did not use it before ending the turn. The hand was then discarded. A reminder of unused cards is in the END note, but it came too late for me.
6. **Trap at (-2, 5) never triggered.** No enemy passed it. The state shows it with no warning. This is expected, but the player cannot see its value.
7. **Brassback sight.** The Brassback stopped my "go" batch with "starts hunting". This is useful. But the APEX SIGN line did not show the Brassback's position until it was 4-6 hexes away.

## Balance

- **Brassback too strong for the start squad.** 28 HP, 6 damage at 75%, and carapace 1. Ada took two hits of 6. Three units dealt about 11 damage in 9 rounds. Only Ada's ridge attacks and surge made progress.
- **Blightlings strong.** 4 damage at 75% hits 10-HP mechs hard. Brask went from 10 to 2 HP in two enemy turns.
- **Steam trap strong.** 6 damage for 1 AP. It stopped Blightling e in round 9.
- **Boiler strong.** +1 AP for a 2-speed loss. Ada used all 4 AP every turn.
- **Surge strong.** +2 AP for 1 AP. It gave Ada 4 attacks in one turn.
- **Thick Hide (mutation) strong.** +4 max HP and +4 HP at once. It saved Ada for one more turn.
- **Never used:** lens, piston, piercer (no bio research), repair, hired pilots, the rampart and ripper mechs.

## Fun

- **Interesting:** the ridge fight. The hit chance rose, and the Brassback missed twice in a row. The Brassback then hit Ada hard.
- **Interesting:** Cog's flank and jab, then the kill on Blightling b.
- **Interesting:** the trap that stopped Blightling e.
- **Boring:** rounds 1–3. No enemies were in sight. I moved units only to reach caches. The map has long empty stretches.
- **Frustrating:** the Brassback's 75% hits. Ada had to leave with 5 HP. The RETREAT gave only 2 minerals and 1 bio material. The run cost 11 rounds and gave little reward.