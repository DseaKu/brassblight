<!-- player 4 | seed 861600930 | ok true | agent turns 51 | 115 s -->
## Result
- Played expedition 1 on Rustmoor to **VICTORY in round 13**: the Brassback died in round 11, and all three units (Ada, Brask, Cog) extracted. The ship paid 3 minerals and opened Iron Reach.
- About 70 of the 80 tool calls were used. I did not test Iron Reach, Fume Fen, or the seismograph.
- No crashes. Several rejected inputs returned clear error messages (see below).

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1` (worked), then `research escape` with 0 minerals (correctly rejected).
- Movement: `go` toward a wreck, a cache and a pod; `move` onto an absorb pod; `flank`; `climb` not used.
- Pickups: `search` on the barrel (range 1→2 for Ada, shown as "range 5") and the boiler (Cog); `search` on the trap cache (Brask got trap x3); `salvage` on the patch wreck (+2 minerals, 2 patch cards); `mine` a rock (+1 mineral).
- Absorb: Cog absorbed a full pod (mutation 0→3, bio +1), then chose `mutate plates`.
- Traps: Brask placed a trap at (2,2) and another at (-2,5). The second one hit Blightling d for 6 damage (12→6).
- Combat: `attack`, `jab`, `play aim`, `play brace`, `play patch`, `repair` (ended at 2 AP, +2 HP, not really tested), and `flank` followed by attack. Kills came from Brask (flank + attack) and a final attack on the Brassback.
- Illegal inputs: `attack 10` on a hidden apex, `play aim` with 1 AP, `mutate hide` while Brask held the open offer, `research escape` with 0 stock.
- Extraction: ran `go -1 0; extract` for each unit on the landing zone.

## What worked
- The batch syntax behaved as described. It stopped at the right events (enemy woke, unit lost HP, apex came into sight, turn ended).
- Trap damage ignores the carapace and was clear to read.
- Flank previews showed the hit chance (for example "85% to hit (base 75, flank +10)"), so choices were easy to make.
- Attack previews gave the carapace reduction, the mutation level that ignores it, and "[a kill gives Brask mutation 12: unstable]". This was the best warning in the game.
- The BLIGHT WARNING ("turns into an enemy in round 14... needs 1 turn to reach the landing zone") made the extraction plan easy.
- Mutation offers were clear, and each choice listed its effect.

## Problems
- **Output size.** `observe` costs about 10k tokens per call, and a rejected `act` batch repeats the full legal-action list (about 4k). I could not play many turns within budget.
- **Hand discards with no warning of waste.** Ada held two `patch` cards for several turns. Each turn, "Brassback is awake, 1 hex away" discarded them, because no squad unit was adjacent and damaged. The HAND NOTE warns about the discard, but nothing says a card is useless in this situation.
- **"turns in N rounds" counts down before the blight starts.** Ada read 19 at round 1, 18 at round 2, and 17 at round 3, but the blight did not start until round 6. The text says only the blight counts, so the early countdown is confusing.
- **Wreck and cache directions are relative to whichever unit is listed nearest**, and the label changes between calls: the patch wreck was "6 hexes W of Ada" in round 1 and "6 hexes SW of Ada" in round 2. This is correct but easy to misread.
- **Cog's `boiler` perk drops speed from 4 to 2** and shows "AP -/4" for non-active units. It is not obvious that a slower unit now acts later in the round.
- **Patch discard message wording.** "Ada discards the unplayed hand ... patch" does not say the card was not playable, unlike the aim line.
- **The `repair` text is unclear.** It says "+4 HP" in the list but "+2 HP" after the action, because Ada had 11/13.

## Balance
- **Too strong:** the trap (6 damage, ignores carapace, costs 1 AP for a unit that does nothing else) is the best tool in the game so far.
- **Too weak:** at mutation level 0–1 the Brassback (carapace 1) takes 2 damage from each basic attack. It took about 8 attacks and 5 rounds of hits, and it hit Ada and Brask for 6 each several times. Ada went from 13 to 7 HP in one round.
- **Mutation from kills is strong.** Brask went from 4 to 12 by the end of the fight (3 kills, 1 apex kill). The apex kill took him to 12, so he would have turned into an enemy at 15.
- **Never used:** escape device, springs, lens, piston, seismograph, pod absorb a second time, and any ship upgrade beyond plating.

## Fun
- The flank-and-attack kill on Blightling d in round 6 was satisfying, because the flank preview showed the hit chance before I committed.
- The trap on the advancing Blightling (round 5) felt like a real tactic.
- The final round was tense: Brask at 4 HP with a mutation countdown, and the apex dying with a 90% aim shot.
- Mid-game was slow. The apex took about six rounds of trading single hits, and Ada's cards kept being discarded.