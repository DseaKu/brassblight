<!-- player 2 | seed 472064259 | ok true | agent turns 57 | 120 s -->
## Result
- One expedition on Rustmoor, played from round 1 to round 16, ended in **VICTORY**. The Brassback died in round 15 and Ada and Brask extracted in round 16. The run used about 63 of the 80 tool calls.
- Materials came home: 3 minerals, 2 bio, 2 apex parts. The pay added 3 minerals, and Iron Reach opened.
- Cog died in round 14. Its replacement, Tilda, gets the start tinker with no upgrades.
- Errors were all mine: an over-long batch (7 actions, rejected cleanly), a move to a non-adjacent hex, and a `mutate` sent during another unit's turn. None were game bugs.
- Not finished: a second expedition, the Iron Reach planet, and the research and hire options beyond plating/lens.

## What I tried
- **Ship:** `analyse minerals; research plating; fit plating 1`, then `analyse bio; research lens`. Lens could not be fitted because minerals ran out.
- **Movement:** single moves, `go <hex>` multi-step paths, moves that stopped at 0 AP, and a `go` onto a landing-zone hex (the turn stayed open for extract, as the text said).
- **Cards and actions:** `play brace`, `play aim`, `play jab`, `play surge` (Brask: 4 AP in one turn, as stated), `attack` alone and combined with `play jab` in one batch.
- **Caches and pods:** `search` on a perk barrel and a one-use surge cache, `mine` on rocks, `absorb` on a blight pod, and `repair` (2 AP, +4 HP).
- **Mutations:** every mutation offer was taken at least once (eye, claw, hide, regrow, plates, heart not chosen).
- **Illegal inputs:** `move 5 5` (not adjacent), `mine` on plain, `play jab` without a jab card, `mutate` out of turn. All were rejected with useful messages.
- **Not tried:** flank, harpoon, leap, trap, escape, Sabeth's repair, hire, and the seismograph.

## What worked
- The error messages were specific. They gave the reason and often the legal alternatives, for example "Brask has an open offer… (Brask chooses in the turn of Brask)".
- The kill-mutation warning worked well. Ada's jab showed "[a kill gives Ada mutation 15: Ada turns at the start of its next turn]" and I held the killing blow. Brask then landed the kill with a 1-AP jab.
- The hit-chance breakdown (base, cover, flank, distance, brace, mutation) made every roll readable.
- Brask's surge into two basic attacks (8 damage in one turn) was a clear, satisfying turn.
- The RETURN line with the nearest landing hex and the extract order made the end easy.

## Problems
- **Misleading mutation text.** Brask's level-1 offer event read "(its hits now ignore 1 carapace point)", but the offer was hide/claw/regrow. Ada's level-3 attacks then read "carapace 1 ignored: Ada has mutation level 3". The carapace-ignore effect is not tied to any listed bonus, so the player cannot tell what gives it.
- **Mutation offer text does not match the bonus.** Claw is described as "+1 damage on the basic attack (not on jab)", but the level-1 event said the carapace effect came with it.
- **Cards discarded with no use.** Cog's aim and jab were discarded at end of turn in rounds 2–4 because a Blightling was awake within 6 hexes, but Cog was too far to use them. The end_turn preview does say "discarded", but nothing warns that the hand is wasted and no range check is shown for the cards.
- **Brassback woke silently.** My `move 0 -3` in round 10 made the Brassback "notice the squad and start hunting (out of sight)". The move result gave no warning, while earlier moves had shown "[wakes Brassback]" tags. I had not checked the actions list first, so this is partly my fault, but the warning appears to be missing in some cases.
- **Regrow switch-off is abrupt.** At mutation 12 Ada's text changed to "Regrowth is off" with no earlier warning that the bonus shuts off at 12.
- **Missing information.** The state never says how many rounds a hidden Blightling needs to find the squad. Hidden enemies were only signalled as "senses movement" within 4–6 hexes.
- **Decks run out.** Ada's and Cog's draw piles hit 0 by round 6, and their discards only reshuffled when needed, so a unit can be left with empty hands on key turns.
- **`go` gives no hint of rejection.** `go -4 0` and similar moves worked, but a `go` onto a far unknown hex gave no clear route info.

## Balance
- **Brassback is very strong.** 28 HP, 6 damage at 75% against 10–17 HP units. It killed Cog in one hit at 4 HP and nearly killed Brask. Three units needed about 10 rounds to kill it.
- **Blight pressure is high.** The counter rose 1 per round from round 6. Every unit reached mutation 12–14 by round 14, and Brask and Ada were at 14 and 13 at the end, close to turning. Kills (+2) and pods (+3) stacked on top of this.
- **Blightlings are weak but accurate.** Blightling a hit 75% for 4 on plain ground. Each kill took 3 attacks.
- **Hit chance is very distance-sensitive.** Ada's shots at distance 5 were 10–20%, at distance 3 about 55–65%, and adjacent with mutation 85–95%.
- **Upgrades were under-tested.** Plating helped (Ada 13 HP). Lens was never fitted. Piston, piercer, springs and escape were never researched.
- **Never used:** the steam trap, Sabeth's repair, and the flank action.

## Fun
- **Interesting:** the Brassback fight. It was a real trade (Ada's jab, Cog's claw, Brask's surge) and the kill decision with the mutation warning felt tense.
- **Interesting:** the surge test, since two basic attacks in one turn is a big payoff.
- **Boring:** rounds 1–8 were mostly walking, end_turn and single shots at 10–20% chance. Only one Blightling ever engaged. Five of the six hidden enemies never appeared, so the map felt empty.
- **Frustrating:** Cog's hand being discarded twice while nothing was in range, and having to wait several rounds with no visible threat while the blight counter ticked up.