<!-- player 1 | seed 817628511 | ok true | agent turns 48 | 86 s -->
## Result
- Expedition 1 on Rustmoor ended in **VICTORY** in round 17. The Brassback was killed and Ada extracted. Pay was 3 minerals, plus 2 apex parts and 3 bio material carried home.
- Brask died in round 17 and Cog turned into an enemy in round 14. Both were replaced by free recruits (Tilda, Orrin), so the roster is now 1 veteran and 2 fresh start mechs.
- About 64 of 80 tool calls used. No SESSION OVER. Iron Reach is now open. I did not start expedition 2.
- Errors I hit were all rejected inputs (`move 9 9` off-map, `go` onto a ridge, `move` to a non-adjacent hex, `mutate` on the wrong unit). The game rejected each one cleanly.

## What I tried
- Ship: analyse minerals, research plating, fit plating 1, launch.
- Movement: `go` to hexes, `move`, `climb` (listed only), `flank` (through `go`/actions list), `mine` a rock, `salvage` a wreck (+2 minerals).
- Cache: `search` on the perk boiler (Ada) and the perk barrel (Brask).
- Pods: `absorb` on a full pod (Cog, twice).
- Mutation: picked bonuses for every unit (plates, claw, eye, hide, regrow) and tried `mutate claw` out of turn.
- Combat: `play harpoon` (x2), `attack`, `play jab`, `flank` + `play jab`, `play aim`, `play brace`, `attack` at range 2 and 4, plus the end-of-turn `end_turn` batches.
- Kills: Blightling b (round 5, Ada's attack + jab). Brassback (round 17, Ada's attacks).
- Turn order: watched the enemy order, Blightling waking at 4 hexes, the apex hunting, and the turned pilot acting.

## What worked
- Batching (`attack 10; attack 10`, `go X; search; end_turn`) was efficient, and the batch stop messages were clear.
- Combat text was very readable: "95% to hit (base 75, flank +10, distance -20, aim +20, mutation +10)" lets a player see every modifier.
- The THREATS line (e.g. "will attack Brask [2]: 90% to hit (base 75, height +15), 6 damage (lethal)") was very useful for deciding retreats.
- Warnings like "[wakes Blightling e]" on move options and "BLIGHT WARNING" on Ada were helpful.
- Salvage, search, absorb, and mine all gave the stated results.
- The victory flow (kill, then extract, then ship pay and recruits) was correct and clearly reported.

## Problems
1. **Boiler AP wording.** `search` on the perk boiler said "+1 max AP from the next turn", but the state showed `AP 2/4` in the same turn. The text and the number disagree.
2. **Speed change is immediate.** Boiler and Steam Heart both drop speed at once, so the squad's turn order shifted mid-round (Ada went from speed 5 to 3 after one search). The text does mention this, but it is easy to miss.
3. **`go` takes a long detour.** Round 7: `go 0 -3` for Ada said "4 steps, straight distance 9" and walked south-west, away from the target, through a 10-step route. Ada used all 4 AP and ended on the landing zone. The route choice is not shown before committing.
4. **Mutation clock is very fast.** Blight starts at round 6 and adds +1 per round. Absorbing two pods (+3 each) plus kills pushed Cog from 3 to 15 in about 8 rounds. Cog turned in round 14, Brask died in round 17, and Ada reached 16. There is no way to see the cost of an absorb before taking it (only the warning at the end).
5. **Mutation offers are announced at odd times.** Ada's mutation level was reached in the Brask turn (round 8 for Ada, text says "chooses in the turn of Ada"). Cog's offer was rejected with "Cog chooses in the turn of Cog" when I tried in another unit's turn. That is correct, but it is not obvious from the state.
6. **The apex sign flips direction.** Round 6 "NW" became "NE" with no move by the apex shown. The apex was moving (hunting) and this was not explained.
7. **Hidden apex hex.** The apex sat on a ridge at (2,-5) for several rounds, giving it +15 to hit against my units. The sign said "hidden by rock or ridge" but there is no way to see it from below.
8. **"turns in N rounds" wording.** The field is ambiguous: "turns in 19 rounds without kills or pods" reads like a countdown but it is a mutation-rise estimate. Cog said "turns in 3 rounds" in round 11 and turned in round 14. Clarify the wording.
9. **Ada ended turns with AP unused.** Round 9 Ada and Brask each ended with 3–4 AP unused and no enemy in sight. The squad was split and did not move, which wasted most of the time. The end_turn warning only shows when a card is discarded, not when AP is lost.
10. **Brassback tankiness.** It took about 10 hits to kill (28 HP, carapace 1). Ada's attacks did 3 damage each; the apex regained no HP, so the fight was a long grind.

## Balance
- **Too strong:** `play aim` (+20) and Lens Eye (+10 from mutation) gave 85–95% hits. Aim plus attack on the apex from range was the best use of AP.
- **Too strong:** Blight pressure. Cog reached 15 mutation before the apex died; the mutation clock is harder than the fight.
- **Too weak:** Cog's kill output. Cog never killed anything and mostly walked; its harpoon was the only useful attack. Brask's barrel (range 2) and jabs (1 dmg) were weak against the apex.
- **Too weak:** Apex health. 28 HP at 3 damage per hit with the apex regaining nothing means a single mech spends most of its turns on it.
- **Never used:** trap and surge caches (I saw them but did not reach them), escape, springs, seismograph, and the pilot hires (I did not buy any). Pilots and research were untested in this run.
- **Balance note:** Blightling (4 damage, 12 HP) was easy to kill with flank and aim, and gave 1 bio material. Good early reward.

## Fun
- **Interesting:** Killing the Blightling with harpoon + flank + aim + jab (round 3–5) felt good. It also showed how turn order and flanking work together.
- **Interesting:** The final fight. Ada and Brask traded hits with the Brassback on a ridge, with HP at 2–5 and the timer close to a turned unit. Last-hit tension was strong.
- **Interesting:** Turned Cog returning as an enemy (round 14) is a clear, dramatic moment, and the state line shows it well.
- **Boring:** Long walks with 3-AP squads. Brask (speed 3) took 3 turns to cover 5 hexes. Ada and Cog also spent several rounds walking with little to do.
- **Boring:** Rounds 7–9 had almost no decisions. The apex was off-screen and the squad waited for it to come. `end_turn` batches were mostly needed.