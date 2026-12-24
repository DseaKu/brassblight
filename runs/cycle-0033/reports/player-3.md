<!-- player 3 | seed 882163630 | ok true | agent turns 36 | 104 s -->
## Result

- Expedition 1 (Rustmoor): VICTORY in round 10. The Brassback died. Ada and Cog extracted. Brask died in round 9.
- Expedition 2 (Rustmoor) started with Ada, Sabeth and Cog. I stopped after round 1 to save tool calls. It is not finished.
- Tool calls used: about 42 of 80.
- Errors: none from the game. Illegal inputs were rejected with clear messages.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Then `fit plating 2; hire sabeth 2; launch` in expedition 2.
- Illegal moves: `move 9 9` (off map), `repair` at full HP, `salvage` on no wreck.
- Movement: `move`, `go` to a far hex and to a wreck, and `flank`.
- Cards: `play brace`, `play aim` (with an attack), `play jab`.
- Attacks: `attack 10` at range 3 and at range 1, and combined `play aim; attack 10`.
- Terrain: `mine` on rocks (1 AP, +1 mineral each).
- Blightling wake: a `move` onto a hex with `[wakes Brassback]` shown.
- Mutation: `mutate plates`, `mutate regrow`, `mutate eye`.
- Retreat-style turn order: moved units out of the apex's range. Extracted Cog at 4 HP on the landing zone.
- Batched actions with `;`, including a batch that stopped early on a kill.

## What worked

- The batch stop rules were clear. The batch stopped on "enemy in sight", "apex in sight", "unit loses HP" and "enemy dies".
- The THREATS section was accurate. It named the next target and the hit chance. Example: round 5, "Brassback will attack Cog: 75%, 6 damage (lethal)". Cog was hit for 6 in round 5 at 75%, as shown.
- The hit chance in each attack line matched the modifiers: base 75, flank +10, aim +20, distance -10 or -20.
- The flank rule worked. Brask's `flank 1 2` gave "85% (flank +10)".
- Mutation level 1 at mutation 3 gave a real bonus. "Mutation level ignores 1" removed 1 carapace point. Damage went from 2 to 3.
- Extract at 4 HP saved Cog. The mech and pilot stayed in the roster for the ship.
- VICTORY paid 2 apex parts and 3 minerals. Iron Reach opened after the win, as the rules said.

## Problems

1. **Hand discards are frequent.** Cards were discarded at turn end when an awake enemy was within 6 hexes and no attack was possible. Examples: Cog discarded "aim, jab" in round 4. Brask discarded "jab, aim" in round 3 and "brace, jab" in round 4. The HAND NOTE helps, but the player still loses cards with no choice. A clearer rule or an option to keep one card would help.
2. **Brask's deck ran out of useful cards.** Bulwark has brace x3, jab x2, aim x1. In rounds 4 to 5, Brask held "brace, brace" or "jab" with no adjacent enemy. Brask then had no attack for two turns.
3. **Wording for pilot hire is confusing.** "Sabeth [2] joins the squad ... and takes the mech bulwark" suggests a new mech. The mech stayed with the slot. Consider "keeps the mech bulwark".
4. **Kill mutation is not shown before the kill.** Ada's kill of the Brassback gave +2 mutation (5 to 7). The batch stopped, which was good. The warning for "[a kill gives ... mutation 12 or more]" did not appear here, because the mutation was below 12.
5. **Apex hunt start is hard to see.** The Brassback was "roaming" when Cog reached (0,4). It changed to "hunting" in round 2 with no event at its own step. The log line says "starts hunting" only when it becomes visible or after its move. Out of sight, the player only sees the APEX SIGN text change.
6. **Ada's extract text** said "RETREAT (not a win) if the run ended now" while the apex was alive. This is correct, but it appears on every unit's extract line. It is repetitive.
7. **Blightling wake and dormant state** were clear. The map marks `[wakes Blightling d]` on the move that wakes it. That is useful.

## Balance

- **Brassback is too strong for a 10 HP mech.** It hit for 6 at 75% in rounds 5, 7 and 9. It killed Brask (10 HP) in two hits. Cog lost 6 HP in one hit and sat at 4 HP.
- **Carapace makes the early fight very slow.** Our units did 2 damage per hit at carapace 1. The Brassback (28 HP) took about 10 hits. It took until round 10 with 3 attackers.
- **Mutation level 1 was the turning point.** It removed the carapace and gave 3 damage per hit.
- **Aim is strong.** +20 for 1 AP made a 2-damage attack much more reliable. Aim plus attack is the best use of 3 AP.
- **Brace feels weak.** Brace (-20 to hit) was played five times. The apex still hit when the squad had brace on, and the AI chose the unit with the best hit chance. I could not see a clear effect.
- **Jab is weak against the apex.** Jab does 1 damage (minimum 1). It was used four times and had little effect.
- **Blight never mattered early.** It started at round 6 and only reached 5/15 by round 10.
- **Blightlings were not used.** I never attacked one. No bio material came from kills. Bio is needed for lens and piston.

## Fun

- **Interesting:** The last three rounds. Brask, Ada and Cog were each at 4 to 10 HP. The apex had 2 to 19 HP. Each turn had a real choice: extract, attack, or retreat.
- **Interesting:** The flank mechanic. It gave a clear reason to move a second unit next to the apex.
- **Interesting:** Cog's extract at 4 HP. It saved the mech for the next expedition.
- **Boring:** Rounds 1 to 3 had little contact. The apex walked toward us, and we waited. The only enemy near was one Blightling that stayed dormant.
- **Boring:** Many turns ended with "3 AP unused, lost" because no target was in range. There is no way to hold AP for later in the turn.