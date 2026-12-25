<!-- player 4 | seed 311997355 | ok true | agent turns 37 | 99 s -->
## Result
- Expedition 1 (Rustmoor, Brassback 28 HP): 11 rounds, ended in **RETREAT**. Brask extracted in round 5, Cog in round 7, Ada in round 11. The Brassback finished at 10/28 HP. Materials banked: 1 bio.
- Expedition 2 (Fume Fen): only round 1 played (Ada, Cog and Brask moved, Cog searched a trap cache). I stopped there to stay within the tool budget. The expedition is still open.
- About 37 tool calls used. No SESSION OVER message. No crashes. Several rejected inputs, all with clear messages.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1`, then an illegal `fit plating 2` with 0 minerals (rejected correctly). Later `analyse bio; research lens`, then an illegal `fit lens 1` with 0 minerals (rejected correctly). Also `select fumefen`.
- Movement: multi-step `go` to caches, pods and a far hex. It stopped when AP ran out or when the Brassback came into sight.
- Cards: `play brace`, `play aim` (with and without a target), `play jab`, `play surge`, `play trap` (listed, not triggered).
- Items: `search` on a surge cache and a trap cache. Items show as "surge x3" / "trap x3".
- Combat: `attack` on a Blightling (killed it with Brask), on the Brassback with Ada, Cog and Brask. Flank was used once (Ada's attack got +10).
- Mutation: Ada took `mutate hide` at mutation 3 and `mutate claw` at mutation 6 before extracting.
- Extraction: Brask extracted alone at 2 HP (materials kept). Cog extracted at 0 AP after moving onto the landing zone.
- Turn-ending: auto-end at 0 AP, and manual `end_turn` with 1–3 AP left.

## What worked
- The batch syntax was reliable: `play aim; attack 10`, `move ...; extract`, `mutate hide; play aim; attack 10`. It stopped at the right places (apex sighting, turn end, open turn on L).
- Extracting a damaged unit alone to bank materials worked: "Extracted: Brask" and the squad kept fighting.
- The NOTE and HAND NOTE lines ("an attack costs 2", "these cards would be discarded") were helpful.
- The surge math is clear: "net +1 AP after the cost", and the attack ended with "AP left: 0 ... OPEN TURN" on L.
- The apex sign with "hidden by rock or ridge" and the threat line "(lethal)" both helped.
- The reported distance and cover modifiers ("distance -30", "cover -25") made the odds easy to read.

## Problems
1. **Hand rules are hard to follow.** The hand refills to 2 only at turn start, and only when the hand is empty. Ada stayed on "aim, jab" with draw pile 4 for several rounds. At turn end the message differs: Ada "keeps the unplayed hand (no awake enemy in sight was within 6 hexes at the start of the turn)", while Cog "discards the unplayed hand" in the same situation. The rule for keeping or discarding is not stated in one place.
2. **Discard and shuffle timing.** "Cog shuffles 6 discarded cards into a new draw pile" appeared at the start of a turn, not when the draw pile ran out. Draw pile 0 with a hand of 2 is also confusing.
3. **Error output is huge.** Each rejected action repeats the full ship state, the market and all actions (about 3,000 tokens). The line "Rules: call observe." is appended to errors with no added information.
4. **Flank costs a whole unit's turn.** `flank 5 1` (1 AP) was offered to Cog with 1 AP left. It leaves 0 AP, so the flanker cannot attack. The offer is legal but almost never useful, and this is not explained.
5. **Apex hunting starts silently.** "The Brassback notices the squad and starts hunting (out of sight)" appeared during Cog's move. The batch stopped, but the apex's position and speed were not shown until the next observe.
6. **Blight counts all units.** Ada went from 0 to 6 mutation with 0 kills and 0 pods, just from the shared blight. The message says "mutation 3 = blight 3 + 0 from kills", so the blight is clear, but the roster line "turns in 9 rounds" can be misread as a time limit on the unit.
7. **Ship economy stalls.** After the first expedition the stock was 0 minerals and 1 bio. There was no way to buy or fit anything, and the only source was mine/salvage, which I did not test.

## Balance
- **Brassback is too strong for three starting mechs.** It hit 75% for 6 on open ground and killed a 10-HP unit in two hits. Its 28 HP with carapace 1 means basic attacks do 2 damage, and jab does 1. The fight needed about 10 attacks.
- **Aim is the best action.** `play aim` (1 AP, +20 to hit) followed by an attack gave 95% and was the only way to deal 3 per turn. Without it the units got 55–75%.
- **Mutation carapace-ignore is a large buff.** Ada's hits went from 2 to 3 damage. The Brassback went 16→13→10 over three turns of Ada attacks.
- **Blightlings are dangerous.** One Blightling (4 damage, 75% to hit) took Brask from 10 to 2 HP across two turns.
- **Never used:** escape, springs, seismograph, piercer, mine, salvage, absorb, repair, leap.

## Fun
- **Interesting:** the surge decision. Ada used surge at 1 AP to move two hexes and still attack a Blightling at range 4. It felt like a real choice.
- **Interesting:** extracting Brask at 2 HP to keep the materials, then running the fight with two units. It felt like a real tactical call.
- **Tense:** the Brassback hunting after Cog moved within its range, and Cog having to walk back to the landing zone to extract at 4 HP.
- **Boring:** Ada and Cog trading 2–3 damage per turn against a 28-HP apex. The fight was long and mostly the same each turn.
- **Boring:** the Blightlings came one at a time, so only one was ever in play for most of the fight.