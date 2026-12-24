<!-- player 4 | seed 375074839 | ok true | agent turns 45 | 132 s -->
## Result

- Expedition 1: RETREAT in round 6. Brask, Ada and Cog extracted. The Brassback stayed alive (26/26 HP). One Blightling was destroyed. Materials carried home: 2 minerals, 1 bio material.
- Expedition 2: RETREAT in round 6. Brask and Ada extracted. Cog was destroyed by a Blightling. The Brassback stayed alive. No kills. Materials carried home: 4 minerals.
- Ship: analysis, research, fit, buy and launch all worked. Cog's replacement recruit (Tilda) appeared as expected.
- About 50 tool calls used. No crashes. Several rejected inputs gave clear messages.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1; launch`. Later: `analyse bio; research lens; fit lens 1; fit plating 2; launch`.
- Movement: `go` to wrecks, multi-hex `go`, `go` that stopped on enemy wake, `move` onto a wreck.
- Cards: `play aim` with an attack, `play brace`, `play jab`, `play harpoon` (2 hits), `play aim` with no enemy (rejected by the rules).
- Actions: `attack` at range 1 and range 4, `flank` then `attack`, `mine` a rock, `salvage` (wreck and non-wreck), `repair` at full HP (rejected), `extract` on the landing zone with 0 AP, `end_turn` with AP left.
- Turn order: several units in one batch (`go ...; go ...; go ...`). The batch passed correctly to the next unit.
- Retreat: all units left the map through the landing zone. The Brassback was never killed.

## What worked

- Batch actions with `;` ran correctly. Stop messages were clear.
- Hit chance breakdown in each attack line (base, cover, flank, aim, lens, distance) helped a lot.
- THREATS line showed the next attack and its hit chance. This made choices easy.
- `[wakes ...]` tags on move options warned before a wake.
- Flank worked well. Flank plus cover gave a 60% hit chance on a Blightling.
- Harpoon (from a wreck) hit for 4 and ignored the carapace. It was the best damage source.
- Mine gave +1 mineral and cleared a rock next to the unit.
- Salvage gave +2 minerals and two new cards, as the text said.
- Extract on a landing-zone hex worked with 0 AP.
- The RETREAT and DEFEAT messages stated the material result.

## Problems

1. **Observe output is very large.** The JSON `tiles` list has about 400 entries every call, including unseen hexes. This makes each call costly. The text map is enough.
2. **Hand discard is easy to miss.** At the end of a turn, unplayed cards are discarded when an awake enemy is within 6 hexes. Cog lost `aim` and `brace` in expedition 1, round 2, after spending all its AP on attacks. The HAND NOTE warns, but the rule is hard to remember.
3. **Hunting Brassback did not move for several rounds.** Expedition 1: state "hunting" at (8,-6), no move in rounds 4 to 5. Expedition 2: "hunting" at (-5,-3) for rounds 2 to 3. The THREATS line said "walks toward the nearest squad unit". It is unclear why it waited.
4. **Units show "AP 0/3" before their turn.** The UNITS list shows the old AP of units that have not acted yet this round. This looks like an empty turn at first.
5. **"Brask senses ... 2 hidden" and the SIGNS line.** The sign for a hidden enemy does not show its exact count in some lines. This was fine, but it needs a clear rule.
6. **Repair gate is not shown in the UNITS line.** The `repair` JSON shows `legal: false` only when the enemy is near. The reason (awake enemy within 6 hexes) is only in the error text.
7. **Mutation after a kill is not explained in the first turn.** Brask gained "+2 mutation for the kill" but mutation 2/15 gives no bonus yet. A new player may not know when the next level comes.
8. **No way to see the Brassback's full HP cost to kill.** The attack line shows "1 damage (carapace -2)". It does not show how many hits are needed to kill it at the current level.

## Balance

- **Brassback too strong for the start squad.** At mutation 0, each attack does 1 damage. With 26 HP, a kill needs about 26 hits. The Brassback does 6 damage with 75% to hit. Both expeditions ended in RETREAT. No VICTORY was possible without a higher mutation level.
- **Mutation is slow.** Kills give +2 each. A level needs 3 points. Blight starts only in round 6. The squad cannot reach level 1 before the Brassback hunts.
- **Harpoon strong but rare.** Harpoon (4 damage, ignores carapace, 75% to hit at range 1) is the best attack. It only comes from wrecks, and each wreck gives 2 cards.
- **Blightling balanced.** 12 HP and 4 damage. Three attacks were needed to kill one. It hit hard enough to threaten a 10 HP mech.
- **Start mech bulwark.** Brask took damage fast. It had 6 HP left after one hit at 75%. Plating helped.
- **Lens strong for Ada.** Lens with range 4 still gave 50% at distance 4.

## Fun

- The flank and aim combination on the first Blightling was satisfying. Three squad units worked together to kill it.
- Harpoon hits on two Blightlings in one turn were the best moment.
- The choice to retreat early, before Cog was lost, felt like a real tactical decision.
- The Brassback walking onto the landing zone in expedition 2 was a surprising moment.
- Waiting for the Brassback to move was dull. Several rounds passed with little to do.
- The "waking" warnings and the batch stops made exploration feel safe, not tedious.