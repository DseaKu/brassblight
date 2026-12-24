<!-- player 1 | seed 557911536 | ok true | agent turns 40 | 90 s -->
## Result

- Expedition 1 ended in RETREAT in round 10. Brask, Cog and Ada extracted. The Brassback was alive (26/26 HP).
- Expedition 2 started. I played 2 rounds, then stopped at about 57 of 80 tool calls.
- No crashes or rejected-action bugs. Every illegal input I sent gave a clear error.
- Kills: 1 Blightling (Blightling f, round 4).

## What I tried

- Ship: analyse minerals, research plating, fit plating, launch. In expedition 2: analyse bio, research lens, fit lens, fit plating.
- Move, go (multi-step), climb, flank, mine, salvage, repair, end_turn, extract.
- Attacks: attack, play jab, play aim, play brace, play patch (not tried).
- Mutations: mutate heart, mutate plates, mutate eye.
- Batches with `;` and `end_turn; end_turn`.
- Illegal inputs: `move 5 5` (not adjacent), `play aim` with no enemy, `repair` at full HP, `mutate hide` with no offer. All rejected correctly.
- Brask at 2 HP: repair worked (+4 HP).

## What worked

- Turn order and batch stops worked as the help text says. Batches stopped on "turn passed" and on "enemy in sight".
- Flank and jab combined well. Cog flanked Blightling f, then jabbed it. Brask then attacked with aim.
- Extraction worked. Brask, Cog and Ada extracted in one round. RETREAT added the 5 minerals and 1 bio to the stock.
- Salvage gave +2 minerals. Mining a rock gave +1 mineral each time.
- The hit chance text is clear. Example: "75% to hit (base 75, flank +10, distance -30, aim +20)".
- The THREATS line gives the expected enemy attack on each unit.

## Problems

1. Steam Heart timing. The mutate text says "+1 max AP from the next turn on and -2 speed from the next round on". In round 6, Cog got 4 AP and speed 2 at once (speed was 4 before). The effect came in the same round, not the next one.
2. Non-active units show AP 0/3 during another unit's turn. Example: round 1, Brask and Cog showed "AP 0/3" while Ada acted. It looks like stale or misleading data.
3. The `go` path can look wrong. Round 2: `go 2 0` from (1,1) took a longer route. The text says "Route: 5 steps (straight distance 4)" only in some cases. A player may not expect the detour.
4. "Brassback starts hunting" came when Ada moved to within 4 hexes. The stop happened after the move. This is correct, but the warning before the move was not clear. The move text showed no `[wakes ...]` tag for the Brassback.
5. Ship log events show "[round 0]" after an expedition. Cosmetic only.
6. Mutation offer: the offer appeared when the unit was not active (Cog, round 6). It was not clear the choice could wait. I chose it on Cog's next turn. Good, but the batch stop did not say so.
7. The "play patch" card was never tested. The wreck salvage put 2 patch cards in the deck, and they were discarded at turn end without being played. The text did not warn about this.

## Balance

- **Brassback too strong for this roster.** 26 HP. Carapace takes 2 off each hit. Ada (damage 3) did 2 per hit at mutation 0 and 1 (carapace -1 with mutation 1). Brassback hit for 6 at 75%. It needs about 13 hits to kill. A squad of 3 cannot win the fight.
- **Blightlings too weak to threaten.** Blightling f did 4 damage per hit. Hits on Brask dropped it to 2 HP in 2 rounds. Still killable with 3 units.
- **Jab weak.** Jab did 1 damage at 1 AP. Attack did 3 damage at 2 AP. Jab only helps as a finisher.
- **Plating (+3 HP)** felt small next to the 6-damage Brassback hits.
- **Lens** (+5 to hit) seemed good. Its effect was clear in the hit chance text.
- **Blight rises 1 per round.** It reached 5/15 by round 10. A slow expedition could turn a unit into an enemy.
- **Steam Heart** gave +1 AP for -2 speed. The speed loss seemed heavy for a slow mech like Cog (speed 4 became 2).

## Fun

- **Interesting:** the flank and jab chain on Blightling f (rounds 3–4). Three units took turns and the kill felt earned.
- **Interesting:** the Brassback stepped next to Ada in round 7 and the choice to retreat was tense.
- **Interesting:** Brask extracting early and Cog following gave a fast RETREAT. It showed that extraction is a real option.
- **Boring:** rounds 5–6 had nothing to do. Units walked and ended the turn with unused AP.
- **Boring:** the cards. Ada drew the same jab and aim cards for many rounds. Deck cycling was slow.
- **Unclear:** why the Brassback moved toward the squad in expedition 2 while "roaming" (round 2: sign changed from 7–9 to 4–6 hexes with no event).