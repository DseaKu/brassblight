<!-- player 1 | seed 585823704 | ok true | agent turns 33 | 68 s -->
## Result

- Rounds played: 7 of expedition 1 on Rustmoor. The expedition was still running when I stopped. No unit died or extracted.
- Actions done: about 45 tool calls. Kills: 0. Blightlings and the Brassback were still alive.
- Errors: no crash. Several actions were rejected as designed (illegal move, search on a non-cache hex, wrong target).
- Ship: analysed minerals, researched and fitted plating on Ada.

## What I tried

- Ship: analyse, research, fit, launch.
- Illegal input: `move 5 5` (not adjacent). Rejected, with a clear message.
- Movement with `go` over several rounds, including `go` to a cache and to a wreck.
- `end_turn` with AP left, and with cards in hand.
- `search` on the perk boiler, perk barrel, and surge caches.
- `absorb` on a blight pod (Cog). Then `mutate plates`.
- `mine` on rocks, for minerals.
- `play brace`, `play surge` (Brask), `play aim` (Cog and Ada), `play jab`, `attack` at range 1 and 2.
- Waking a dormant Blightling on purpose.
- Walking Ada into the Brassback's reach to test the apex.

## What worked

- Rejected actions give a clear reason and the list of legal actions.
- `go` stops by itself when an enemy comes into sight or wakes. The message names the enemy.
- Turn order and the THREATS line are clear. The threat line gives the hit chance and "(lethal)".
- `play surge` gives net +1 AP, as the text says (3 AP becomes 4 AP).
- `absorb` shows the mutation level and the choice at once. The mutation offer is clear.
- Mining and searching work as the text says.
- `play aim` shows the new hit chance (for example 95% after aim).

## Problems

1. **Route planning through rock.** Round 4, Ada, `go -8 3`. The route said "3 steps", but the step to (-8, 2) was rock. The unit stopped. Route planning seems to use hexes that are not known to be passable.
2. **Hidden enemies and turn end.** Round 4, Brask played surge and mined, then ended with 2 AP left. In the same round a hidden Blightling moved next to it and hit it (10 to 6 HP). No warning was shown before the end turn. The end-turn rule only checks enemies in sight within 6 hexes.
3. **Apex sign changes.** Round 2, the Brassback sign changed from SW to SE of Ada after Ada moved 3 hexes. It is possibly correct, but the text does not explain it.
4. **Hand discard rule.** At end of turn, unplayed cards are discarded when an enemy is in sight. At other times they are kept ("keeps the unplayed hand"). The rule text is shown only as a HAND NOTE line. A player can lose cards without knowing why.
5. **Deck cycle.** Cog's deck ran down to draw 0 and discard 6 in round 7. Brask reshuffled its discard at the start of round 7. I did not see the Cog reshuffle, so I cannot say if it is a bug.
6. **Mutation text.** Cog's offer says "Lens Eye: +10 to hit". The ship upgrade lens gives +5. The difference is not explained.
7. **Mutation text, plates.** The text "each enemy hit does 1 less damage" is clear. The state line "bonuses: plates" is short. A player may not know which hits are reduced.
8. **Boiler speed.** Ada got the perk boiler. Speed dropped from 5 to 3 at once. The Brassback (speed 4) then reached Ada faster in the turn order. The trade-off is not shown in the perk choice.

## Balance

- **Brassback** (HP 28, damage 6, carapace 1) is very strong for round 4 to 7. Ada, with 13 HP, was hit at 75% with no cover. Three attacks by the squad (aim plus attack) missed.
- **Blightlings** hit often. A Blightling at 50% did 4 damage on Brask (10 to 6 HP) and 3 damage on Cog twice (10 to 4, then 4 to 1).
- **Squad hit chance** is low against enemies in cover. Scrub gives -25. Many misses: Brask 0 of 3, Cog 1 of 2, Ada 0 of 3 against the Brassback.
- **Repair** was never used. Mechanic (Sabeth) was not hired.
- **Never used:** trap item, plating on Brask and Cog, escape device, springs, piercer, Brask's brace as a defence (used once).
- **Materials:** mining and searches gave useful stock (5 minerals, 1 bio) by round 5.

## Fun

- **Interesting:** the dormant Blightling wake-up. Moving near it woke it and it hunted. Good tension.
- **Interesting:** the apex sign. Ada and the Brassback came close while hidden by rock. The sign said "hidden by rock or ridge". Good information.
- **Interesting:** absorbing a pod gives a choice (mutate) at once. A clear, fast decision.
- **Boring:** many turns with only `go` and `end_turn`. The squad spent rounds 1 to 3 walking to caches, with no enemies in sight.
- **Frustrating:** round 4 to 7. The Brassback and two Blightlings hunted the squad in the same few hexes. The squad could not win the exchange (many misses, slow units). Repair and the trap item were not used, and no option to retreat was taken.