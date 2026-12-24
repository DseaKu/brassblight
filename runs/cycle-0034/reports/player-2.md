<!-- player 2 | seed 912912828 | ok true | agent turns 54 | 130 s -->
## Result

- One expedition played, on Rustmoor. It ended in VICTORY in round 13.
- The Brassback died in round 12. Three units extracted. Pay: 3 minerals.
- Two Blightlings died. Four Blightlings were never seen.
- About 74 of 80 tool calls used. No tool errors except my own two rejected inputs.

## What I tried

- Ship: analyse minerals, research plating, fit plating, launch.
- Movement: move, go (to hexes, wrecks and caches), climb, flank, mine.
- Cards: play aim, play jab, play harpoon, play brace, play patch.
- Combat: attack at range 1 and range 4, double attacks in one turn.
- Materials: salvage (wrecks), mine (rocks), search (caches).
- Mutations: all bonus types offered (claw, plates, hide, eye, regrow, heart).
- Healing: repair (2 AP), and patch on an adjacent unit.
- Turn order: watched enemy and apex turns after each end_turn.
- Invalid input: `move 5 5` from a far hex. Rejected with a clear reason.
- Extraction: extract on L, and an open turn on L with 0 AP.

## What worked

- The batch stop rules worked well. `go` stopped when enemies woke or came into sight.
- The THREATS block predicted enemy attacks correctly. Each prediction matched the next enemy turn.
- Hit chance breakdowns listed each modifier (cover, flank, aim, distance, mutation). This made choices easy.
- Harpoon ignores carapace, as the card text says. The Brassback lost 4 HP per harpoon hit.
- Flank plus jab killed a 1 HP Blightling. The flank rule is clear and useful.
- Supply caches gave cards and a perk. The Cog perk barrel gave +1 range.
- The landing zone (L) with extract worked as described.

## Problems

1. Carapace text is unclear. Example, round 8, Brask attack on the Brassback: "3 damage (carapace 1, mutation level 1 ignores 1: damage -0)" was shown, yet the Brassback lost 0 HP. Later, a jab shows "1 damage ... damage -0" and the Brassback still lost 1 HP. The "-0" wording does not explain the result.
2. Salvage discards the whole hand. Round 2, Cog salvage: "discarded: aim, jab". The action list did not warn about this before the action. Brask's salvage in round 3 also discarded jab and aim with no warning.
3. Repair legality is unclear. Round 6, Cog repaired with the Brassback in sight at about 4 hexes. The rules say no awake enemy within 6 hexes. The Brassback was listed as roaming, not hunting. The state does not say whether roaming counts as awake.
4. Blight and mutation are not clear to a new player. Brask reached mutation 12 by round 13. The text says "unstable, turns at 15" but gives no turn estimate. The blight counter on the ship view has no explanation of the 2-per-kill rule.
5. A mutation offer text is inconsistent. Round 6, Ada shows "level 1, next at 6" after reaching 3. Ada then shows "level 2, next at 9". The labels do not state clearly that the bonus threshold and the level differ.
6. Cog deck timing. In round 6, Cog had draw 0 and discard 6 at the start of its turn. The deck reshuffled only in round 9. This is correct but not shown in advance.

## Balance

- Too strong: harpoon with lens. A harpoon at 65% to 70% hit dealt 4 damage and ignored carapace.
- Too strong: aim card. +20 to hit for 1 AP made the strider and tinker effective.
- Too weak: the Brassback. It took about 10 attacks and 7 rounds. Its 6 damage hit hard. Most hits from my units did 3 to 4 damage.
- Too harsh: range penalty. A strider attack at range 4 showed -30 to hit. This gives 40% before cards. Range 4 is hard to use.
- Balance note: mutations grow fast. Each Blightling kill gave +2 mutation. Units reached level 3 by round 12.
- Never used: sabeth, agna, corvin (no hire). Piercer, lens, and piston (no research). Ship market and bio analysis were not tested.
- Enemies: only 2 of 6 Blightlings were met. The other 4 never came into sight.

## Fun

- Interesting: the flank and jab kill on a 1 HP Blightling in round 5.
- Interesting: the Brask kill on the Brassback with 4 HP left, round 12. The last-hit moment had clear stakes.
- Interesting: Ada at 1 HP after a Blightling hit, round 6. Aim plus attack gave a 70% chance to save her. It worked.
- Boring: long apex fight. Rounds 9 to 12 were mostly single attacks at 40% to 70% hit chance with small damage.
- Boring: many turns were `go` steps toward a target with no contact.