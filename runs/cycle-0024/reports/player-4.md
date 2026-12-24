<!-- player 4 | seed 600141114 | ok true | agent turns 47 | 102 s -->
## Result

- Reached round 14 of 80 tool calls (about 70 used). No squad unit died. No extraction was made.
- Two Blightlings were destroyed: "e" (round 5, by Brask) and "c" (round 10, by Ada). Kills: 2.
- The Brassback was never seen. The run was stopped at BLIGHT 11/12 with the apex still 13+ hexes away.
- Rejected inputs gave clear errors: `move 9 9` ("off the map") and `attack 99` ("no living unit in sight has id 99").

## What I tried

- Scouting with `go`, which stopped when an enemy came into sight.
- `move`, `mine` (rock to scrub, +1 mineral each), `climb` onto a ridge (2 AP).
- Cards: `brace`, `aim`, `jab`, including `play aim` before an attack.
- `attack` at range 1 and range 4, and `flank` followed by `jab`.
- Waking a dormant Blightling on purpose by moving into range 4.
- Mutation choices at levels 1, 2 and 3 (hide, claw, eye, plates, heart, regrow).
- Batched `end_turn` calls, which stopped on HP loss or on a mutation offer.

## What worked

- Hit chance text was clear. It listed base, distance, flank, aim, brace, cover and mutation terms.
- `flank` then `jab` worked well. Flank gave +10 and the message showed it.
- The "[wakes Blightling c]" tag on a move gave a useful warning before a dormant enemy woke.
- Hand discard rules matched the text. Cards were kept when no awake enemy was in sight.
- Mutation offers were clear, and the kill bonus (+2) was shown in the events.
- SIGNS, FAR SIGN and APEX SIGN gave useful directions. They changed as units moved.
- Batch stops were clear. Each stop named the reason.

## Problems

1. **Mutation shows over the limit.** Ada showed "mutation 13/12 (level 3, at the limit)" in round 14. The cap of 12 is not shown in the number.
2. **Blight timing with kills is easy to miss.** Ada and Brask had 2 and 1 kills. Their mutation reached 12 at BLIGHT 10 (round 13), not 12. The burn started one round early. The BLIGHT line does not show each unit's real limit round.
3. **BLIGHT WARNING did not show in my run.** The rule says a warning names a unit that dies soon. In my window, no unit was close enough to trigger one. I could not confirm this feature.
4. **Turn order text is hard to read.** The "(acted: ...; still to act: ...)" list mixes hidden enemies, squad units and enemies in sight. It is hard to tell whose turn is next.
5. **Aim is easy to waste.** I played `aim` after my attack (round 5). It was discarded with no effect. The actions list only warns when no target is in range.
6. **Brassback is out of reach in time.** The APEX SIGN was "7-9" then "13+". The blight reached 12 before my squad got close. There is no clear hint about how far the squad can go before the timer ends.
7. **`extract` was not tested.** I did not reach a state with a unit on L and a reason to leave.

## Balance

- **Too slow to explore:** 3 AP per unit on a radius-12 map. I found 2 of 6 Blightlings and no apex in 14 rounds.
- **Blight too fast for the apex:** BLIGHT 12 came by round 15. A hunt for the Brassback (24 HP, carapace 2) may not fit in that time.
- **Blightling damage is strong early:** 4 damage per hit (75% base). It hit Brask and Ada for 4 each in my run.
- **Mutation gains come slowly:** level 1 came at round 5 (mutation 3 needs 1 kill). Only levels 1 to 3 appeared in my run.
- **Cards feel weak:** `jab` (1 damage) and `brace` (-20) were the main cards. `aim` (+20) was strong when used before an attack.

## Fun

- **Most fun:** the Blightling kills. Flank and jab turned small hits into a kill, and the hit chances were clear.
- **Tension:** waking a dormant enemy by moving into range 4 was a real choice.
- **Tension:** the blight counter made every round matter.
- **Boring:** long walks to find enemies with 3 AP. Many turns had no contact.
- **Boring:** 5 of 7 enemies were never found in 14 rounds.