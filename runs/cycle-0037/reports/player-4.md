<!-- player 4 | seed 801454062 | ok true | agent turns 39 | 97 s -->
## Result

- Rounds played: 12 in expedition 1 (VICTORY on Rustmoor). Expedition 2 started and I played 1 round.
- Actions done: about 55 tool calls, including ship actions and expedition 2 start.
- Errors: no crash. Several illegal inputs were rejected with clear messages (see below).
- The session was not over when I stopped. I stopped early to write this report.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Expedition 2: `analyse bio; research lens; fit lens 1; hire corvin 3; launch`.
- Movement: `go` to a cache, to an unseen hex, and to a landing hex. Also `move`, `mine`, `flank`, `climb` (listed only).
- Cache: `search` on a perk barrel and a trap cache. The trap cache gave 3 uses.
- Combat: `attack`, `play jab`, `play aim` (alone and with `attack`), `play brace`.
- Trap: `play trap` next to the Brassback path. The trap killed the Brassback (6 damage, round 11).
- Mutation: chose `mutate eye`, `mutate claw`, `mutate plates`.
- Illegal tests: `search` off a cache, `attack` with 1 AP, `repair` at full HP, `escape` without a device. All were rejected with clear text.
- Extract: Ada went to the landing hex and used `extract` for VICTORY.

## What worked

- Clear legal-action lists. Each action shows AP cost and hit chance.
- THREATS line. It showed each enemy's next target, hit chance, and "(lethal)". It also showed "[trap stops it]" for my trap. This was very useful.
- Steam trap. It worked as the text said, and it ended the apex's move.
- Batch actions. Stops and messages were correct, for example "OPEN TURN" on the landing hex and the end of turn after 0 AP.
- Mutation offers, free and at 0 AP, were clear.
- VICTORY pay and the unlock of Iron Reach were shown on the ship.
- Corvin hire replaced the recruit as the text said.

## Problems

1. **Hand discard rule is unclear.** Cards stay in hand at end of turn only when no enemy is in sight. Example: Cog round 3, "unplayed cards kept" in an earlier turn. The same turn type with an enemy in sight discarded "aim" at end of turn. The HAND NOTE warns, but the `end_turn` line says "kept" in one state and "discarded" in another. The state should say the rule in one place.
2. **Flank bonus for enemies is not explained.** Round 3 and later: "Brassback attacks Brask: 85% (base 75, flank +10)". The squad was on both sides, but the state does not say who gets flank on an enemy attack. Players cannot plan around it.
3. **Mutation text is confusing at level 3.** Round 12: "Ada reaches mutation level 3 (carapace 1: ignored since level 1)". The text does not say what the carapace rule means at this level.
4. **Ship text is slightly odd.** Round 11 after victory: "Brask is lost with the mech and its upgrades." The roster shows the new recruit id, but the lost pilot's mutation and kills are not shown in the same line. Minor.
5. **Apex wake trigger is unclear.** "The Brassback starts hunting" came after Cog's move and a Blightling kill. The state does not show the trigger.
6. **Mutation offer not shown for dead units.** Brask reached level 1 in round 6 and died in round 6. The offer was never used. This is correct, but the MUTATION line could say that the offer is lost on death.
7. **Blightling kill shows mutation 2 at once.** "Brask gets +2 mutation for the kill: mutation 2/15" and later "mutation 3/15". The number changes by the blight counter too. The two numbers are not explained together.
8. **Attack cost is clear only in the text.** I planned `move` + `play aim` + `attack` in 3 AP. The aim card costs 1 AP and the ranged attack costs 2 AP, so the attack was rejected. The rejection text is clear, but the planning view could show total AP of a chain.

## Balance

- **Brassback (apex) is too strong for 10 HP mechs.** It hit for 6 on 75–85% chance. It killed Brask (round 6) and Cog (round 9). Two of three units died before the apex died.
- **Blightling is slow to kill.** Needed 4 actions for 12 HP. Attack does 3 damage for 2 AP. Jab does 1 damage for 1 AP.
- **Jab is weak.** 1 damage for 1 AP. It is almost never the best choice. Aim + attack gives 5 damage for 3 AP.
- **Steam trap is strong.** 6 damage, no AP cost to the enemy, and it ended the apex on the next move. The trap cache gave 3 uses. This looks like the best item so far.
- **Perk barrel (+1 range)** was useful for Brask on the cache hex.
- **Never used:** `repair`, `escape` (no device), `play surge`, `play harpoon`, `play patch`, Agna and Sabeth.

## Fun

- **Interesting:** the trap kill of the apex at 6 HP. The enemy walked into the trap and died. The threat text showed the trap before it happened.
- **Interesting:** the mutation choice mid-fight. Ada gained +10 hit with `mutate eye` and the Brassback went from 28 HP to 6 HP in 4 turns.
- **Boring:** rounds 4–9. The squad stood in place and traded 2–3 damage per turn with the apex. Very few choices changed the result.
- **Frustrating:** losing Brask at 4 HP with no retreat option. Brask had speed 3 and the apex had speed 4, and the order gave the apex the turn first.