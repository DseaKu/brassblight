<!-- player 3 | seed 171355256 | ok true | agent turns 35 | 88 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 11. The Brassback died in round 8.
- Two units extracted (Cog in round 9, Brask in round 11). Ada died in round 7.
- Materials: 2 apex parts from the kill, 3 minerals from the pay. Ship stock after the run: minerals 7, bio material 2, apex parts 2.
- Iron Reach opened after the victory.
- No engine errors or crashes. Several rejected inputs gave clear messages.
- I used about 36 of the 80 tool calls. I did not start expedition 2.

## What I tried

- Ship: `analyse minerals`, `research plating`, `fit plating 1`, and a rejected `research seismograph` (not enough minerals).
- Illegal input: `climb 0 -1` on a plain hex. It was rejected with a clear message.
- Movement, `go` to a wreck, and `salvage` (round 3, Ada). The hand was discarded and two harpoon cards were drawn.
- `search` on the boiler cache (Cog, round 2). Speed dropped from 4 to 2 at once.
- `mine` on rocks (Brask, Ada).
- `play aim` with no enemy in sight. It was rejected correctly.
- Harpoon, jab, aim, basic attack, flank, brace, repair, mutation choices, and extract.
- Mutation bonuses: hide, claw, regrow.
- Fights against the Brassback in rounds 4 to 8.
- Errors on my side: in round 5 I sent a `go` batch without checking the active unit. It moved Brask, not Cog. The tool rejected the next `attack`, so no harm was done. This shows `go` acts for whichever unit is active.

## What worked

- The action list and the THREATS line were clear. They showed hit chance, damage, and "(lethal)".
- The apex hunt was readable. APEX SIGN gave the direction and the distance band, and "hidden by rock or ridge" was useful.
- `flank` worked. It added +10 to hit and was shown in the hit text.
- The aim card (+20) and the harpoon (4 damage, ignores carapace) gave clear hit chances.
- The mutation offer and the bonus text were clear. "carapace 1 ignored: Brask has mutation level 1" explained the effect.
- The deck shuffle event was shown in the log ("shuffles 8 discarded cards").
- The return note ("send one call: go -1 0; extract") helped with the extraction.
- Hand notes ("at end of turn these cards would be discarded") warned before a turn ended.

## Problems

1. **Repair text.** `repair` on Brask (round 9) said "+4 HP". In round 10 it said "+2 HP (HP 12/14 now)". The text is correct, but it does not say the heal is capped at max HP.
2. **Mutation stop in batches.** Mutation level changes stopped my batches in rounds 8, 9, and 10 with "reached mutation level 2". This is clear, but it interrupts the batch each time.
3. **Hand rules are not clear enough.** Cards are kept at end of turn "when no awake enemy is in sight within 6 hexes". Otherwise they are discarded. In round 4 the message said "unplayed cards kept". In round 5 Ada's `aim` was discarded. The rule is stated in the actions text, but it is easy to miss.
4. **Apex threat after salvage.** Ada salvaged in round 3 and ended her turn with 2 AP unused. The apex moved next to her. The state showed the threat (75%, 6 damage) before I ended the turn, but I had no safe way to move away.
5. **Ship message.** `research seismograph` gives the cost error with the current stock. This is clear. The batch also stopped the other actions in that call. This is expected, but it is easy to lose track of.
6. **Escape device.** I did not research escape in expedition 1, so Ada had no way out at 1 HP. The state gave no warning about this option.

## Balance

- **Brassback (Rustmoor) too strong for 13 HP.** It hit 75% for 6 damage. It hit Ada in rounds 4, 6, and 7. Ada had 13 HP and died after three hits.
- **Basic attacks too weak against carapace 1.** Attacks did 2 damage. Jab did 1 damage. The apex had 28 HP. Most of the fight was 2-damage hits.
- **Harpoon strong.** It ignores carapace and did 4 damage. It was the best card in the fight.
- **Flank and aim strong.** Together they gave 95% to hit. This made the kill reliable.
- **Brace weak.** It gave -20 to hit, but the apex still had 55% to hit.
- **Brass Claw mutation decisive.** It turned a 3-damage attack into 4 damage and gave the kill.
- **Never used:** the escape device, the trap card, the surge card, the springs upgrade, and the seismograph ship upgrade. The Fume Fen planet was not tried.

## Fun

- **Interesting:** the apex hunt. The sign said the apex was close and hidden. It came out of cover next to the squad.
- **Interesting:** the mutation choices. Brask's hide, Cog's claw, and Cog's regrow all changed the fight.
- **Interesting:** the last-hit kill with aim and Brass Claw. It came from a mutation choice made at 3 mutation.
- **Interesting:** the blight counter. It made each turn feel like a clock.
- **Boring:** the middle rounds. Each unit spent most turns walking to the apex, with little choice.
- **Frustrating:** losing Ada at 1 HP with no move that could save her. I could not reach her with the other two units in time.