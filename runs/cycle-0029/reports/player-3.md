<!-- player 3 | seed 866783039 | ok true | agent turns 41 | 120 s -->
## Result

- Expedition 1: rounds 1 to 7. Ended in RETREAT. Ada and Cog extracted. Brask died to the Brassback in round 5. Blightling f was killed by Cog in round 6. Materials brought home: 3 minerals, 1 bio.
- Expedition 2: rounds 1 to 4. Ended in RETREAT. Ada, Tilda and Cog all extracted. Materials brought home: 2 minerals.
- Ship actions done: analyse minerals and bio, research plating and lens, fit plating and lens, launch (twice).
- About 64 tool calls used in total.
- No crashes. Several illegal inputs were rejected with clear messages (see What worked).

## What I tried

- Ship: analysis and research chain, fit on each mech, launch.
- Movement: `move`, `go` to hexes and to wrecks, `end_turn` with AP left, batch lines with `;`.
- Cards: `play aim`, `play brace`, `play jab`, `play patch`, `salvage`, `flank`, `attack`, `mine`.
- Mutation: the Cog level 1 offer (`mutate hide`). Also `mutate` on a unit with no offer.
- Extraction: from the landing zone with 0 AP, and with the batch `move; extract`.
- Illegal tests: `play aim` with no enemy in sight, `attack` with 1 AP, `salvage` off a wreck, `mutate hide` for a unit with no offer.
- Retreat: all units extracted while the Brassback lived.

## What worked

- Rejected actions gave the reason and the legal list. Example: "'play aim' is not a legal action now: aim needs an enemy in sight."
- The batch stop rules worked. Example: round 2, the move onto the wreck woke Blightling f and stopped the batch before `salvage`.
- Flank and hit chance text showed each modifier. Example: "60% to hit (base 75, cover -25, flank +10)."
- Carapace text was clear. Example: "2 damage (carapace -1)" after Cog reached mutation level 1.
- Ship messages after a retreat listed the lost and recruited units. Example: "Brask is lost... The recruit Tilda [2] gets a basic mech."
- Salvage gave minerals and new cards as stated. Example: "+2 minerals" and "patch, patch" in hand.

## Problems

1. **Card discard looks wrong with the Brassback near.** The APEX rule says the Brassback does not count for the card discard. In expedition 2, round 2, Tilda ended her turn with the Brassback at (-6,2) and Tilda at (-1,-1), distance 5. The log says "Tilda discards the unplayed hand: brace, brace." The only other enemy, Blightling e, was dormant at distance 6. This needs a check.
2. **Attack damage deadlock.** The Brassback has 26 HP. A squad hit does 1 damage at mutation 0 to 1 (3 damage minus 2 carapace). No unit reached a mutation level that would ignore more carapace. The piercer needs apex parts, and apex parts come only from killing the Brassback. The campaign cannot reach a win in practice. I saw the Brassback go from 26 to 25 HP after several hits.
3. **Hunt trigger is not visible early.** In expedition 2, round 2, the log said "The Brassback starts hunting" when Ada reached the wreck at (-5,0). Before that, the SIGNS line gave only a 4-6 band. The trigger range (4 hexes) is in the rules, but the band text does not show that the Brassback is so close.
4. **Observe output is very long.** The JSON `tiles` list repeats every unseen hex in each call. Each call costs many tokens. A short list of seen hexes would help.
5. **The Ada salvage text is unclear.** "Salvage the wreck: discard the hand (aim, brace)" is correct, but a new player may not expect the hand to be lost before the wreck is reached. The action list shows this only at the moment of salvage.
6. **Minor: aim and attack need 3 AP.** I spent 1 AP on a move and then could not attack. The actions list shows "attack AP 2," which is correct. I think the card cost could show the total before the move.

## Balance

- **Too strong: the Brassback.** It hit for 6 at 75% to 85%. It killed Brask (6 HP) in one hit in round 5. Its hunt is fast. It moved 2 to 3 hexes per turn and reached the squad within 2 rounds.
- **Too weak: squad damage against the Brassback.** Each squad unit does 1 damage per hit. Lens (+5) and aim (+20) do not help against the carapace. Piston (+1) would only lift a hit to 2.
- **Blightlings.** A Blightling took 5 to 6 hits to kill (12 HP, 3 damage per hit). Blightlings hit hard too (4 damage at 85% with flank). Kills gave only 1 bio. The bio is needed for lens and piston.
- **Economy.** Two expeditions gave 5 minerals and 1 bio in total. Analysis of apex needs apex parts, and the piercer cannot be reached.
- **Never used:** harpoon (the harpoon wrecks were not reached), the Steam Heart mutation (offered, not chosen), `repair` (not used at all), `climb` (tested once in offer text only).

## Fun

- Interesting: the flank choices. Cog and Brask both flanked the Blightling. The hit chance rose from 50% to 80% over two turns.
- Interesting: the mutation offer after a kill. The choice of hide (+4 HP at once) saved Cog at 6 HP.
- Interesting: Brask braced and jabbed the Brassback. The message showed brace -20 in the threat line.
- Boring: many turns of 30% to 50% attacks by Ada at range 4. Each attack used all 3 AP and often missed.
- Boring: the Brassback fight was a slow loss. The squad could only retreat.
- Frustrating: the wrecks with harpoon were never reached, so the one carapace-ignoring option never appeared.