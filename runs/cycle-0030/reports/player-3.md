<!-- player 3 | seed 720639091 | ok true | agent turns 53 | 123 s -->
## Result

- Expeditions: 2 started. Expedition 1 ended in RETREAT in round 11. Expedition 2 is still open (ship state at round 5, not finished).
- Actions done: about 73 tool calls. About 45 game actions in expedition 1, about 20 in expedition 2.
- Kills: Blightling d (round 4, Brask), Blightling e (round 4, Sabeth). Brassback is still alive (3 HP at round 10, then roaming with 18 HP at round 7 when the expedition ended).
- Units lost: Brask (round 11, killed by the Brassback). Ada and Cog were extracted.
- Errors: no crash. Several illegal inputs were rejected with clear reasons.

## What I tried

- Ship: rejected buy before the stock allowed it. Analysed minerals and bio, researched plating and lens, fitted plating to Ada.
- Hired Sabeth on the ship and launched expedition 2.
- Movement: `go` to a wreck, `move`, `climb`, `flank`, `mine`.
- Attacks: `attack`, `play jab`, `play harpoon` (two in one turn), `play aim` followed by `attack`.
- Cards: `play brace`, `play aim`, `salvage` (gives 2 cards and 2 minerals).
- Mutation: `mutate claw`, `mutate plates` (at level 1 and 2).
- Extraction: Cog and Ada extracted at the landing zone.
- Repair: tested while an enemy was near (rejected) and at full HP (rejected).
- Batches: several `;` batches, including ones that stopped on a woken enemy and on a turn change.

## What worked

- Batch stops were clear. Examples: "enemy woke: Blightling d [7]", "an enemy died", "the turn of Ada ended".
- Hit chance text shows each modifier. Example: "85% to hit (base 75, flank +10)".
- THREATS line predicted the next attack correctly. Example: round 3, "Blightling d will attack Ada: 75% to hit" was right.
- HAND NOTE warned before cards were discarded at end of turn.
- Mutation level-up gave a clear offer. Mutations change the next attack. Example: after "mutate claw", the Brask attack text showed "+1 damage".
- Carapace text was clear. Example: "HIT for 1 damage (carapace -2)", then "(carapace -1)" after one mutation level.
- Extraction and RETREAT messages were clear. The end-of-run summary listed carried materials and lost units.
- Recruit text was clear: "Sabeth takes the mech bulwark. Tilda leaves the crew."
- `flank` text showed the flank bonus and the end hex.

## Problems

1. **Mutation offer appears on the wrong turn.** Round 6: the message "Brask reaches mutation level 1. Choose" appeared during Ada's turn. `mutate claw` was rejected during Ada's turn with "Ada has no bonus to choose now". The offer is for Brask. The state does not say "wait for Brask's turn". Suggest: show the offer only in the owner's turn, or name the owner in the rejection.
2. **Attack cost is hidden until it is needed.** In round 2 I sent `mine 2 -2; move 4 -2; attack 7`. The batch stopped after the move because the Blightling woke. The attack then needed 2 AP and only 1 was left. The `attack` action was not in the list. Suggest: show the attack cost in the wake warning.
3. **Map legend repair text is not fixed.** The legend said "+4 HP for the active unit" for Ada, and "+6 HP" when Sabeth was active. The text changes with the unit. This is correct but may confuse. Also "repair (2 AP …) needs no special hex" is shown on every turn.
4. **`go` stop message is unclear for wrecks.** In round 2 I called `go 4 1; salvage`. `go` stopped one hex from the wreck. `salvage` then gave "Cog is not on a wreck". The cause was the stop, not a mistake in `salvage`. A note "go stopped before the wreck" would help.
5. **Brassback carapace makes most attacks weak.** Basic attack 3 damage minus carapace 2 gives 1 damage. A jab does 1 damage. Even with plating and aim, the squad needed about 12 attacks to take 26 HP. See Balance.
6. **Turn order and "unknown enemy" lines.** The turn order lists many "unknown enemy" entries. The player cannot tell how many hidden enemies act before each known unit. This is hard to plan around.
7. **Blightling climb is shown only after it happens.** Round 4: "Blightling a climbs onto the ridge at (6, 0)". The enemy used a ridge that the squad did not see as a threat. The THREATS line did not warn about climbs.
8. **Ship result text is long.** After the expedition, the ship state repeats all the ship actions. The `act` result also includes the full ACTIONS list in the error block. Hard to find the new state.
9. **`patch` card not tested.** Ada held two `patch` cards from a wreck salvage. The squad was never adjacent to a damaged unit, so `play patch` was not used.

## Balance

- **Brassback too strong for a 3-unit squad at this stage.** It hit for 6 with 75% base chance. It took Brask from 10 to 0 in two hits. It also took Ada to 3 HP in one hit. The squad had no good way to reduce its damage before the hunt began.
- **Carapace too strong for basic gear.** Without piercer or mutation, each squad hit did 1 damage. Piercer (research needs apex parts) was not reachable in expedition 1. Apex parts only come from the Brassback itself.
- **Blightling too weak.** Each Blightling took about 3 to 4 attacks. Each attack did 3 to 4 damage. It was a fair fight, but slow.
- **Harpoon card is strong.** Two harpoon plays (2 AP) did 4 + 0 damage. One harpoon hit for 4. Harpoon is cheap (1 AP) and reaches 3 hexes.
- **Brace is strong.** Brace reduced the Brassback hit from 75% to 55%. Brace reduces hits on the braced unit only.
- **Pilot Sabeth.** Sabeth is a bulwark with a mechanic trait. Her `repair` heals 6 HP. The repair never ran in my test because an enemy was always near.
- **Ripper and rampart not tested.** Not enough minerals.

## Fun

- **Fun:** the Brassback hunt. The squad had to choose between fighting it and extracting. The ending with Brask at 4 HP and the boss at 8 HP was tense.
- **Fun:** the mutation choice. Scale Plates and Brass Claw changed the feel of Brask's attacks.
- **Fun:** the salvage of the wreck. The new cards (harpoon, patch) gave more choice.
- **Boring:** long walks with `go`. Moving 3 hexes per turn across fog took several turns. The map took many rounds before any fight.
- **Boring:** repeated 1-damage attacks on the Brassback. Each turn the same loop repeated.
- **Frustrating:** the squad had 4 minerals but no good use. The ship offered only 3-mineral pilots and 3-mineral mechs. Mineral cost is high relative to gain (1 per rock, 2 per wreck).