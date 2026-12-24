<!-- player 4 | seed 352970 | ok true | agent turns 54 | 145 s -->
## Result

- Rounds played: 12 (expedition 1 on Rustmoor, still running when I stopped at the tool limit).
- Actions: about 70 game actions. No crash or hard failure.
- Final state: Ada 13/13, Brask 4/14, Cog 10/10. Kills: 2 Blightlings. Brassback at 3/26 HP. Squad materials: 6 minerals, 2 bio.
- I did not finish the apex fight, so I did not see VICTORY or extraction.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch` in one call.
- Illegal inputs: `move 9 9` (off map), `play aim` with no aim card, `salvage` when not on the wreck, `extract` off the landing zone, `play brace` with no brace card.
- Movement: `go` to a hex and to a wreck, `move` one step at a time, `climb` (listed, not used).
- Wrecks: `salvage` for harpoon and patch.
- `mine` on a rock.
- `flank` plus `play harpoon` twice.
- Combat: `attack`, `play jab`, `play aim`, `play harpoon`.
- Mutations: `mutate hide`, `eye`, `plates`, `claw`, `heart`.
- `repair` (Ada twice, Ada and the mutation bonus together).
- `end_turn` with cards in hand, and with AP left over.
- Batches: `attack 5; end_turn`, `salvage; mine -3 -4; end_turn`, `mutate plates; repair`.

## What worked

- The batch stop messages were clear. Examples: "enemy woke: Blightling b [5]" and "Ada reached mutation level 3".
- Hit chance text was complete and matched the rolls. Example: Ada, aim plus attack on the Brassback: "95% to hit (base 75, flank +10, distance -10, aim +20, mutation +10)".
- THREATS lines were accurate. Example: "Blightling b [5] will attack Ada [1]: 75%, 4 damage" came true two rounds in a row.
- Carapace logic was clear. Brassback carapace 2 gave "2 damage (carapace -1)" at mutation level 1. At mutation level 2 the same hit gave "3 damage (carapace -0)".
- Hand notes before `end_turn` warned about discards.
- Dormant enemies woke when I came within 4 hexes. The batch stopped at that point.
- The open-turn rule on the landing zone worked as written.
- Wreck salvage gave +2 minerals and new cards, as written.

## Problems

1. **Steam Heart timing.** The text says "+1 max AP from the next turn on and -2 speed from the next round on". Cog mutated in round 8. The state the same round showed `AP 3/4` and `speed 2`. The speed drop came at once, not from the next round.
2. **Mutation level text.** At Ada's level 3, the UNITS line said "all 3 bonus levels reached, 1 bonus to choose". Both parts cannot be true at once.
3. **Apex sign was stale.** From round 7 to round 9 the line said "the Brassback is to the NE of Cog, 4-6 hexes" with no change. Then the apex "starts hunting" in round 9 with no reason shown. The trigger (within 4 hexes, or damage) did not match what I saw.
4. **Card loss is heavy.** At the end of Cog's turn in round 7 it discarded "jab, aim" because a Blightling was near. In round 11 it discarded "brace". Many cards were lost this way. The hand note helps, but the rule is harsh with few cards in the deck.
5. **Deck empties fast.** Ada's draw pile went to 0 by round 7 with 8 cards in discard. The reshuffle only happened at the next draw. It was not clear that this was normal.
6. **Wrong card name in my own test.** I sent `play brace` when Cog had no brace card. The game rejected it with a clear message. This was my error, not a game bug.

## Balance

- **Brassback too strong at mutation 0 to 1.** Early hits do 1 damage, so a 26 HP apex needs many turns. Ada took 4 damage per hit from the Blightlings and could not get out of a fight with 0 AP left.
- **Brassback hits hard.** It hit Brask for 5 at 75% twice. Brask went from 14 to 4 HP in two rounds.
- **Blightlings are fair.** 12 HP and 4 damage. They needed 3 to 5 hits from our squad.
- **Mutation is strong.** Each kill gives +2 mutation. Blight adds +1 per round. Level 2 and level 3 bonuses (eye, plates, claw) made the apex fight possible. Without them I could not hurt the apex.
- **Repair is weak.** Repair restores 4 HP for 2 AP. The Brassback hits for 5 or 6. Repair does not keep up.
- **Harpoon** (4 damage, ignores carapace) looked good. I did not get to use it on the apex.
- **Patch cards** were never used. Ada drew 2 patch cards and discarded them. No squad unit was hurt next to a patch user at that time.

## Fun

- Flank and aim made turns feel tactical. A flank plus two harpoons took a Blightling from 12 to 4 HP in one turn.
- Brask killed a Blightling with `attack 8; play jab 8` after a bad roll on the first hit. The jab finished it.
- The apex walk into view (round 10, "Brassback moves to (1, -6)") was tense.
- Long waits were boring. Rounds 4 to 7 had only one Blightling and little choice.
- Turns that end with cards and AP lost felt wasteful.