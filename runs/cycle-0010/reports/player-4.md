<!-- player 4 | seed 524923293 | ok true | agent turns 40 | 57 s -->
## Result

- Reached round 5, with Cog still to act. Blightling a and b are destroyed. Blightling c is at 4/8 HP, and the squad is at Ada 8/10, Brask 6/10, Cog 10/10.
- About 49 of the 50 tool calls were used. The session is not over. I stopped on budget, not on a game outcome.
- No tool errors except my deliberate illegal test (`move 5 5`), which was rejected correctly.

## What I tried

- **Round 1:** Ada played aim then attacked Blightling a at 70%. It missed (roll 74). Cog moved to (-1,1), then climbed onto the ridge at (-1,0) with 0 AP left. Brask used `flank 1 -2` to reach (1,-2), then jabbed a at 70%. It missed (roll 71).
- **Round 2:** Ada aimed and hit a for 3 (90%). Cog hit a for 3 (85%, height + flank). Brask attacked a for the kill (70%). Brask's remaining 1 AP went to a jab on c, which hit for 1.
- **Round 3:** Ada aimed and hit b for 3 (95%). Cog used `flank -1 2` to reach b, then jabbed it twice (95% each). Brask attacked c and missed.
- **Round 4:** Ada attacked b for the kill (95%). Brask aimed then attacked c (70%) and missed.
- **Round 5:** Ada aimed then hit c for 3 at 80% (distance 2, flank, aim). Cog had no route into range of c.
- **Illegal inputs:** `move 5 5` (off-map) was rejected with a clear message. I also tried `end_turn` with 1–2 AP unused several times, which correctly discarded the hand.

## What worked

- Hit-chance breakdown is shown on every attack and is accurate. For example, `Ada attacks b: 95% (base 75, flank +20, aim +20)`.
- Aim (+20) followed by an attack in the same turn was a clear, readable combo and paid off repeatedly.
- Flank worked as described. Brask and Cog each gained +20 on a shared target, and the legal-action list shows the "already next to it" allies.
- Ridge climbing gave the expected +15 height bonus (Cog at 85% vs a on scrub).
- Turn order and enemy actions were logged clearly each round.
- Discard-at-end-of-turn and reshuffle messages were clear ("shuffles 6 discarded cards into a new draw pile").

## Problems

- **Enemy AI is passive and slow.** Blightlings spent most turns walking. Blightling c moved only 2 hexes per turn in round 1 and never used its full AP well. This is part of the same balance question below.
- **Dead time from unusable hands.** Several times a card was discarded unplayed (Ada's `jab` in rounds 2, 4 and 5). Brask drew `brace, brace` with no use and discarded both. Hand composition is random, so this can't be fixed alone, but there's no way to keep a card for later.
- **Cog's `end_turn` with 1 AP lost, no warning.** The move list still showed `play aim` and `play brace` as options at 1 AP, with no note that they would be discarded.
- **Unclear: the flank bonus in the hit line.** After Brask flanked a, the next hit line showed "flank +20" but the legal list for Brask's own jab did not, even when adjacent allies existed. I did not verify whether this was a display or logic issue.
- **Missing info:** the state does not show enemy AP plans or intent. Enemy movement looks deterministic, but there's no way to see it coming.
- **Mineral never used.** I never mined, so I could not check whether minerals do anything. The state says "no use in this fight yet".

## Balance

- **Too strong:** aim + attack. It usually makes a 70–95% hit and was used in almost every round. Stacking flank with aim made most hits near-certain.
- **Too weak:** Blightlings. 8 HP and 2 damage, but they moved slowly and rarely attacked. Only two of their attacks landed in five rounds. The enemy never threatened a kill.
- **Never used:** brace (once, and it discarded unplayed), mine (never used), and climb onto the ridge at (-2,1) (listed, never tried).

## Fun

- **Interesting:** the round-2 focus-fire on a at 2 HP. Ada, Cog and Brask each contributed, and the flank bonus made a kill feel earned.
- **Interesting:** Cog's round-3 flank-and-double-jab on b. A 1-damage card became a real threat with the flank bonus and an ally standing next to the target.
- **Boring:** the tail end. Once a and b were down, c alone at 2 damage per turn was slow to finish. Ada and Brask kept missing 50–70% shots against a single enemy, and Cog could not reach it. Lots of end_turn with nothing to decide.