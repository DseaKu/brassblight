<!-- player 3 | seed 345917222 | ok true | agent turns 52 | 131 s -->
## Result

- Expeditions: 2 started. Expedition 1 ended in RETREAT in round 6. Expedition 2 is still open in round 9 when I stopped.
- Actions: about 75 tool calls used. No SESSION OVER message appeared.
- Errors: no crashes. Several actions were rejected correctly (see below).
- Kills: 1 Blightling destroyed (expedition 2). No apex damage beyond 6 HP total.

## What I tried

- Ship: analyse minerals, research plating, fit plating (rejected on a second fit), analyse bio, research lens.
- Expedition 1: illegal move off the map, go to a wreck, play aim with no enemy, play brace, end_turn, play aim before attack, attack the apex, jab the apex, flank, extract at the landing zone with 0 AP, extract with a wounded unit.
- Expedition 2: go to a wreck through a dormant enemy, mine a rock, repair at full HP (rejected), repair when hurt, mutate (eye, hide), attack with aim and jab, end_turn in batches.

## What worked

- Batch actions stopped at the right times: enemy woke, unit lost HP, mutation level reached.
- Illegal inputs gave clear reasons. Examples: "(9, 9) is off the map", "aim needs an enemy in sight", "Blightling a [4] is out of range (distance 5, Ada's range 4)".
- Move previews showed "[wakes Brassback]" and "[wakes Blightling a]". This helped plan moves.
- Hit chance lines showed each modifier: cover, flank, aim, brace, distance, lens, mutation.
- Extract from a landing-zone hex saved Ada at 3 HP. Brask also left alive at 4 HP. Both kept their mechs.
- Threat lines before the enemy turn were accurate. Example: "Brassback will attack Ada 85%, 6 damage" came true.
- Mine gave +1 mineral. Mutation offers and "mutate <key>" worked as described.
- Repair with the Thick Hide bonus worked: 5/13 HP became 13/17.

## Problems

1. **Aim is wasted when the target is out of range.** In round 3 of expedition 2, Ada played aim, then "attack 4" was rejected (distance 5, range 4). The aim card and 1 AP were lost. The actions list does not show the range before you play the card. Suggestion: check range in the aim line, or block aim when no target is in range.
2. **Aim text is confusing.** Some actions say "[no target in range now: aim ends with this turn]". Other times the same text is missing. Please make it the same in all cases.
3. **"carapace -0" text.** A jab of 1 damage on the apex shows "carapace -0". The rule says the minimum is 1 damage, so the text is correct, but it reads like a bug. Consider "carapace 0 (minimum 1)".
4. **Brace is discarded at end of turn.** Brask had 2 brace cards and no target. They were discarded when an enemy came within 6 hexes. The rule text explains this, but the hand note only appears at the end. A warning earlier in the turn would help.
5. **Blight warning timing.** A BLIGHT WARNING line said Ada turns in round 20. The blight counter showed 0/15 in round 4. The warning is correct but hard to check. Show the rounds left in the same line.
6. **Hidden apex positions.** The apex sign text ("to the W, 7-9 hexes") changes each turn. It is hard to plan a flank with it. A sign of the apex hex after it is seen would help.
7. **Apex fight is very slow.** At mutation 0 each hit does 1 damage. The apex has 26 HP. Six squad hits from three units barely moved it (26 to 21 HP in four rounds).
8. **Two fixed issues in the ship text.** "fit plating 1" after the first fit shows as a legal action in the list. It then fails with "already has plating". The batch error prints the full ship list again, which makes the output very long.

## Balance

- **Apex too strong for the squad at mutation 0.** Brassback did 6 damage per hit at 85% to hit. Ada, Brask and Cog took 6, 6, and 6 damage in rounds 4 to 5. Two units were lost or near death in five rounds.
- **Carapace 2 blocks most damage.** Every unit does 1 damage per hit. Lens (+5) and aim (+20) only change the hit chance. The apex needs mutation levels or piercer to matter. Piercer costs an apex part, which needs a first apex kill. This is a lock-in loop.
- **Blightlings are weaker than the apex.** Blightling a had 12 HP and 4 damage. It took about 6 attacks from three units to kill.
- **Ada's aim + attack line is strong.** A 95% hit with aim and lens was reliable. It was the best damage source.
- **Sabeth, Agna and Corvin, ripper, rampart, piston, piercer, apex analyse: not used.** Not enough minerals came in.
- **Economy is tight at the start.** Start stock: 4 minerals. After plating and analyse, 0 minerals were left. A RETREAT gave no materials, because no apex part or mineral was collected.

## Fun

- **Boring:** rounds 1 to 3 of expedition 2. Units walked, ended turns, and waited. Dormant Blightlings and the roaming apex gave little to do.
- **Boring:** the apex fight. The hit rolls were the only decision. Every turn was "aim, attack, end turn".
- **Interesting:** the extract decision at round 5 and round 6. Retreating a unit at low HP was the only good choice. It felt like a real tactical choice.
- **Interesting:** the mutation offers. Ada's Lens Eye and Thick Hide gave a clear gain. The choice between bonuses felt real.
- **Interesting:** the threat lines. They turned every enemy turn into a clear choice.