<!-- player 3 | seed 575518250 | ok true | agent turns 27 | 72 s -->
## Result
- Expedition 1 on Rustmoor ran 8 rounds and ended in RETREAT. Brask was extracted in round 5, Cog in round 7, and Ada in round 8. The Brassback was alive at 15/28 HP, so no victory. Materials carried home: 3 minerals, 1 bio.
- About 33 of 80 tool calls used. No errors that broke the session. The only rejections were my own bad inputs (a 7-action batch, which is over the 6 limit, `move 9 9` off-map, and an out-of-range `attack`).
- Ship: analysed minerals and bio, researched plating and lens, fitted plating to Ada. Ada's max HP went to 13.

## What I tried
- Ship: analyse, research, fit, launch.
- Movement: `move`, `go` (3-step and 2-step), `flank` (Ada, Cog), `mine` (rock to scrub, +1 mineral, 3 times).
- Cards: `play brace` (Cog, Brask), `play aim` (Ada, Brask), `play jab` (Cog).
- Attacks: `attack 10` at range 1 and range 5; a flanked melee attack; Brask's aim + attack for 95%.
- Caches and pods: `search` on the barrel cache (Ada got range 4→5), `absorb` on a pod (Cog got mutation 3, level 1).
- Mutation: chose `mutate eye` for Cog and Ada.
- Extraction: Brask at 4 HP stepped onto the landing zone and extracted; Cog at 4 HP did the same; Ada extracted at 7 HP.
- Not tried: steam trap, surge, leap, escape, repair, seismograph, piston/piercer, any second planet or hired pilot.

## What worked
- Flank: "Squad attacks on a flanked enemy get flank +10" shows up in the hit preview and in the result line. Clear and useful.
- Threat lines are accurate. "will attack Brask: 75%, 6 damage (lethal)" matched the real hit next turn.
- Extraction on an L hex at 0 AP works as described. Cog and Ada extracted correctly and the run ended cleanly.
- Hit preview breakdowns (base 75, flank +10, distance -40, mutation +10) make the odds easy to read.
- The `[wakes Brassback]` warning on a move was helpful.
- Materials carry-over after RETREAT matched the rules text (extracted units bring materials home).

## Problems
1. **`play aim` accepted with no target in range.** Round 3, Ada moved to (3,-2) and played aim with the apex at distance 6. The card and 1 AP were spent and the aim ended with the turn. The actions text warned "[no target in range now: aim ends with this turn]", but the play still went through. Suggest rejecting it or asking for confirmation.
2. **Cards are discarded every turn while the apex is awake.** The hand note warns about this, but it is unavoidable: in rounds 4–7 Ada and Cog lost their jab and aim cards each turn because the apex stayed in range and jab needs an adjacent target. Playing the card is the only way to keep its value. This made the hand feel wasted.
3. **Range penalty is extreme and not explained.** Ada's attack at distance 6→5 was shown as "10% to hit (base 75, cover -25, distance -40)". At distance 2 it was 85% with flank. The distance penalty is huge and not in any help text. Range 4–5 mechs (strider, barrel) are effectively useless against the apex.
4. **Cover text is confusing.** Mining a rock says "it becomes scrub (passable, cover -25 for a unit on it)". Is negative cover good or bad for the unit?
5. **Turn-order text is hard to follow.** "(acted: unknown enemy > Ada [1] > ...)" mixes acted and pending units and is hard to scan.
6. **Mutation without kills.** Cog's mutation rose from 3 to 5 without kills (the blight counter rose by 1 per round). The "turns in N rounds" number drops with each round, which is useful. But the mutation level-up message appeared at round 1 from a pod, and the bonus offer stays open across rounds. That is fine, but clearer text on what "bonus" means versus "level" would help.
7. **Brask and Cog were both at 4 HP by round 6.** The apex hit each turn at 75% for 6. The team had no way to heal in the field (repair needs no awake enemy within 6 hexes).

## Balance
- **Too strong:** the Brassback (28 HP, 6 damage, 75% to hit, hunts once within 4 hexes) hit every turn. It killed no one, but it took about 6 HP from one unit per turn. The starting squad could not kill it in 8 rounds.
- **Too weak:** the basic 3-damage mechs with plating did 2–3 damage per hit, and the apex's carapace 1 removed 1 of that. Jab is 1 damage vs a carapace. Range attacks at distance 3+ are close to 10%.
- **Strong:** Cog's first pod (absorb) at round 1 gave the Lens Eye bonus (+10 to hit), which made the Cog's melee attacks 95%.
- **Never used:** cache items (trap, surge), leap, escape, repair, seismograph. Start resources (4 minerals, 2 bio) only buy plating and lens, so most of the tree was unaffordable.

## Fun
- Flanking with a partner and then attacking at 85% was the best turn: flank in round 5 and round 7 felt like real tactics.
- The extraction choice at low HP (Brask round 5, Cog round 7) was a real decision, with the apex chasing.
- The apex chase and the apex-sign line made the hunt feel alive.
- Boring: waiting for the apex to come into range, and the cards being thrown away while the apex was out of reach.