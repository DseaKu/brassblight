<!-- player 2 | seed 16512454 | ok true | agent turns 38 | 48 s -->
## Result
Won in round 4. All three Blightlings destroyed (a in R2, b in R3, c in R4). No squad units lost. Ada 10/10, Brask 8/10, Cog 6/10. Used about 49 of 50 tool calls. No errors from the game; my only error was sending two `play jab 4` calls in parallel, and the second was rejected cleanly.

## What I tried
- Aim then attack (Ada, R1): aim raised 85% to 95%. Shown as 3 AP total.
- Climb to ridge (1,1) then jab (Cog, R1): the ridge gave +15 and the flank from Brask gave +20, so the jab showed 95%.
- Brace on self (Brask, R1; Cog, R3). Brace showed as -20 on incoming attacks.
- Flank (Brask to (0,2), R2; Cog to (1,3), R4), then attack. Flank cost 1 AP and moved 2 hexes.
- Mine a rock (Cog, R2): gave +1 mineral. The mineral was never used.
- Attacks at range 2–3 with Ada (distance penalty, 50–85%).
- Ended turns with AP left over, to check that unused AP is lost.

## What worked
- The THREATS block was accurate every turn. For example, "Blightling c will move to (0, 2), then attack Cog" happened as predicted.
- Hit-chance breakdowns in the action list are clear. Previews matched rolls and results.
- Flank and height bonuses were applied correctly (e.g. Cog on ridge vs plain: "height +15").
- Discard-at-end-of-turn and reshuffle worked: "Ada shuffles 6 discarded cards into a new draw pile."
- Turn order was shown each round and matched the events.

## Problems
- Round 4, Cog: attacked c (4 HP) for 3 and left it at 1 HP, with Cog at 0 AP and the second jab card unplayable. It was a 1-HP enemy that then needed Brask's turn to finish. A small amount of "dead" damage; not a bug, but the 3-damage vs 4-HP cases feel awkward.
- Wording: `mine` text says the rock "breaks into rubble (scrub...)", while the mine legal action and the rule text say "scrub". The map just shows `"`. Pick one term.
- The `attack` label for a flanked target reads "flank +20" even when the flank comes only from the attacker's own Cog or Brask, which is correct but the tooltip doesn't say which unit gives the flank.
- Ada's `actions` list after aim shows "attack 5 ... 70% (… aim +20)" but the pre-aim list showed "50%" with "distance -20"; that's expected, but the distance penalty for 3 hexes (-20) is listed without any note that range 4 units lose 10% per hex. A short reminder would help.
- The `observe` output after Ada's last turn in a round showed Ada's hand as "empty" with draw 4 / discard 2, while Ada had been dealt 2 cards at round start. Not wrong, just easy to misread.
- No way to see what the enemies' total remaining HP is at a glance; I had to add it up each turn.

## Balance
- Blightlings (8 HP, 2 dmg, 75% base) were weak: they died in 2–3 squad hits and their hits on the squad were mostly 50–80%. I took only 4 damage total.
- Aim (+20) was very strong: it turned 75% attacks into 95%. Almost every Ada turn used it.
- Flank (+20) and ridge height (+15) made Cog's climb-and-jab strong.
- Brace on the squad was useful when a Blightling had a 75% shot at a unit.
- Jab (1 dmg) was too weak to matter in this fight except to finish 1-HP enemies, and even then it missed at 95%.
- Mineral from mining had no use, so mining is a free action with no payoff.

## Fun
- Interesting: Brask's flank to (0,2) into scrub, combined with Cog on the ridge, and Ada's aim shot, made the R2–R3 kills feel tactical.
- Interesting: enemies walking up and attacking got a predictable "will move to X, then attack Y" preview, so choosing a counter-flank was a real decision.
- Boring: the fight was short and enemies never threatened a squad member below 6 HP. Ada spent most turns standing still and shooting.
- Boring: mining is pure busywork with nothing to spend minerals on.