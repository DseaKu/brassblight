<!-- player 1 | seed 260604034 | ok true | agent turns 52 | 121 s -->
## Result

- Expedition 1 ended in RETREAT in round 18. Ada extracted. Brask died in round 7. Cog turned into an enemy in round 18 at (-1, 4).
- Two Blightlings were destroyed (kills 2). Materials carried home: minerals 9, bio material 2.
- Actions: about 70 tool calls used. Ship phase: analyse, research, fit, launch. Expedition phase: moves, attacks, cards, mutations, salvage, mining, repair, flank, extract.
- Errors seen: a 7-action batch was rejected (limit is 6). An attack after a climb was rejected because only 1 AP was left. Both were correct rejections.
- I did not fight the Brassback. It was seen once, at (4, 2), with 26/26 HP.

## What I tried

- Ship: `analyse minerals; research plating; fit plating 1`, then `analyse bio; research lens`. Launched.
- Moves toward wrecks and a far-off hex. I split the squad on purpose to test it.
- Attacks with `attack`, `play jab`, `play harpoon`, `play aim`, `play brace`, and `flank`.
- Ridge `climb`, `mine` on rocks, `salvage` on wrecks, `repair`, `patch`.
- Mutation choices at levels 1 to 3.
- Waking a dormant Blightling on purpose.
- Extract on the landing zone with 0 AP left.
- Kill-threshold warnings: I deliberately avoided kills that would push a unit to mutation 15.

## What worked

- The `go` command stops when an enemy comes into sight or wakes. It stops when the Brassback comes into sight.
- `[wakes ...]` tags on move options warn before a dormant enemy wakes.
- Hit-chance text shows each modifier: cover, flank, height, aim, brace, distance.
- THREATS and "will attack" lines predicted the enemy target and hit chance correctly.
- Kill warnings such as "[a kill gives Cog mutation 14/15 ...]" were clear and useful.
- Discard warnings (HAND NOTE) appeared before end of turn.
- "OPEN TURN" text on the landing zone explained when extract was possible.
- Salvage gave harpoon and patch cards. Mining gave +1 mineral per rock.
- `flank` worked as described and gave +10 to hit.
- Shuffle messages ("shuffles 5 discarded cards") showed when the deck reset.

## Problems

1. **Mutation offer stays open after level 3.** At level 3, the state says "all 3 bonus levels reached". It still shows "offer: mutate hide, mutate heart, mutate regrow". It is unclear whether a choice is still due.
2. **Blight clock is unclear.** The header says "BLIGHT 13/15 (... a unit turns into an enemy when its mutation is 15)". The global counter and the unit mutation both reach 15. The text does not say how they relate. Units gain +1 mutation per round from blight. Units at 14 get a warning, but the rule is not stated in the state.
3. **No way to remove mutation.** Every unit reached 12 or more by round 15. A unit at 14 turns at the next round start. Players cannot stop this except by extracting. This is not explained in the state.
4. **Route cost not shown.** `go -3 5` said "Route: 6 steps" but moved Ada around a ridge. The player sees only the first step. A longer route preview would help.
5. **Turned pilot not shown to player.** After Cog turned, the events said "Turned Cog [3]". The ENEMIES line did not list the turned pilot as an enemy in sight. I could not check this.
6. **Piercer can not be unlocked by a normal path.** Apex parts come only from the Brassback. The piercer analysis needs 1 apex part. A player who never kills the Brassback can not get it. This is not stated in the ship text.
7. **Mineral use is unclear.** After the first expedition I had 9 minerals and 2 bio. Only 4 upgrades exist, and each mech takes 2. The ship text does not say what the minerals are for beyond upgrades.

## Balance

- **Too strong:** Blightling attacks. They hit at 75% on plain and deal 4 damage. Brask (10 HP) died after 3 hits, even with brace.
- **Too weak:** Brask. Speed 3 and range 1 made it slow. It was alone at the end and had no escape route.
- **Blight pressure:** Units gained mutation even while standing still. This makes the expedition a time limit. It forces an early Brassback hunt.
- **Kills give mutation fast:** A kill gives +2 mutation. Two kills plus blight put Ada at 14 by round 13. This is strong pressure.
- **Never used:** The `repair` action was used twice, and `patch` once. The `piston` research was never bought (it needs 2 bio, and bio went to lens). `piercer` was never available.
- **Ship:** Lens was researched but never fitted. Only 1 mineral was left after plating, and the choice was forced.

## Fun

- **Interesting:** The 1-AP `flank` and aim-plus-attack turns gave real choices. The "don't kill yet" decision near the mutation limit was tense.
- **Interesting:** Dormant Blightling waking, and the Brassback approaching while the squad was split.
- **Boring:** Long walks with `go` through fog. Many rounds with one enemy and misses at 55 to 75%.
- **Boring:** The discard of unplayed cards at turn end. Cards like `jab` or `aim` often went unused with no target in range.
- **Frustrating:** Splitting the squad was costly. Brask died alone while Ada and Cog were 6 to 8 hexes away.