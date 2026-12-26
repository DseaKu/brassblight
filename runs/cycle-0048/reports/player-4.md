<!-- player 4 | seed 835772596 | ok true | agent turns 43 | 108 s -->
## Result
- Expedition 1 on Rustmoor ended in **RETREAT in round 19**. Cog extracted, and the Brassback was still alive (28 HP at start, 12 HP at the end).
- Ada turned into an enemy in round 18. Brask died in round 19.
- Materials carried home: minerals 4, bio 1. Ship stock after the run: minerals 4, bio 3.
- I used about 47 of the 80 tool calls. I stopped on the ship after expedition 1 and did not start expedition 2.
- No crashes or internal errors. Every rejected action came back with a clear message.

## What I tried
- Ship: `analyse minerals`, `research plating`, `fit plating 1`. A batch that included `research seismograph` was rejected because the stock had already been spent. That was my ordering error, and the message named the cost.
- Movement: `go` to a cache, `march` toward a hex, `move`, `mine` a rock, and `move 9 9` (off-map, rejected).
- Caches: `search` on the boiler cache (Ada got +1 max AP and -2 speed). `search` on the trap cache (Brask got trap x3). I did not get to use the traps.
- Mutations: chose bonuses on all three units at levels 1, 2 and 3 (eye, plates, claw, hide, regrow).
- Fights: `attack` with `play aim` (95% hits when aimed and flanked). Blightling kill by Ada and Cog. Hit on Brassback from range 4 (75%, carapace ignored at mutation level 3).
- Turn flow: batches of `end_turn`, a `search` + `mine` turn, and `extract` at the landing zone.
- Brask's `play brace` before a Brassback attack; Cog's `move` + `extract` in the same batch.

## What worked
- The batch rules are clear. Batches stop on enemy wake-ups, HP loss, mutation-level changes and turn ends, as described.
- Hit-chance breakdowns are very useful. Example: `attack 10` showed "95% (base 75, flank +10, distance -10, aim +20, mutation +10)".
- HAND NOTE and NOTE lines warn before a turn ends with cards that would be discarded.
- "carapace 1 ignored: Ada has mutation level 3" explains the carapace math well.
- Extraction works: Cog's `move 0 3; move 0 2; extract` banked materials after a RETREAT.
- Map and sign text is clear. Tracks and the APEX SIGN gave a usable direction.

## Problems
1. **The blight clock leaves almost no hunt time.** Blight starts at round 6 and rises 1 per round. In this run Ada went from mutation 0 to 15 by round 18. The Brassback was found about round 5 at distance 7–9 and took until round 16 to reach. There was no way to finish it in time.
2. **Turn-to-turn wording on turning is unclear.** In round 18 the state said Ada "turns in this round (... turns at the start of its next turn)". She then turned before acting. The BLIGHT WARNING said "needs 1 turn to reach the landing zone", but nothing said the unit can't act at all after the turn starts.
3. **Discarded cards feel punishing.** Brask's `brace, jab` were lost in round 12 because a Blightling was "awake, 5 hexes away". Cog and Ada also lost unused `aim` cards. The HAND NOTE helps, but the 6-hex rule is easy to miss.
4. **Mismatched distance helper.** My own manual distance estimates were wrong twice (e.g. "distance 5" when I expected 4). The `attack` rejection message did state the real distance, so the rule is fine. Still, the rejection could also say what hex is needed.
5. **Boiler perk speed.** The UNITS line shows `speed 3` right after the search, and turn order changed. Nothing said that this would also reduce the unit's place in the turn order until the next round.
6. **Dormant enemies stay hidden.** Only 2 of 7 Blightlings were seen in 19 rounds. With the turn order listed as "unknown enemy", the squad never knew where most enemies were.

## Balance
- **Brassback too strong for the time limit.** 6 damage at 75% killed Brask (14 HP) in one hit when braced and flanked. It also roams far (over 8 hexes) for many rounds.
- **Mutation carapace bypass is strong.** A mutation-3 unit ignores the full carapace of 1. Combined with aim (+20), Ada and Brask hit for 4 on the Brassback at 75–95%.
- **Blightling f** (12 HP, 4 damage, speed 2) was an even match for a tinker at 75%. Its speed 2 made it easy to kite.
- **Blightling a** has speed 6, which is much faster than the others. I never saw it move, so this is unverified.
- **Traps** were never triggered; they felt unused. The trap cache was 4 hexes from the landing zone.
- **Never used:** escape, springs, lens, piston, piercer (not researched), seismograph (not bought), and the surge and barrel caches.

## Fun
- Good: the Blightling kill by Ada (aim, then a 4-damage hit at 85%, plus a bio drop) and the cache searches gave clear rewards.
- Good: the moment Brask hit the Brassback at 95% and the Turned Ada attacks appeared in the threat list.
- Boring: rounds 1–5 were almost nothing but `end_turn`, because the squad waited for enemies to come and nothing did.
- Boring: the three units were spread out and moved one hex at a time through rounds 6–10 with little to do.
- Frustrating: losing Ada's last turn before she could move to the landing zone, and losing cards to enemies far away.