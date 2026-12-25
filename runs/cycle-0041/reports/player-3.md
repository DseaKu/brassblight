<!-- player 3 | seed 894695207 | ok true | agent turns 43 | 104 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 12. The Brassback died in round 11. All three units extracted.
- Ship pay added 3 minerals. Iron Reach opened.
- About 55 tool calls used. Two actions were rejected by design (a move off the map, and an aim card I did not hold). The `repair` rejection gave a clear reason.
- No crash or game error occurred.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Checked the `actions` list.
- Moves: `go` to a wreck, a cache, and a pod. Also `move` to an off-map hex (rejected).
- Cards: `play brace`, `play aim`, `play jab`, `play trap` (three hexes), `play patch` not tried.
- Items: `search` on a surge cache and a trap cache. Gave a trap item.
- Pod: `absorb` on a full blight pod. Gave +3 mutation and +1 bio material.
- Mutation: chose hide, plates, claw, regrow, eye, and heart offers.
- Attacks: `attack` (basic), `flank`, `mine`, and kills on two Blightlings and the Brassback.
- Repair: tried with an awake enemy at distance 2. Rejected with a clear reason.
- Extraction: used `extract` on landing hexes, including an open turn at 0 AP.

## What worked

- Turn order, enemy threat lines, and the `SIGNS` lines were clear and useful.
- Hit chance text showed each modifier, for example `(base 75, flank +10, distance -10, aim +20)`.
- The carapace text was clear: `carapace 1 ignored: Ada has mutation level 2`.
- The batch stop messages worked. They stopped at turn ends and at new enemies in sight.
- The landing-zone "OPEN TURN" note and the `RETURN` hint helped the extraction.
- The `repair` rule message named the blocking enemy and its distance.
- The victory summary listed each unit's damage, mutation, kills, and pods.

## Problems

1. **Hand discard is harsh and easy to miss.** Unplayed cards are discarded at every turn end. Examples: Ada round 3 lost `aim`. Ada round 5 lost `brace, jab`. Cog round 4 lost `aim`. The HAND NOTE warns, but cards still feel wasted.
2. **The draw pile ran empty without a clear cue.** Ada had `draw pile 0 | discard 6` in round 5. The shuffle message came only at the start of round 6. The state does not say a shuffle will happen.
3. **A stray line in every state:** `Rules: call observe.` It adds nothing and looks like a bug.
4. **Misleading `go` text.** `Brask goes toward (1, 3): 3 steps ... Route: 4 steps (straight distance 3).` The two step counts disagree.
5. **Unclear `mutate heart` text.** It says `+1 max AP from the next turn ... -2 speed at once`. It does not say what the speed loss means for the rest of the game.
6. **Pending mutation choices stack without a count.** Cog had a bonus waiting in rounds 6 to 10. The state line says `1 bonus to choose`, but the reason for the wait is not shown.
7. **`repair` is not in the actions list when it is illegal.** This is correct, but the reason shows only on a failed call. A line in the list would help.
8. **Traps and seismograph.** Two steam traps were placed. None triggered. The state shows them, but there is no hint of how often enemies path across them.
9. **Blight timer is hard to read.** `turns in N rounds` drops each round. It is not clear if it counts to the mutation level or to 15. Cog reached 11 of 15 by round 12 without warning.

## Balance

- **Too strong: Blightling.** 12 HP, 4 damage, 75% to hit on an adjacent unit. Ada went from 13 to 5 HP in two hits in rounds 3 to 4.
- **Too strong: mutation gain.** Absorbing one pod gave +3 mutation at once. Every unit reached level 3 by round 12.
- **Fine: Brassback.** 28 HP and 6 damage. It hit once in four turns. Two cover positions (scrub) and the aim card decided the fight.
- **Strong card: aim.** +20 to hit made most attacks above 85%.
- **Weak: jab on the apex.** 1 damage against carapace 1 unless the mutation ignores the carapace.
- **Never used:** escape device, the surge item, the boiler and barrel caches, the lens, piston, springs, and seismograph research, and the pilots Agna, Corvin, and Sabeth. I did not test the ship upgrades.

## Fun

- **Interesting:** the apex fight. Each unit had to choose between attacking and staying in cover. Brask and Cog took the apex hits while Ada used range.
- **Interesting:** the extraction clock. Mutation rose each round from round 6. The squad had to leave while Cog was still at level 3.
- **Interesting:** the pod choice. The +3 mutation gave early power but shortened the unit's time.
- **Boring:** rounds 1 to 2. The squad walked to caches and wrecks with no enemies in sight.
- **Boring:** a card turn that discards both cards and ends with no attack.