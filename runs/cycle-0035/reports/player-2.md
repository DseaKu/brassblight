<!-- player 2 | seed 964934244 | ok true | agent turns 45 | 99 s -->
## Result

- Rounds played: 12 (expedition 1 on Rustmoor, VICTORY in round 12).
- Actions: about 45 game actions, including ship setup, movement, searches, mines, attacks, cards, items, mutations, repair, and extraction.
- Errors: no crashes. Four rejected inputs, all with clear messages: an out-of-range `move`, a `search` off a cache, a `play aim` with no aim card, and an unaffordable `buy`.
- Stopped at about 48 of 80 tool calls, after the VICTORY.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Also tested an unaffordable `buy ripper 1`.
- Movement: `go` to a cache, `move` to an illegal hex, `climb` onto a ridge, `mine` a rock.
- Caches: `search` for a bore item (Ada) and a surge item (Cog).
- Cards: `play aim`, `play brace`, `play jab`, `play bore`, `play surge`.
- Attacks: `attack` from range 1, and `play aim; attack` and `play bore; attack` combinations.
- Apex fight: several units attacked Brassback from the ridge and from plain hexes.
- Blightling fight: Cog killed one Blightling after several turns.
- Mutations: chose bonuses at levels 1, 2 and 3.
- Ending: repair, `go` to the landing zone, and `extract` for all three units.

## What worked

- The "go" and "batch" actions worked well. They stopped at the right moments (enemy wakes, apex starts hunting, unit reaches a new mutation level).
- Attack previews were clear. They showed hit chance, cover, height, flank, aim, and carapace effect before each attack.
- Warnings were helpful: `[wakes Blightling b]` before a move, the THREATS section with lethal flags, and the HAND NOTE before a turn ended.
- Bore worked as described. Ada's bore attack did 3 damage against carapace 1, where a normal attack did 2.
- Surge worked as described: 1 AP cost, +2 AP, net +1 AP.
- Ridge climbing gave +15 to hit from high ground. Brask's jab from the ridge showed "height +15".
- Repair was legal once no awake enemy was in sight.
- The RETURN hint gave a usable order of `go` and `extract` calls.
- Victory paid out: 3 minerals plus the expedition materials, and Iron Reach opened.

## Problems

1. **Carapace text is unclear.** Ada attacked Brassback at mutation level 1 (round 8). The result said "carapace 1: no effect (mutation level 1 ignores it)". The mutation bonus list does not mention carapace. The player cannot tell which mutation gives this effect, or whether it is permanent.
2. **Mutation level text is confusing.** Ada's state in round 12 said "level 3, all 3 bonus levels reached, 1 bonus to choose". It is unclear whether a level-3 unit still has a free choice, and what "all 3 bonus levels" means.
3. **Mutation level 1 is not explained.** Brask and Cog reached "level 1" at mutation 3. The rules text does not list the levels or their effects.
4. **Aim is listed with no target.** Cog's legal actions in round 4 showed `play aim` with "[no target in range now: aim ends with this turn]". This is useful, but it is odd that the card is legal at all with no target.
5. **Cache under the apex is hidden.** The apex stood on the perk boiler cache at (6,-6). The cache was not shown as "C" on the map while the apex stood there. It appeared again after the apex died. The CACHES line still showed it, so the state was consistent, but the map was not clear.
6. **Kill mutation is large.** A kill gives +2 mutation. Cog went from 4 to 6 on one Blightling kill. Ada gained +2 on the apex kill. The state does not explain the size of this gain before the kill, except for a warning at 12 or more.
7. **Hand discard is hard to see.** At the end of several turns, unplayed cards (for example "aim, jab") were discarded. The HAND NOTE shows this, but the rule for when a card is kept or lost (no awake enemy in sight within 6 hexes) is only in the end-of-turn text.
8. **Blight counter has no effect here.** BLIGHT rose from 0 to 7 during the expedition. No unit turned into an enemy. The BLIGHT line does not show how many rounds remain before a unit turns, except through the "turns in N rounds" field.

## Balance

- **Brassback was strong.** It hit for 6. It hit Brask to 4 HP in round 7. It needed about 8 rounds of attacks to die, because carapace 1 reduced each hit by 1 for most of the fight.
- **Bore was the best item.** It added 1 damage per use. Ada had 3 uses and used 2.
- **Brask (bulwark, damage 3, range 1) was weak.** It needed the ridge and flank bonus to hit well. Its main value was absorbing hits.
- **Blightlings were tough for their damage.** One Blightling (12 HP, 4 damage) needed 3 turns of attacks from Cog. Cog took 4 damage twice.
- **Five Blightlings never engaged.** Only one came to the squad. The rest stayed out of sight for the whole expedition.
- **Ship options were not used.** I had 4 minerals and never bought a mech or hired a pilot, so the ship economy was not tested.
- **Never used:** lens, piston, piercer (no bio or apex analysis used), agna, corvin, sabeth, rampart, ripper, harpoon, patch, and flank.

## Fun

- **Interesting:** the apex fight. The ridge, the bore item, and the choice of aim or attack each turn created real decisions.
- **Interesting:** the surge timing. A +2 AP burst let Cog attack, jab, and brace in one turn.
- **Interesting:** the mutation choices. Thick Hide saved Cog and Brask from a lethal hit at 2 and 4 HP.
- **Boring:** the long walk from the landing zone to the apex. Several turns passed with only one move and no fight.
- **Boring:** the bulwark's damage. Brask spent many turns repeating the same jab or attack, with little variety.