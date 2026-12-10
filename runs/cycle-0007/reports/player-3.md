<!-- player 3 | seed 560482236 | ok true | agent turns 37 | 59 s -->
## Result
- Reached **victory in round 4**. All three Blightlings were destroyed, and the game reported "No more actions are possible."
- Played every turn of all 4 rounds with the squad units Ada, Cog and Brask. About 40 of the 50 tool calls were used.
- No crashes or errors from the game. Two illegal inputs were rejected with clear messages.

## What I tried
- **Ada:** `play aim` then `attack 4` (round 1, 75% hit on distance 3). Attack then `play jab 4` in the same turn (round 2). `play jab 4` with no jab card in hand (round 3, rejected). Aim plus attack for 95% (round 4). Attacks at range 4 with distance penalties (`attack 5`, `attack 6`).
- **Cog:** Moved two hexes onto scrub, then `play jab 6` with the last AP (round 1). Aim plus `attack 6` adjacent (round 2, 95%). Jab to finish a 1 HP enemy (round 3).
- **Brask:** Walked toward an enemy, then ran out of AP before attacking (round 1). `attack 5` from scrub-adjacent hexes (rounds 2–4). `play brace` on itself (round 3).
- **Illegal inputs:** `move 9 9` (off-map) and `play jab 4` with no jab card. Both returned an error plus the legal action list.
- Did not get to test climbing (`climb`) or the ridge height bonus in actual combat, although Cog and enemy b used climbs.

## What worked
- The hit-chance breakdown in each result line is very useful. Example: round 2, `Ada attacks Blightling a [4]: 75% to hit (base 75), roll 44, HIT for 3 damage`. The `attack` list also showed the exact modifiers per target (e.g. `distance -30`, `cover -25`, `flank +20`).
- Flank and aim were applied correctly. Cog's attack on c with aim showed 95%. Brask's attack on b with Cog adjacent showed 70% (cover -25, flank +20).
- Blightlings destroyed in the order I expected; their turns printed clearly. The enemy used cover correctly (`Blightling c attacks Cog: 50% (base 75, cover -25)`).
- Error messages for illegal input were clear and repeated the legal list.
- Turn order display was accurate, and it dropped destroyed units.

## Problems
- **Attacks silently disappear when AP is short.** Brask with 1 AP has no `attack` option, and nothing says why (attack costs 2 AP). The same happens to Cog's jab after an attack. Showing "needs 2 AP" would help.
- **Aim is effectively single-turn.** `play aim` only lasts for the rest of the turn. Ada played aim with 1 AP left and no attack, and the card was wasted at end turn (round 3). This is by design per the card text, but the card is dead if there's no attack left; the UI could warn about it.
- **Stale status.** After a unit ends its turn, the "aimed" status disappears when the attack resolves. That is fine, but it's not obvious the aim was consumed. The `status:` line just changed from `aimed` to `none`.
- **Hand clutter.** Brask held two `brace` cards for three rounds and never used them except once on itself. Nothing in the state tells the player which cards matter for which target.
- **No information on enemy intent.** The state doesn't show what an enemy plans to attack, so it's hard to decide whether to brace or move.
- **Unclear the draw/reshuffle rule in practice.** The rules say the discard reshuffles into the draw pile when empty, but I never saw that happen (Cog reached draw pile 1). Not a bug, just unverified.

## Balance
- **Ada is clearly strongest.** Her range 4 lets her hit any enemy from anywhere. She killed or nearly killed a Blightling every turn.
- **Cog's aim + attack (95%) is very strong** against Blightlings. Almost every Cog attack hit.
- **Brask is weak.** It spent round 1 walking, and in round 2 and 3 it took 2 damage per turn from enemy b. It ended at 4/10 HP. Its braced hand didn't help much.
- **Enemy Blightlings are weak.** Each had 8 HP and hit for 2. They mostly missed or hit for 2, and their own attacks against the squad were weak. Victory came with no squad unit near death (lowest was Brask at 4/10).
- **Jab** (1 AP, 1 dmg) is good for finishing 1–2 HP enemies, and it costs less than attacks.

## Fun
- **Interesting:** Finishing enemies with precise choices, such as Ada's jab + attack and Cog's aim + attack for 95%. Also choosing between aim (more damage) and spending the AP on movement.
- **Interesting:** Blightling b climbed a ridge and then sat on scrub, so the cover penalty mattered when choosing where to attack from.
- **Boring:** The enemies walked straight at the squad and attacked the nearest unit with no tactics. Three rounds of one-hit trades got repetitive.
- **Boring:** The squad never had to move through the map. Every fight was within two or three hexes, and the 4-round game ended before terrain mattered.
- **Frustrating:** Brask's movement-only turn in round 1 and the wasted 1 AP in several rounds. Half the squad's AP was often lost to end-of-turn with nothing to spend it on.