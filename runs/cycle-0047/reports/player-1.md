<!-- player 1 | seed 898293679 | ok true | agent turns 52 | 103 s -->
## Result
- Reached round 14 of expedition 1 on Rustmoor and stopped at my tool-call cap. The expedition was still running. No extraction, no VICTORY, no RETREAT or DEFEAT.
- Killed 2 Blightlings (round 5 and round 7). The Brassback is at 16/28 HP and hunting.
- Ship: analysed minerals, researched plating, fitted it to Ada, launched.
- No engine errors or crashes. Several illegal inputs were rejected with clear messages.

## What I tried
- **Ship:** `analyse minerals; research plating; fit plating 1; launch`. The chained batch worked.
- **Illegal input:** `move 5 5` from (0,0). Rejected with the distance and the "not seen yet" reason, plus the legal-action list.
- **Movement and batches:** `go` toward caches and pods, `march` toward the apex, `move` chains, and `go ...; end_turn` batches. Batches stopped correctly on enemy wake, enemy death, and mutation level.
- **Cards and items:** `play brace`, `play aim` (with and without a target), `play jab`, `play surge` (Cog, round 9), and one-use surge from a cache.
- **Pods and caches:** Ada absorbed a pod (round 2, mutation 0→3). Cog and Cog searched the barrel and surge caches. Mining rocks gave minerals.
- **Mutations:** Ada took hide, claw, regrow. Cog took plates, eye, claw. Brask took claw, plates, eye.
- **Repair:** Ada and Brask used `repair` (2 AP, +4 HP) when no awake enemy was in sight.
- **Combat:** Two Blightlings killed by focused fire. Then the Brassback fight from round 13 onward, with aim-plus-attack and jab combos.

## What worked
- The hit-chance breakdown in every attack line is clear and was the main way I learned the rules: base, cover, flank, height, aim, mutation, carapace.
- Batching with `;` and the stop conditions behaved as documented.
- The "[wakes Blightling b, f]" tag on moves gave a useful warning before I woke a dormant enemy.
- The HAND NOTE and discard messages were accurate. They told me which cards would be lost at end of turn.
- Regrowth and repair kept Ada alive between fights.
- The "turns in N rounds" counter made the mutation timer easy to track.

## Problems
1. **Ambiguous mutation offer text.** At Cog's mutation 9 the line said "level 3, all 3 bonus levels reached, 1 bonus to choose." That reads as contradictory. It means three levels are done and one bonus remains to be picked. The text should say so directly.
2. **`play aim` listed with no enemy in sight.** On round 2 Ada's legal list showed `play aim` with no enemy around. The description says it needs an enemy in sight, and the line only adds a note that the card would be wasted. Either hide it or say "wasted" more clearly.
3. **Brassback counter-attacks outpace mutation timers.** Each kill adds +2 mutation, which turned Cog unstable (level 12, "turns at 15") by round 13, with 2 rounds left. No warning line appeared before that. The BLIGHT WARNING line never showed while a unit was 2 rounds from turning.
4. **Ship state did not show carapace-by-mutation math up front.** The carapace rule ("each mutation level ignores 1") is only explained in the apex section of the expedition state. The ship view says only "carapace 1".
5. **Unclear first round for Ada.** Ada's hand was jab and aim on round 1, but its "piles: draw 4" meant nothing until the first draw. The starting pile count needed explaining.

## Balance
- **Too strong:** Blightlings on high ground. Blightling f stood on a ridge and hit Ada at 90% (`height +15`) for 4 each turn. Ada went 17 → 5 HP in two turns. Attacks against it were at -15 and took 2–3 hits to kill.
- **Too strong:** Blightlings hit for 4 at 75–90%. Each squad unit has only 10–17 HP, so two enemies can take a unit from full to near death in one round.
- **Fine:** The Brassback's 6 damage at 75% took Cog from 10 to 5 in one hit. It is dangerous, but a 4-hex retreat plus two repairs was enough to recover.
- **Too weak:** Surge costs 1 AP and gives net +1 AP. In practice it only moved a unit one more hex, so it felt weak.
- **Too weak:** Sabeth (repair 6 HP) was never hired, so I could not judge the 6-HP repair against the 4-HP one.

## Fun
- **Fun:** The first Blightling kill. Focused fire from three units (Ada aim+attack, Brask attack+jab, Cog flank attack) killed it over three rounds, with ammo running low.
- **Fun:** The Brassback fight. Four units cycled hits on a 28-HP apex. Its carapace and our mutation levels made each hit a visible, tense decision, especially with Cog near 5 HP and close to turning.
- **Boring:** Long walks with `go` and `march` through empty fog. Roughly 15 of my ~76 calls went to moving units to a cache or the apex with no decisions in between.
- **Dilemma worth keeping:** Absorbing a pod or taking kills speeds up mutation but also speeds up the turn-into-enemy timer. Cog's kills made it unstable before the apex was dead. That tension is interesting and should stay visible.