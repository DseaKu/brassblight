<!-- player 1 | seed 678825405 | ok true | agent turns 33 | 41 s -->
## Result
- Played rounds 1 through 4 (stopped in round 4, Ada's turn) using 48 of the 50 tool calls. The session was not over; I stopped because of the call budget.
- Blightling a was destroyed in round 2 (Cog flank + attack, then Brask flank + attack, then Ada's finishing attack). Blightling b (5/8 HP) and Blightling c (2/8 HP) are still alive. No squad unit has died. Ada 8/10, Cog 8/10, Brask 10/10.
- No crashes or tool errors. One rejected action, which is expected behaviour (see below).

## What I tried
- Attacks at range (Ada, `attack 4/5/6`) and adjacent (Cog, Brask).
- Flank for Cog (`flank -1 0`) and Brask (`flank 1 -2`). Both worked and gave +20 to hit on the next attack.
- Jab (`play jab 6`) on an adjacent enemy.
- Cards: aim (wasted once, round 1, when Ada had only 1 AP left), brace on Ada, Cog and Brask.
- Movement, including a two-step move to reach an enemy.
- Illegal input: `attack 6` with 1 AP left (round 2). It was rejected with a clear message and the legal-action list.
- Aim followed by attack in the same turn (Ada round 3, Brask round 3). Both showed the expected +20.

## What worked
- The THREATS section was accurate every time. It correctly showed the 30% and 50% chances against Brask on scrub with brace, and the 55% against Cog with brace.
- Hit chance breakdowns in the attack text are clear (for example "95% (base 75, flank +20)").
- Flank plus Ada's ranged attack made kills fast. The flank rule gives a clear reason to move two units next to the same enemy.
- Card discard at end of turn kept hands from growing, and reshuffle happened as stated ("shuffles 6 discarded cards").

## Problems
- **Wasted AP on aim/brace with no follow-up.** Ada's round 1 aim was played with the last AP after a miss. The attack that needed 2 AP was then impossible, and the aim was discarded at end of turn. The UI does not warn that a card is useless with the AP left.
- **Cards are discarded at turn end with no warning in the cards list.** The legal actions show "unplayed cards discarded: jab, aim" only for the end_turn line. It is easy to miss that the card is lost.
- **Attack costs are not obvious.** Attack is 2 AP, but the action text says just "attack". A new player may expect 1 AP for a basic attack. The card and attack costs should be shown the same way.
- **Enemy attack order is confusing.** Blightling a acted before Ada in round 1 and spent its AP walking, so it did not attack. It was not clear in the observe output why it moved first. The turn order line helped, but the reason is not stated.
- **Flank text says "dash 2 hexes" for the path, but the flank target can be adjacent to the unit already there.** The message "end next to Blightling a [4] (already next to it: Ada [1], Cog [3])" is clear, but after two units are already flanking, the "flank" option is still listed. This looks like a flank being offered when it adds nothing.
- **Ada's aim status is not shown on the action.** After aim, the attack line shows "aim +20" only when the attack is listed. This is fine, but the status "aimed" disappears after the attack and is not mentioned elsewhere.
- **Rounds 3 and 4 show the same enemy HP after a miss without any reason shown.** Not a bug, but the miss roll is shown only as a number; there is no "rolled 80 vs 75" hint. This is fine for a prototype.

## Balance
- **Enemy damage is low.** Blightlings hit for 2. Ada took 2 damage in total over four rounds. Enemies did not threaten a unit in danger.
- **Blightling b and c are slow to die on scrub.** Scrub gives -25, and both were on scrub or at distance. Ada's distance penalty (-10 per hex) made long shots 55–60%.
- **Flank plus attack is the best combo.** It gave 95% hit in most cases and killed Blightling a in one round.
- **Jab (1 dmg) is weak.** I used it once, and it missed. It is rarely worth 1 AP compared with a 2-AP attack for 3 damage.
- **Brace is strong on Brask on scrub.** Enemy hit chance dropped to 30%.
- **Mining was not used.** There was no rock near the action for the squad until late, and it had no use in this fight.

## Fun
- **Interesting:** the flank move for two squad units. Setting up a second unit next to the enemy and then hitting with +20 is a real decision each turn.
- **Interesting:** choosing between aim (+20, 1 AP) and a flank (1 AP) with limited AP.
- **Boring:** enemies walk up and attack for 2 damage, and every turn is the same sequence of attacks. Combat ends quickly without much choice.
- **Boring:** Ada's ranged attack from far away has no real risk, and enemies never threaten her.