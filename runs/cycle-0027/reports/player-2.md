<!-- player 2 | seed 411836680 | ok true | agent turns 26 | 81 s -->
## Result

- The run ended in RETREAT at round 7. All 3 squad units extracted. The Brassback stayed alive at 26/26 HP.
- I played 7 rounds and used about 27 tool calls.
- I made 1 kill (Blightling e). Cog reached mutation level 1 (Thick Hide chosen).
- I found no crash or game error. Two rule-text inconsistencies are listed under Problems.

## What I tried

- Round 1: Ada, Brask and Cog moved toward the wrecks. `go` stopped when Blightling d came into sight.
- Round 2: Brask salvaged the patch wreck at (6, -2). The cards were patch, patch.
- Round 3: Ada mined a rock (+1 mineral). Cog attacked and jabbed Blightling e (60% chance, both hit).
- Round 3: I tested `go 6 1` on a ridge. The game refused and told me to use `climb`.
- Round 4: I used `move 3 0; attack 8`. The game showed 40% (flank +10, height -15, distance -30). Ada hit for 3.
- Round 5: Cog killed Blightling e (`attack 8`). The kill gave Cog +2 mutation.
- Round 5: The Brassback started hunting. I moved Brask to (1, -1) and extracted Brask in round 6.
- Round 6: Cog took the Thick Hide bonus (`mutate hide`) and moved to the landing zone.
- Round 7: Ada and Cog extracted. The run ended in RETREAT.
- Tested and refused: `attack 8` at distance 7 (correct error), and `go 6 1` onto a ridge (correct error).
- Not tested: `repair`, `patch` play, `harpoon`, `flank`, `climb` by a unit, the other 5 Blightlings, and the Brassback fight.

## What worked

- `go` moves up to the unit's AP and stops on new enemy sight.
- The hit chance breakdown in `actions` shows each modifier (height, cover, flank, distance). This made the choices clear.
- `move 4 -3` showed "[wakes Brassback]" before I moved. This warning helped.
- `extract` on a landing-zone hex worked at 0 AP. The run ended cleanly with the RETREAT message.
- The batch stop rule worked. A batch with two `go` commands stopped when the first unit's turn ended.
- The discard warnings (HAND NOTE) were correct. The end-of-turn discards matched the notes.
- The FAR SIGN, SIGNS and APEX SIGN lines gave useful direction information.

## Problems

1. **Hidden enemy move was logged.** In round 2, the event "Blightling e moves to (5, 2). AP left: 0." appeared. No squad unit could see that hex at the time. The `observe` rules say hidden enemy moves are not logged. Either the rule text or the log is wrong.
2. **Distance mistake was on my side, but the header is unclear.** In round 3 I calculated distance 4 from (2, -2) to (5, 2). The game said 7. The error text is clear. Consider showing the distance in the move result, because a hex distance is easy to miscount.
3. **Patch cards were discarded with no use.** In round 3, Brask held 2 patch cards. Cog was at 10/10 HP. The cards were discarded at the end of the turn with the HAND NOTE. In round 4, Cog dropped to 2/10 HP. Brask had no patch cards left. The card timing is harsh, but the rules are clear.
4. **Repair was never legal in practice.** Cog stayed at 2/10 HP from round 4 to round 6. A repair needs no awake enemy within 6 hexes. The state gives the repair `legal: false` but not the reason for each blocked turn. A short reason in the actions list would help.
5. **Brassback trigger is hard to read.** In round 5, Brask moved to (6, -1). The Brassback then "notices the squad and starts hunting." The rule says 4 hexes. The distance was 4, so the rule matches. But the event gives no reason, so a new player may not know why.
6. **Mutation offer is shown only in the header.** Cog's offer ("mutate hide, claw, heart") appeared in the header and the actions list. It did not appear as a separate prompt. This is fine, but it is easy to miss.

## Balance

- **Blightlings are strong on ridges.** The Blightling on the ridge at (5, 2) hit Cog on plain at 90%, for 4 damage each turn. It hit Cog twice, for 8 total damage.
- **Squad damage on ridge targets is weak.** Attacks from plain onto a ridge had 60% (Cog, adjacent). Ada's attack from range 4 onto the ridge had 30%.
- **Brassback is too strong at mutation 0.** The carapace turns each 3-damage hit into 1 damage. A 26-HP target needs about 26 hits. The squad could not hurt it. Without kills or mutation, the hunt cannot be won.
- **Cards are often discarded.** Ada, Brask and Cog discarded aim, brace, jab and patch cards at the end of turns. The cards gave little value in this run.
- **Mutation bonus Thick Hide is useful.** Cog went from 2/10 to 6/14 HP with one choice.

## Fun

- **Interesting:** The duel with Blightling e. Cog and Ada hit it over several turns. It hit back at 90%. The race was tense.
- **Interesting:** The Brassback approached while the squad retreated. The BLIGHT counter and the APEX SIGN made the timing feel real.
- **Boring:** Most turns were movement with no choice. Units walked toward wrecks or the landing zone, then ended the turn.
- **Boring:** The squad never found 5 of the 6 Blightlings. The fog and the short sight range made exploring slow.
- **Good moment:** Brask could extract at 0 AP on the landing zone. This made the retreat quick.