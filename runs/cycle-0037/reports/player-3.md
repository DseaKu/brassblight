<!-- player 3 | seed 147018307 | ok true | agent turns 42 | 95 s -->
## Result

- Played 1 expedition on Rustmoor, ending in DEFEAT in round 13.
- Ship phase: researched and fitted plating, then launched.
- About 52 tool calls used. The session is not over. Expedition 2 is ready on the ship.
- No tool errors, except my own deliberate illegal inputs (all rejected with clear text).
- Not tested: repair, search (caches), trap, escape, extract, climb, harpoon/wreck salvage, buy/hire on the ship, Sabeth, Agna, Corvin.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Illegal move `move 5 5` (out of reach, unseen). Rejected with a clear message.
- Multi-unit batches: `go`, `end_turn`, `play jab 8; play jab 8`, `play aim; attack 8`, `play brace; attack 8`, `mine 3 0; play brace`.
- Flank move on Blightling e (`flank -3 3` was offered).
- Attacks at range 1 to 4, jabs, aim combos, and brace.
- Mutation choices at levels 1, 2 and 3.
- Kills on Blightlings d and e. Attacks on the Brassback at range 1 to 4.

## What worked

- The action list shows costs, hit chances and modifiers clearly (for example "55% to hit (base 75, flank +10, distance -20)").
- Batched actions stop at the right points (new enemy in sight, unit reaches a mutation level).
- Hit chance breakdowns make the rules easy to check.
- Rejected actions name the reason ("has not been seen yet", "not adjacent (distance 2)").
- Mining a rock gives +1 mineral at once.
- The defeat summary and ship recruit messages are clear.

## Problems

1. **Observe output is too long.** Each call repeats the full rule text (about 8 000 tokens). The useful state is hard to find.
2. **Aim is wasted with no target.** Brask played `aim` with an enemy 2 hexes away and no attack in reach. The card went to the discard pile. The text only said "[no target in range now: aim ends with this turn]" after the play. It should block the play or warn before.
3. **Unclear mutation text.** Round 7: "Ada reaches mutation level 2 (carapace 1: ignored since level 1)". The phrase is confusing. It is not clear what changes for the player.
4. **Mutation level shown twice.** Ada showed "mutation 6/15" and then "level 3, all 3 bonus levels reached" at mutation 9. The wording "next at 9" and "all bonus levels reached" is not clear.
5. **Brassback carapace text is hard to read.** "carapace 1 ignored: Ada has mutation level 3" appears on hits, but the damage numbers do not show the carapace reduction clearly.
6. **Hand discard rule is hard to follow.** The hand is kept or discarded at end of turn depending on enemies within 6 hexes, at the start of the turn, or with fewer than 2 AP. Several times my cards were discarded and I did not expect it. A single clear line would help.
7. **Trap, search and dormant rules.** The Blightling c "dormant" state is shown only in THREATS. It wakes when I came within 4 hexes, which was not obvious until it happened.
8. **Blight timer is not visible enough.** Ada showed "turns in 19 rounds" at the start. The number did not match the blight count shown in the first line. It is not clear which one is the real timer.
9. **Cog death.** Cog died from one hit at 2 HP. The message "Cog is destroyed" is clear. There is no warning that a 2 HP unit can die from a 75% hit that is already in THREATS. I had the threat in view and still lost it.

## Balance

- **Brassback too strong for early squad.** It has 28 HP and carapace 1. It hit for 5 and 6 damage, with 85% chance when flanked. It killed Brask in one hit at 4 HP and Ada at 5 HP.
- **Blightlings too strong at 12 HP.** Each Blightling needed 3–4 turns of attacks from 2 or 3 units. Their 4 damage hit often (75%), and my squad lost 1 unit by round 6.
- **Mutation timer too tight.** Ada reached mutation 12 ("unstable") at round 13. Kills add +2 per kill, so every kill brings the turn closer.
- **Plating only.** I fitted only plating (+3 HP). Mineral cost left no money for more upgrades. Early pressure is high.
- **Strider range 4 is strong.** Hit chance drops only 10 per hex. Ada was the most useful unit.
- **Harpoon and traps not tested.** I could not judge their value.

## Fun

- **Interesting:** Coordinating flank hits. Ada and Brask attacked Blightling d together. The flank bonus (+10) made the hit worth it.
- **Interesting:** The mutation choice felt like a real decision (claw, eye, plates, hide, heart, regrow).
- **Interesting:** Watching the Brassback walk toward my units and hit them. It felt like a real threat.
- **Boring:** Long walks with 3 AP. Units spent whole turns moving 3 hexes toward a cache or a wreck.
- **Boring:** Many turns with only one attack. A single Blightling took about 4 turns to kill.
- **Frustrating:** Losing the last unit in round 13 after a long fight. The blight timer and the Brassback together left no way to recover.