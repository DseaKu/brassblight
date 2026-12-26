<!-- player 1 | seed 591610346 | ok true | agent turns 39 | 69 s -->
## Result
- Played expedition 1 on Rustmoor through round 10, with the Brassback (apex, 28/28 HP) still alive and not yet engaged. I stopped at about 60 of 80 tool calls, so the session is not over and the apex fight is untested.
- Kills: 2 Blightlings (round 6 and round 7). Bio material went from 2 to 4 and minerals from 0 to 5.
- Actions done: about 25 game actions across analyse, research, fit, go, move, search, salvage, mine, absorb, mutate, play (surge, harpoon, aim, jab, brace), attack, flank, repair, and end_turn.
- No crashes. Some rejected inputs gave clear errors.

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch`.
- Round 1: walked Ada, Cog and Brask toward wrecks, caches and pods.
- Round 2: Brask took the boiler cache at (3,-1). Ada searched the surge cache at (-4,4) and played surge. Ada salvaged a wreck at (-5,4). Cog mined a rock and absorbed a pod at (-4,2). Brask absorbed a pod at (3,-2).
- Mutations: Cog took regrow and later hide. Brask took plates, claw. Ada took hide, plates.
- Rounds 3 to 7: harpoon, aim + attack, jab + attack, flank + jab, and a 2-AP Brask kill on a Blightling.
- Rounds 8 to 10: repair (Ada and Cog), a deliberate end_turn with unused AP, and the first sight of the Brassback at (-5,-3).
- Illegal input: `move 9 9` (off map) and `attack 9` at distance 5 with range 4. Both gave clear rejection text and a legal-action list.

## What worked
- The batch stop rules are clear. Batches stopped on "enemy woke", "lost HP", "reached mutation level", and "came into sight" as documented.
- HAND NOTE and NOTE lines before end_turn were very useful. They warned that harpoon cards would be discarded, and that "1 AP left, an attack costs 2".
- Hit-chance breakdowns (`base 75, flank +10, aim +20, cover -25`) make the tactics easy to read.
- The THREATS section, with "(lethal)" and "will move to X, then attack", made the blightling pressure on Ada clear.
- Cache and wreck effects are concrete and useful: surge (2 AP net +1), harpoon cards from salvage, and the pod absorb.
- Repair works as described (+4 HP, no awake enemy within 6 hexes).

## Problems
1. **Ada ended round 3 with 3 AP unused (`end_turn`).** I ended with no enemy in sight, and then two Blightlings came out of the fog and attacked Ada. That was my mistake, but the game gave no warning that the squad was about to be surrounded. A "signs within 4-6 hexes" warning had been showing for several rounds.
2. **Hand refill is unclear.** After salvage, Ada's discard pile was 2 and the hand was 2 harpoons, with a draw pile of 4. In round 4 the hand stayed at 0 cards after the harpoons were played, and the draw pile did not refill until the next turn start. Cog's hand was also empty at the start of round 4 with 2 discarded cards and 4 in the draw pile. The rules for when cards are drawn (turn start, end of hand, or shuffle) are not stated anywhere.
3. **Jab damage is 1, not the unit's damage.** Brask's "play jab" showed "1 damage" against Blightlings, while the attack showed 3. The state text does not explain why jab is 1 (the jab card looks like a flat 1), so it looks like a bug or at least an unexplained rule.
4. **Boiler speed.** After Brask took the boiler perk, the UNITS line showed `speed 1` immediately. The perk text says "speed changes from next round". The two statements disagree.
5. **Cog's hand note warned "jab needs an adjacent enemy", but the card stayed.** Fine, but the discard happens silently at end of turn for all cards that cannot be played. Not a bug, but easy to lose cards.
6. **The Brassback's "roaming" status is ambiguous.** It was 4 hexes from Cog and moved to (-6,-2) with no attack. It says "does not attack" and "starts to hunt within 4 hexes", but the "wakes" tag is absent on `move`, so the wake condition is hard to plan around.
7. **Blight tracker.** Ada's "turns in 19 rounds" dropped to "turns in 8 rounds" by round 10. The number changes with each kill and pod. That is documented, but the mutation level rises fast (Brask reached level 3 by round 9 while the blight meter was only 4/15). The blight meter and mutation are different numbers, and the text does not make that clear enough.
8. **Mutation offers stack.** Brask had an unchosen level-2 bonus and a level-3 offer at the same time, and I picked one at a time. The MUTATION line appears but does not say how many offers are pending.

## Balance
- **Too strong:** Blightlings hit hard on flanked targets. Ada went from 13 HP to 1 HP in three enemy turns while the squad was spread out. Two Blightlings (4 damage each, 75 to 85% to hit) were enough to nearly kill a strider.
- **Too weak:** Jab (1 damage) is almost useless against 12-HP enemies. Aim (+20) helped, but it costs 1 AP for each card.
- **Never used:** the trap (one-use item, not reached), springs, the escape device, and the Brassback fight itself.
- **Mutation pace:** pods and kills push mutation fast (Cog 0 to 6 in 6 rounds). Mutation 12 is the threshold for regrow, so the choice is real.

## Fun
- **Interesting:** pods and wrecks give real choices. Absorbing a pod gives mutation and bio material at once, and the cost is visible.
- **Interesting:** flanking and aim combos made the 2-AP attacks feel tactical, especially Brask killing a 2 HP Blightling after two flanks.
- **Boring:** long walks with `go` through empty fog, and rounds where nothing is in sight and every unit just ends its turn.
- **Frustrating:** the 3 AP lost on round 3, and the hand that vanished (empty hand with 4 cards in the draw pile). Both felt like the game was hiding information.