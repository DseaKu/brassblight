<!-- player 1 | seed 37045719 | ok true | agent turns 42 | 120 s -->
## Result

- Expedition 1 on Rustmoor ended in VICTORY in round 16. The Brassback died in round 14.
- Rounds played: 16. Game actions: about 45. Tool calls: about 53 of 80.
- Kills: 2 (Blightling f in round 7, the Brassback in round 14).
- Extracted: Brask (round 4, 4 HP) and Cog (round 6, 4 HP).
- Lost: Ada. She turned into an enemy at the start of round 16.
- Ship phase: analyse, research, fit, hire and buy worked. One buy failed for lack of minerals, as expected.
- I did not reach a session-ending error.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Later: `fit plating 2`, `hire sabeth 1`, `analyse bio`, `buy ripper 2` (rejected).
- Movement: `move`, `go` to a wreck, `go` toward a hidden unit, `flank`, `climb` (listed, not used), `mine` on a rock.
- Combat: `attack`, `play jab`, `play aim`, `play brace`, `mutate claw/hide/plates`.
- Recovery: `repair` (2 AP), `extract` on the landing zone.
- Errors on purpose: `attack 4` (no such unit in sight), `move 9 9` (off map), `play brace` with no brace card, `play jab 9` with no jab card.
- Not tested: `salvage`, `play patch`, `play harpoon`, `climb`, `mutate heart`, `mutate eye`, `mutate regrow`, Fume Fen, Iron Reach, research `lens`/`piston`/`piercer`, buying bulwark, tinker or rampart.

## What worked

- Error messages named the exact reason. Examples: "Ada has no 'jab' card in hand (hand: brace)" and "it costs 8 minerals, 1 bio material".
- `go` stopped with a clear reason when an enemy woke ("Stopped: enemy woke: Blightling f [9]").
- `move` showed "[wakes Brassback]" before the move. This gave a clear warning.
- Hit previews showed the modifiers: "95% (base 75, aim +20)", "30% (cover -25, brace -20)".
- The enemy AI chose the target with the best hit chance. Brassback switched from Brask to Cog when Brask braced.
- The blight timer forced a decision. I had to extract before the unit turned.
- `extract` on the landing zone worked at 0 AP. The extracted unit kept its mech and upgrades in the ship report.
- Deck reshuffle worked when the draw pile was empty.
- Sabeth's hire on the free recruit Tilda worked as the text says.

## Problems

1. **Ada's turn ended by itself in round 15 (most serious).** In the batch `repair; end_turn` in round 14, I sent one `end_turn`. In round 15 the log shows "[round 15] Ada ends the turn (3 AP unused, lost)" with no input from me. Ada then stood at (1,-4), three hexes from the landing zone, and turned in round 16. Victory came only because Brask and Cog had already extracted. Cause not known.
2. **Jab label is confusing.** Attack shows "1 damage (carapace -2)". Jab shows "1 damage (carapace -0)". Both do 1 damage. The rule says each hit loses 2, with a minimum of 1. So the "-0" is only a display choice, not a second rule. The text should say "min 1" for jab.
3. **Attack is never better than jab at mutation level 0.** Against the Brassback, attack costs 2 AP and does 1 damage. Jab costs 1 AP and also does 1 damage. The state does not say this clearly.
4. **Blight timer is not shown in the turn summary.** "BLIGHT 9/15" appears only in the state line. The turn text did not warn when Ada reached 13 "unstable" until I killed the apex. A warning in the round 14 end text would help.
5. **Ship: the "turn" of a unit with 0 AP is hard to read.** Several ship lines list "Locked" for an action I already did (for example, "the research plating is done"). This is correct but adds noise.
6. Minor: after a kill the preview line "[a kill gives Ada mutation 13: unstable]" is useful. It should also show when the next blight round will turn the unit.

## Balance

- **Brassback at level 0 is too strong for the squad.** It has 26 HP and carapace 2. Each squad hit did 1 damage. It took about 13 turns of squad attacks to kill it. Blightling kills were needed to raise mutation and reduce the carapace.
- **Brassback hits too hard.** 6 damage kills a 10 HP unit in two hits. It hit 50 to 75% for most of the fight.
- **Blightling is fine.** 12 HP, 4 damage, 50% hit against cover. It took about 4 turns to kill, with aim.
- **Aim (+20) is the strongest card.** It made a 95% hit on the Brassback. Brace was useful for a defensive turn.
- **Mutation choices felt strong.** Thick Hide (+4 HP) was valuable. Brass Claw made the attacks reach 4 damage. Scale Plates reduced the Brassback hit from 6 to 5.
- **Blight rate:** at 1 per round from round 6, a unit with 2 kills turned by round 16. This was tight but fair.
- **Never used by me:** Fume Fen, Iron Reach, the bulwark, tinker and rampart mechs, the lens, piston and piercer upgrades, and the harpoon and patch cards. I had no data to rate them.

## Fun

- **Interesting:** the race against the blight. Ada had to kill the Brassback and reach the landing zone before she turned. The choice of mutation bonus mattered in each fight.
- **Interesting:** the flank and the enemy's target choice. Brask and Cog made the Brassback choose between them.
- **Interesting:** extracting a unit at 4 HP. It saved the unit for the next expedition.
- **Boring:** the long level-0 grind against the Brassback. Many turns had one or two hits of 1 damage. The squad waited for mutation and blight levels to rise.
- **Boring:** repeated end turns with a full hand that could not be played (for example, jab with no adjacent enemy).