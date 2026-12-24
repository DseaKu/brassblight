<!-- player 3 | seed 849108220 | ok true | agent turns 44 | 102 s -->
## Result

- The run ended in **VICTORY** in round 12. The Brassback died in round 11. Ada extracted at the landing zone in round 12.
- Units lost: Brask (round 8, killed by Blightling e) and Cog (round 9, killed by the Brassback).
- Kills: 2 (Blightling c, and the Brassback).
- Actions: about 55 tool calls. No tool errors except two rejected inputs (see "What I tried").

## What I tried

- Moved all three units to wrecks. Salvaged the harpoon wreck at (-5, 5) with Ada, the harpoon wreck at (0, 6) with Cog, and the patch wreck at (7, -6) with Brask.
- Used `go` for multi-step moves. It stopped on time when enemies came into sight.
- Played harpoon, aim, jab, brace, patch and mutations. Tested `play aim` with no enemy in sight. The game rejected it correctly.
- Mined a rock with Brask to open a route.
- Fought the Brassback with Cog, Ada and Brask. Ada finished it with a 4-damage attack.
- Ended a turn with unused cards. Checked the discard result.
- Extracted Ada with `move; move; extract` in one batch.

## What worked

- `THREATS` shows the hit chance and damage for each enemy. This made choices easy.
- Hit chance is shown with each modifier, for example "65% (base 75, flank +10, distance -20)". This is clear.
- The `[wakes ...]` tag on a move was useful. It warned me before I woke Blightling c.
- `go` stops early when an enemy comes into sight. It also stops when the route is blocked by rock.
- The mutation offer and the bonus choice work as described.
- The landing-zone rule works. Ada could extract at once after moving onto the landing hex.

## Problems

1. **Patch and harpoon cards discarded with no target.** Brask drew two patch cards in round 3 and both were discarded at end of turn. Cog's harpoons were discarded in round 3 because no enemy was in range. The rules text says this, but the hand note did not warn about patch. The player has no way to plan around it.
2. **Brassback became hunting with no visible cause.** In round 2, Cog moved to (0, 6). The state then showed "APEX hunting". The Brassback was 5 hexes away. The rules say a 4-hex trigger. No event line explained the change.
3. **Blight warning did not match regrowth.** In round 6 the warning said "Brask [2] 6 HP dies in round 20". Brask had Regrowth from round 6 onward. The warning did not change. It also says "no known go route", which I could not interpret.
4. **Mutation over the limit.** Ada reached "mutation 13 (limit 12, level 3: loses 1 HP per turn)" after the Brassback kill. The state text is clear, but the kill bonus pushed Ada past the limit. Ada lost 1 HP at the start of round 12. This is correct by the rules, but the player cannot see the effect before the kill.
5. **Unit order line uses "unknown enemy" heavily.** With 3 to 5 hidden enemies, the turn order is a long list of "unknown enemy". It is hard to read which hidden enemy acts.
6. **Enemy hit chance and wake state.** The Brassback attack on Cog showed 75% in THREATS. Cog had brace (-20) only until its next turn. The brace timing is correct, but it is easy to lose track of.
7. **Attack on the Brassback at level 0 does 1 damage.** The text shows "1 damage (carapace -2)" for a basic attack. This is clear, but it is not clear that a 2 hex attack is also 1 damage after carapace.

## Balance

- **Too strong:** Blightlings. Blightling e and b hit for 4 at 60 to 75%. Brask (10 HP) died in round 8 after standing next to two of them.
- **Too strong (harpoon):** Harpoon ignores the Brassback carapace. It was the only way to deal good damage. Ada and Cog did most of the Brassback damage with harpoons.
- **Too weak:** Basic attacks and jabs against the Brassback. Carapace reduced them to 1 or 2 damage at mutation levels 0 and 1. Without harpoons, the fight would take many more rounds.
- **Never used:** Steam Heart (heart) and Regrowth on Cog. Cog had no mutation offer chosen until round 6. I did not test heart.
- **Blight pace:** Blight reached 9 by round 12. The squad had no healing except patch and regrow. Units could not recover between fights.

## Fun

- **Interesting:** The last fight with the Brassback. It had 2 HP. Ada's harpoon missed at 75%, then her attack hit for 4 and killed it. The fight was close and it was clear what to do.
- **Interesting:** The wreck salvage decision. Salvage costs 1 AP and gives 2 cards. Choosing when to salvage (and that the hand is discarded) created real tension.
- **Boring:** Long rounds of single moves and end turns with unused AP lost. Many turns had no useful action, for example Ada in round 4 with 1 AP left and no card.
- **Boring:** Cog's round 2 and 3 movement. Walking to a wreck with no combat felt slow.