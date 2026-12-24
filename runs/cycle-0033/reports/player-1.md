<!-- player 1 | seed 573292127 | ok true | agent turns 52 | 135 s -->
## Result

- Expedition 1 on Rustmoor ended in DEFEAT in round 17.
- The apex (Brassback) was destroyed in round 16. No squad unit extracted, so the run was a defeat.
- Actions: about 60 unit actions. I used analyse, research, fit, go, move, climb, mine, salvage, attack, jab, harpoon, flank, play aim, play brace, mutate, and end_turn.
- Errors: 4 rejected inputs. All of them gave clear reasons.
- I did not test buy, hire, select, repair, patch, or a second expedition.

## What I tried

- Ship: analyse minerals, research plating, fit plating 1, launch.
- Movement: go to a far hex, move to an adjacent hex, climb a ridge, and go to a wreck.
- Salvage (wreck, +2 minerals) and mine (rock, +1 mineral), with and without AP left over.
- Attacks at range 1, 2, 3, and 4, and the jab, harpoon, and flank actions.
- Cards: play aim, play brace, and play jab. Aim needs 2 AP or more.
- Mutation choices: mutate claw, plates, eye, hide, and heart.
- Illegal inputs: move to a hex that was not adjacent, mutate when the offer was not open, and attack with 1 AP left.
- Turn order: observed that only the active unit shows AP.

## What worked

- Rejected actions gave clear messages, for example "distance 5; Ada's range 4".
- Previews matched the real results. Attack at distance 4 showed 20%. After a move to distance 2 it showed 30%.
- The HAND NOTE and NOTE lines warned about discards and AP shortage.
- Flank, harpoon, and aim worked as the text described. Flank added +10 and the preview showed it.
- Enemy threat lines ("will attack X: 75% to hit, lethal") helped plan each turn.
- Salvage and mine both gave minerals, and the wreck hex could be reached with go.
- The expedition end text listed the lost materials and the lost units clearly.

## Problems

1. **Mutation rises every round, with no fight.** Cog went 6, 7, 8 across rounds 9 to 11. Ada went 3, 4, 5 across rounds 8 to 10. The rules text does not mention this. Units can turn into enemies by time alone.
2. **"Mutation level ignores 1" is unclear.** The attack text said "carapace -0, mutation level ignores 1". It did not say which mutation level. Ada needed level 2 for this effect. The result was that the apex carapace (1) did not reduce damage.
3. **Salvage discards the whole hand.** Ada salvaged in round 2 and lost aim, aim. The new cards were patch, patch. The text says "discarded", but it does not warn before the action.
4. **Unplayed cards are lost at end of turn.** This happened often: jab, brace, aim, harpoon. The HAND NOTE helped, but a card that costs 1 AP is lost at end of turn if no target is in range.
5. **Kill warning is incomplete.** Cog's warning said "[a kill gives Cog mutation 15: Cog turns at the start of its next turn]". It did not say that the kill ends the run in defeat when no unit can still extract. I took the kill with 2 HP left, and the game ended one round later.
6. **Turned unit is not explained in the state.** After round 17 the state line said "Turned Cog [3]". There was no turn of mine to see its stats. The rules do not say if a turned unit blocks the way to the landing zone.
7. **Patch card was never playable in my run.** Ada never lost HP while the patch card was in hand. I could not test the patch rule.

## Balance

- **Too strong:** Blightling. It hit at 75% on plain hexes for 4 damage. It killed Brask (bulwark, 10 HP) in three hits. Brace only cut its hit to 55%.
- **Too strong:** Brassback. It hit at 75% for 6 damage. It took Ada from 17 to 0 HP in two hits.
- **Too weak:** Squad damage. Basic attacks dealt 3 to 4 damage against 28 apex HP. Many attacks missed at 50% to 70%. It took about 9 squad attacks to destroy the apex.
- **Too weak:** Range penalty. Each hex of distance cost 10% to hit. The strider with range 4 was only useful at range 1 to 2.
- **Never used:** Ada's patch, the repair action, the buy and hire actions, and the piercer and lens upgrades (I did not research them).

## Fun

- **Interesting:** The flank plus aim plus harpoon combo. Cog flanked, then attacked at 70%. Later, harpoon (ignores carapace) plus attack took the apex from 12 to 4 HP in one turn.
- **Interesting:** Salvage and mine gave extra minerals while the squad moved.
- **Interesting:** The apex hunts only after a unit comes within 4 hexes. Ada and Cog could approach it on their own terms.
- **Boring:** Many turns with one or two misses and no change to the map. The blightling fight from round 3 to round 7 took most of the time. Brask died there without a clear choice from me.
- **Frustrating:** The mutation growth without combat. Units turned into enemies while the squad waited. This left little time to finish the apex and extract.