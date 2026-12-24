<!-- player 2 | seed 915039789 | ok true | agent turns 54 | 154 s -->
## Result

- One expedition, played to VICTORY in round 13.
- The Brassback died in round 12. Ada and Cog extracted in round 13.
- Brask died in round 11. The Brassback hit him for 6 damage at 85% to hit.
- About 60 tool calls used. Three actions were rejected as illegal. No crash or stuck state occurred.
- The ship phase worked: analyse, research, fit, launch, and the post-expedition recruit.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Illegal inputs: `move 5 5` (not adjacent), `play aim` with no enemy in sight, `mutate heart` for a unit with no open offer. All three were rejected with a clear reason.
- Movement: `go` to far targets, `move` one step, `flank`, `climb` not used.
- Mining rocks with `mine` (4 times) and salvaging wrecks with `salvage` (2 times).
- Cards: `play brace`, `play aim`, `play jab`, `play harpoon`, `play patch`.
- Combat: basic `attack` on Blightlings and on the Brassback, at range 1 and range 4.
- Mutations: chose `claw`, `eye`, `plates`, and `mutate` for both Ada and Cog.
- Repair: `repair` (2 AP) on Ada and Cog.
- Extraction: `go 0 2; extract; go 1 1; extract` in one batch.

## What worked

- Rejected actions gave a clear reason and the legal action list.
- The batch stop rule worked. It stopped on "enemy woke", on "mutation level", and on an enemy coming into sight.
- Hit chance lines showed each modifier, for example "(base 75, cover -25, flank +10, distance -30, aim +20, mutation +10)". This made tactics easy to check.
- The Brassback carapace rule was clear in the numbers. At level 0 an attack showed "1 damage (carapace -2)". At level 1 it showed "2 damage (carapace -1)". At level 2 it showed 3 damage.
- Harpoon "ignores the carapace" gave the best damage on the Brassback at level 0.
- Salvage and mine gave materials. Final stock was minerals 10, bio 1, apex 2, as the events showed.
- The end-of-expedition text listed the return hexes and the extract order.
- Brask's death gave the event "Brask is lost with the mech and its upgrades. The recruit Tilda [2] gets a basic mech."

## Problems

1. **Salvage discards the whole hand.** In round 2, Cog's `salvage` discarded aim and jab. In round 3, Brask's `salvage` discarded brace and jab. The rule is written in the tool text, but the cost is easy to miss.
2. **Jab text is unclear against the Brassback.** At round 6, Brask's `play jab 10` showed "1 damage" with no carapace note. The harpoon line did show "ignores the carapace". I cannot tell whether jab ignores the carapace.
3. **Aim is listed as legal in a case where it was rejected.** At round 2, Cog's `play aim` was rejected with "aim needs an enemy in sight". Later, with a dormant Blightling in sight, `play aim` was listed as legal with "[no target in range now: aim ends with this turn]". The rule for "in sight" looks different for dormant enemies.
4. **Cards are discarded at turn end with no warning in some cases.** The hand note gave a warning in most cases. In round 3, Cog ended its turn with patch cards and the note said they would be discarded. That was clear. Round 8 showed "Cog discards the unplayed hand: aim, jab" after an enemy came into range during the enemy turn. Players may lose cards they expect to keep.
5. **Blight warning for Cog is not shown.** Cog reached mutation 12 with "unstable, turns at 15". The state showed no BLIGHT WARNING line. The blight counter was 8/15 at round 13. I did not see a warning before a unit would turn.
6. **The offer prompt is on the wrong unit at times.** In round 6, `mutate heart` failed because the offer belonged to Cog, not Ada. The error was clear. The header said "MUTATION" only in the Cog block. A player could miss which unit owns the open offer.
7. **Brask died with no chance to react.** At round 11, Brask had 6 HP. The Brassback hit at 85% (flank +10). No warning named Brask as dead in one step before the enemy turn. The threat line did show 85% and 6 damage. A clearer "lethal" label would help.
8. **Recruit deck is not shown.** After Brask's death, the roster showed Tilda with max HP 10, damage 3, range 1, speed 3. The roster does not show her deck, although the start roster shows the deck for each pilot.
9. **Trace of a flanked hit.** In round 9, Brask's `attack 10` showed "70% (... flank +10, mutation +10)". The flank came from Cog standing next to the Brassback. The reason for the flank bonus is only shown in the numbers, not in the text.

## Balance

- **Brassback too strong for the early squad.** It has 26 HP and carapace 2. It hit for 6 at 75%. It killed Brask in two hits. Brask spent most of the fight at 4 to 8 HP.
- **Level-0 squad damage too weak against the carapace.** Basic attacks did 1 damage. The harpoon (4 damage) did most of the work. The Brassback needed about 9 rounds to die.
- **Mutation levels help a lot.** Cog got +2 per Blightling kill. Level 1 gave 1 less carapace. Level 2 gave 2 less. The fight became much easier after round 9.
- **Blightling e was a strong early enemy.** It hit Cog for 4 at 75% in round 3. It took three squad attacks to kill.
- **Blightling d waited dormant.** It was easy to avoid until round 9, when Brask woke it.
- **Aim (+20) and Lens Eye (+10) made a big difference.** With aim and eye, Cog hit the Brassback at 80% from adjacent.
- **Never used:** `fit` of lens, piston and piercer. Analyse bio and apex were not done. The stock held 3 bio and 2 apex at the end, so the upgrades were affordable.
- **Never used:** Ada's `flank` into Blightling e worked well. It gave +10, but I used it only once.

## Fun

- **Good moments:**
  - Round 4: Ada flanked Blightling e and attacked. Cog attacked too. Together they took it from 12 HP to 6 HP.
  - Round 5: Cog finished Blightling e with 3 damage. The kill gave bio and +2 mutation.
  - Round 9–12: The Brassback fight. Each turn the squad took the Brassback from 17 to 14 to 10 to 7 to 3 to 0. Every hit felt important.
  - Round 12: Cog's last hit, with aim and eye, killed the Brassback.
- **Flat moments:**
  - Rounds 1–3 were slow. Most actions were long walks with no enemy in sight.
  - Many turns ended with unused AP lost. For example, Brask's 1 AP and Cog's 1 AP were lost in several turns.
  - Brask spent several turns only hitting the Brassback for 1 damage with basic attacks.