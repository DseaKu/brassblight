<!-- player 2 | seed 526901093 | ok true | agent turns 39 | 74 s -->
## Result
- Expedition 1 (Rustmoor) ended in RETREAT in round 7. Ada and Cog extracted; Brask died in round 6. The Brassback was still alive (24/28 HP).
- Expedition 2 (Rustmoor) was started and is still in progress at round 4. I stopped there to stay within the tool-call budget (about 50 of 80 used).
- Actions done: about 45 `act` batches, including analyse, research, fit, hire-free ship actions, launch, move, go, march, attack, flank, jab, play aim, play brace, play surge, search, salvage, mine, absorb, mutate, extract, end_turn.
- Errors seen: a few illegal inputs, all rejected with clear messages (attack out of range, search while not on the cache, attack with 1 AP, mutate on the wrong unit's turn).

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1; launch`, then `analyse bio; research lens; fit lens 3; launch` in expedition 2.
- Expedition 1: searched a supply cache (surge x3), salvaged a wreck (+2 minerals), killed a Blightling with a flank/jab/attack chain, used `play aim` before attacks, `play surge` for extra AP, `play brace`, `march`, `go`, `end_turn` batches, and extracted two units at the landing zone to bank materials.
- Expedition 2: `march` to a cache, `mine` a rock, `search` a cache, `absorb` a blight pod, `mutate claw` at the start of Ada's turn.

## What worked
- Extracting at the landing zone with a retreat banked the materials: the ship went from stock minerals 0 / bio 0 to minerals 2, bio 3 after the RETREAT.
- Search, salvage, mine, absorb and mutate all worked and reported the right numbers.
- The hit-chance breakdown (base, flank +10, distance -20, aim +20, carapace) is clear and helpful.
- Batching worked well: `play aim; attack 4` and `flank 2 3; play jab 4` did what they should.
- The rejection messages are specific (for example "Brassback [10] is not adjacent (distance 5)", "Cog has 1 AP, an attack needs 2").
- The THREATS line gives the enemy's next target and hit chance, which made decisions easy.

## Problems
1. **Mutation offer stays open until the unit's next turn, with no prompt.** Brask reached mutation level 1 in round 6 and died in the Brassback's attack the same round, so the bonus was lost without a chance to choose it. Ada's offer in expedition 2 (round 2) also stayed open until round 4. Nothing in the normal state tells the player that the choice must be made on that unit's turn.
2. **Salvage discards the whole hand.** Brask salvaged in round 2 and lost brace and aim, which the action text does say ("discard the hand"). The cost is easy to miss when the wreck is picked for 2 minerals.
3. **Hand cards are discarded every turn when enemies are awake nearby.** Ada, Cog and Brask each discarded aim, jab or brace at the end of most turns in expedition 1 (HAND NOTE warned about it, but there was no way to use the cards). Jab needs an adjacent enemy and aim needs 3 AP, so the cards often had no use.
4. **Mutation text is inconsistent.** The level-1 message says "its hits now ignore 1 carapace point of the apex", but the actual choice `mutate claw` says "+1 damage on the basic attack (not on jab)". The carapace text seems to be a generic line, not the bonus.
5. **Search needs standing on the cache, and the message is not clear about it.** `search` on the adjacent hex was rejected ("Cog at (1, 1) is not on a supply cache"). The rule is right, but the first `go`/`move` hint did not say "move onto the cache first".
6. **Action text for the cost of jab is confusing.** Cog flanked (1 AP) then jabbed; the jab cost 1 AP and left Cog with 1 AP, which then could not attack. This is fine, but the batch error "attack 4 is not a legal action now" does not say the 1-AP jab was the reason.
7. **Seed behaviour.** The two expeditions on Rustmoor started with different maps and different landing layouts. That may be intended, but the ship text does not say that each expedition has a new map.

## Balance
- **Brassback is very strong for a starting squad.** Its carapace (1) cut every starting hit to 2 damage. Its 6 damage kills a 10-HP mech in two hits. It killed Brask (6 HP left) in one hit and hit Ada for 6 on the first turn it reached her.
- **The Blightling is manageable.** One Blightling took four squad actions to kill (about 12 HP, mostly at 65–85% hit chance).
- **Materials are scarce.** Starting stock (4 minerals, 2 bio) buys one plating and one lens. The Brassback needs piercer or piston/claw to matter.
- **Mutation bonus is good.** Claw (+1 damage) after an absorb gave a clear, visible gain.
- **Never used:** the escape device (not researched), springs, patch cards (no one lost HP at the right time), repair.

## Fun
- Interesting: the flank and jab combo on the Blightling (round 3–4), and the Ada/Cog/Brask coordination around one wounded enemy.
- Interesting: choosing between extracting early to bank materials and staying to fight.
- Not fun: waiting for the apex to reach the squad while the hand is discarded every turn. Attacks at 2 damage per hit against a 28-HP apex felt like a slog with no way to speed it up.
- Not fun: losing Brask to an unresolved mutation choice and an apex hit within the same round, with no way to react.