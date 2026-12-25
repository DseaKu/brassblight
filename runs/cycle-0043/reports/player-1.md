<!-- player 1 | seed 348690104 | ok true | agent turns 59 | 119 s -->
## Result
- One expedition, played to VICTORY on Rustmoor in round 14. The Brassback was killed by Brask and three units extracted. Materials carried home: 9 minerals, 3 bio, 2 apex parts. Pay of 3 minerals. Iron Reach opened.
- About 60 of 80 tool calls used. No tool errors from the game itself. The rejected actions were my own mistakes (wrong target or wrong unit's turn), and the messages explained them.
- Ship research: analysed minerals, researched and fitted plating on Ada. Nothing else was bought or researched. Ship stock ended at 12 minerals, 5 bio, 2 apex.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch`. Also tried `analyse` and `research` on the ship and checked the locked lines.
- Movement: `go` to pods, wrecks, caches and the apex; `move` to adjacent hexes; a far illegal `move 5 5` (rejected, clear message); `climb` onto a ridge; `flank` with Cog.
- Materials: `mine` rocks (Ada, Cog, Brask); `salvage` a wreck (Cog and Ada); `absorb` a blight pod (Ada); `search` caches (Brask got barrel, Cog got boiler).
- Mutations: Ada took plates, then hide, then regrow; Brask took claw, hide; Cog took plates, hide, eye.
- Cards: `play brace`, `play aim` then `attack`, `play jab`, two `play harpoon`, `play patch` on a hurt ally, and `attack` with basic attacks.
- Enemies: killed two Blightlings (Ada, Cog) and the Brassback (Brask, after Ada and Cog wore it down).
- Ending: `extract` from the landing zone, with Ada extracting early at 14 mutation so she would not turn into an enemy. Brask and Cog then extracted in the same turn.

## What worked
- `go <q> <r>` walks several steps and stops clearly when AP runs out or an enemy appears. The stop message is clear.
- The THREATS line is very useful. It shows which unit each enemy will hit, the hit chance, and "(lethal)".
- Warnings were accurate: "[wakes Brassback]" on a move, "[a kill gives Ada mutation 16 ...]" on a harpoon, and "BLIGHT WARNING: Ada ... turns into an enemy in round 15" were all correct.
- The hand discard warning at end of turn ("these cards would be discarded: jab, aim") helped.
- Hit-chance breakdowns in the attack text (base, cover, flank, aim, mutation, distance) made each decision easy to read.
- Mutation level 2+ removing the Brassback's carapace was a real, visible effect in the attack text.
- Flank worked: "Cog flanks Brassback ... flank +10" and the hit chance changed as described.
- Extract with a live unit, then the run ended correctly with VICTORY after the last extract.

## Problems
- **Salvage silently throws away the hand.** The wreck text says "discard the hand", but Ada lost brace and aim with no warning in the act result. I only noticed from the discard count. A warning line like the one for end-of-turn discards would help.
- **Turn end of a `go` is not obvious.** Cog's `go -4 6` spent its AP and the turn ended, so the planned `salvage` in the same batch never ran. The batch stop message was clear, but the next planned action is easy to lose. A short note "the turn ended before the wreck" would help.
- **Cog's boiler perk.** The perk says "+1 max AP from the next turn", but speed drops from 4 to 2 at once. The state shows `AP -/4` right after the pickup, which reads as if the +1 applies now. Cog was then 2 tiles behind the group for about five rounds.
- **Ada's blight warning appeared late.** Ada's mutation jumped from 3 to 12 in about 7 rounds, mostly from absorbed pods. The warning appeared at 14 ("turns in round 15"), which left one choice: extract early. A warning at 12 would be clearer.
- **Rule text on the landing zone.** After a unit reaches the L hex with 0 AP, the text says "OPEN TURN ... Use 'extract' or 'end_turn'". That is confusing for a new player, since the batch rules say the turn goes on at 0 AP only in some cases.
- **Unclear hit numbers.** "Blightling e ... 75% to hit (base 75)" for a basic attack. The basic-attack and card text do not say whether the squad's own flank or cover counts before the attack is chosen. Only after the attack does the breakdown appear.
- **Unused materials.** 5 bio material and 2 apex parts were in stock at the end, and the research they unlock (lens, piston, springs, piercer) was never used. The ship text does not say what to spend bio on first.

## Balance
- **Brassback (Rustmoor)** was the main threat: 6 damage at 75% to hit, and it killed nothing only because of Scale Plates. Its 28 HP took about 10 rounds of attacks. It was a fair fight, but long.
- **Blightlings** were weak: 12 HP, 4 damage, and they died in 2–3 hits. They were easy kills and gave bio material.
- **Ada's strider** with plating and the mutations (hide, plates, regrow) was the strongest unit. Brask's bulwark with barrel and claw was steady but slow (speed 3). Cog's boiler was too slow to matter.
- **Lens** (not researched) would have been valuable. Harpoon and attack hit chances were 50–60% at range, and +5 to hit would have helped a lot.
- **Patch** (Cog's cards) healed +4 HP reliably and was useful. Sabeth, Agna and Corvin were never hired (nothing was bought beyond plating).
- **Escape and seismograph** were never researched. The apex location was known only by a sign ("NE", "4-6 hexes").

## Fun
- **Fun:** the Brassback fight. Carapace was ignored at mutation level 2+, so mutations were a real choice. Harpoon plus attack, aim plus attack, and the flank bonus each mattered.
- **Fun:** the close call with Ada at 14 mutation. Extracting her early kept her and the materials safe, and it felt like a real decision.
- **Fun:** the wreck and cache loot (boiler, barrel, harpoon, patch) gave each unit a different role.
- **Boring:** rounds 1–4 were slow. Most of the map was empty. Six Blightlings were "out of sight" the whole time and only two ever came to the squad. The map feels big and quiet.
- **Boring:** the first few turns were just `go` and `end_turn`. Ada and Cog had nothing to do while Brask was far away.