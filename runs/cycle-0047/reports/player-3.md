<!-- player 3 | seed 207165175 | ok true | agent turns 47 | 84 s -->
## Result
- Played expedition 1 on Rustmoor to VICTORY in round 14. The Brassback died to Cog's final attack, and Cog extracted with 5/10 HP.
- Ada died in round 11 and Brask in round 8. Both were replaced by free recruits (Tilda and Orrin) with the start mechs and no upgrades.
- Stock after the win: minerals 6, bio 3, apex parts 2. Iron Reach opened.
- About 66 of my 80 tool calls were used. I did not start expedition 2.
- No tool errors or crashes. Rejected inputs gave clear messages.

## What I tried
- Ship: analyse minerals, research plating, fit plating 1. Launched on Rustmoor.
- Movement: go, move, climb-blocked go onto a ridge, march not tried.
- Search on the boiler cache (Ada, round 2) and the surge cache (Cog, round 2).
- Mine on rocks (Ada and Cog, several times).
- Absorb on a blight pod (Brask, round 2). Took the eye mutation.
- Cards: brace, aim (with and without a target in range), jab (adjacent), surge, attack, and flank (Cog and Ada).
- Illegal inputs: move onto a non-adjacent hex, go onto a ridge, go onto an occupied hex, play aim with no aim card, and mine a non-adjacent rock.
- Ended turns with cards in hand while the apex was awake, and with no enemy in sight.
- Repair was listed but not used (no safe window).
- Did not try: escape, springs, lens, piston, Agna, Corvin, Sabeth, trap, leap.

## What worked
- Legal-action lists and error messages were clear. Examples: "go onto a ridge: go does not climb; walk next to it, then 'climb'", and "Cog already stands on (-2, 3)".
- The turn-open note on the landing zone ("Ada has 0 AP on a landing-zone hex; the turn stays open for 'extract'") was clear.
- The THREATS line gave hit chances and "(lethal)" warnings, which made the apex decisions readable.
- The flank preview and the attack preview showed the exact modifiers (cover, flank, aim, mutation).
- Surge worked as written: 3 AP → 4 AP net.
- Mutation choices showed their effects in the offer text.
- The mid-fight mutation levels and kill mutation gave a real reason to keep units alive.

## Problems
1. **Cards are silently lost at end of turn when the apex is awake nearby.** Ada round 4: "discards the unplayed hand (Brassback is awake, 6 hexes away): jab, aim". Cog round 5 and Brask round 6 did the same. Hand discards happened about 8 times in total. The HAND NOTE warning appears only when I call `actions`. Several discards happened right after an `end_turn` in a batch, with no preview. The rule that cards are kept only with no awake enemy within 6 hexes is not stated in the header.
2. **Boiler text and display disagree.** Ada searched the boiler cache in round 2, and the state immediately showed `AP 1/4` and `speed 3` (was 5). The effect text says "+1 max AP from the next turn". The display of max AP 4 came the same turn. Speed loss is immediate, as stated.
3. **Repair legality is hard to read.** The repair action is listed as "no awake enemy in sight within 6 hexes", but the apex was hunting throughout, so it was never usable. A line saying why it is locked would help.
4. **Brask's mutation offer text is inconsistent.** At level 1 the text says "its hits now ignore 1 carapace point". Later the eye bonus says "+10 to hit", while the lens research is +5. Plates/hide/claw are listed without reference to their numbers in the offer.
5. **Blight drives mutation for every unit.** All three units reached level 1 to 3 from blight alone (round 8), without kills. The "turns in N rounds" counter drops every round. There is little to decide about pods versus time.
6. **Mutation after the kill.** The apex kill added +2 to Cog and made it level 3 in the same turn. The offer came up after the turn had ended, so the bonus was picked later. The message order was fine.
7. **Apex hunting ends the card economy.** Once the apex is awake, each end of turn discards the hand, so players must spend cards every turn. The HAND NOTE says this, but there is no way to hold cards in that state.

## Balance
- **Brassback is hard for the squad.** It hits 75% for 6 on 10-HP mechs, so two hits kill a unit. Ada and Brask died to it, and Cog survived with 5 HP. It took about 12 rounds and 30+ attack actions to kill (28 HP, carapace 1).
- **Eye mutation is very strong.** Brask with eye had 90% with aim. Lens (+5) was never researched, so it is unknown whether it matters.
- **Aim is the best card.** +20 to hit made most attacks worth taking. Aim in hand with 1 AP left was wasted several times.
- **Cache items are useful.** The boiler and surge gave real options. Trap, barrel and springs were never used.
- **Blightlings never woke.** Six hidden enemies were on the map but did not engage. The apex was the only threat I met.
- **Not used:** pilots (Agna, Corvin, Sabeth), research (lens, piston, springs, piercer, escape), ripper and rampart mechs, the wreck salvage.

## Fun
- **Good:** the apex hunt. It came in from the SW over several rounds and forced a choice between retreat and fight. The 1-HP finish from 70% at 3 AP was tense.
- **Good:** the mutation offers. Picking eye or hide for a specific unit felt like a real decision.
- **Boring:** the first 3 rounds were mostly walking to caches, with no enemy in sight. Little happened until the apex woke.
- **Frustrating:** losing a full hand at end of turn with no warning in the moment. The hand is the main decision space.
- **Frustrating:** Ada (5 HP) was left in reach of the apex on round 10. The move options gave no safe retreat, and nothing told me the apex's speed beat Ada's.