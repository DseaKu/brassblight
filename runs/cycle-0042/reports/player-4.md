<!-- player 4 | seed 780935762 | ok true | agent turns 44 | 96 s -->
## Result
- Won the first expedition on Rustmoor (VICTORY in round 12). All three units extracted, and the Brassback was killed in round 11 by Ada.
- Used about 57 of the 80 tool calls. No crashes or SESSION OVER.
- Two inputs were rejected, both correctly: `buy strider 1` (already a strider) and `climb 3 -2` from two hexes away.
- One batch was cut short by the game and needs a note (see Problems).

## What I tried
- Ship: `analyse minerals; research plating; fit plating 1` (worked), then `launch`.
- Movement: `go`, `move`, multi-step `move a; move b; move c`, `climb` onto a ridge (2 AP), `flank` (next to the apex), `mine` a rock.
- Cards and items: `play brace`, `play aim` (+20 to hit, also worked on jab and harpoon paths), `play jab`, `play patch` on an adjacent hurt unit, `play surge` (2 AP, net +1), `attack` at range 1–4.
- Caches: `search` on the surge cache (3 uses of surge) and on the boiler cache (Cog got +1 max AP).
- Salvage: `salvage` on a wreck (+2 minerals).
- Mutation choices (0 AP, offered at mutation level 1, 2, 3 for different units).
- Extraction on the landing zone (L) and the end-of-turn rules.
- Not tested: `repair`, `absorb`, `play trap`, `play leap`, `escape` (no such items drawn or researched), `play harpoon`.

## What worked
- The HUD is very complete. Hit-chance breakdowns ("95% to hit (base 75, aim +20)"), THREATS with "(lethal)", HAND NOTE before end of turn, and the RETURN line for extraction all helped a lot.
- Damage explanations for the apex: "carapace 1 ignored: Ada has mutation level 1" showed the mutation bonus working.
- Batch stops were clear: "Cog lost HP (10 -> 4)" and "the turn of Ada ended" both showed why the batch stopped.
- Cover (-25%), flank (+10) and distance (-10 per hex) were all shown in the numbers, which made the choices easy to read.
- Ending a turn with no awake enemy kept the hand, and the state said so ("unplayed cards kept").

## Problems
1. **Last AP on L can lock out extraction in the same batch.** Brask started its turn on the landing zone (0,2), attacked with its last 2 AP, and the turn ended. The batch `attack 10; play brace; extract` then stopped with "the turn of Brask ended", and the extract did not run. The rule text is consistent with this, but the message does not say that extract was lost. Suggested fix: warn before the last AP is spent on L, e.g. "[this ends the turn on L: extract will not be possible]".
2. **Jab wording is confusing.** Against Brassback, jab showed "HIT for 1 damage, carapace 1 does not reduce this hit (minimum 1 damage)". It sounds as if the carapace is the reason for 1 damage, but jab is simply 1 damage. Suggest "jab deals 1 damage".
3. **Boiler speed.** After `search` on the boiler cache, Cog's speed dropped from 4 to 2 in the same round, and the state already showed "speed 2" in the turn order. The perk text says the speed change applies "from the next round". The state should say which one applies.
4. **Hand discard is silent in some cases.** Cards were discarded at end of turn with no warning beyond the HAND NOTE line, e.g. Ada's "jab, jab" in round 5 and Brask's "patch, patch" in round 5 (the unit was not hurt). The HAND NOTE helped, but the log line "discards the unplayed hand" is the only sign after the fact.
5. **Salvage discards the whole hand** (Brask in round 3: "discarded: brace, jab"). This is in the rules text, but it is a steep cost with no way to see it before choosing.
6. **Pending mutation offer.** Cog and Brask kept an open mutation offer for several rounds with no hint of a deadline. It was not clear whether an unused offer costs anything.
7. The ship error for `buy strider 1` said "Locked: the mech of Ada [1] is a strider already; it costs 3 minerals...". This is muddled: the lock reason is the same mech, and the cost text is extra.

## Balance
- **Brassback is very tanky for the start kit.** Basic attack deals 3, minus carapace 1 = 2. Jab deals 1. Our team needed about 11 rounds and 20+ attacks. The start kit alone is probably not enough for the apex.
- **Mutation was the real damage source.** The level-1 "ignore carapace" (3 damage per hit) and Eye (+10 to hit) made the difference in the last rounds. Ada went from 1 to 3 mutation levels in the fight.
- **Aim (+20) is the strongest card here**, and it works on attacks and jabs.
- **Surge cache** (1 AP for +1 net AP, 3 uses) is strong. The final kill used it to fit two attacks in one turn.
- **Blightlings** hit for 4 at 75% and woke at around round 8 when the squad moved near them. They were a real second threat.
- **Boiler** (+1 max AP, -2 speed at once) looks too costly for a start unit. Cog was slow for the rest of the fight.
- **Tinker/bulwark/strider**: the strider's range 4 meant Ada could chip from afar, but at range the distance penalty (-10 per hex, -30 at 4) made it weak.
- **Never used:** escape, springs, piston, lens, piercer (none researched), repair, absorb, trap, leap.

## Fun
- **The apex chase** was the best part. The apex hunted from the south, walked into the group, and we chipped it down with flank and aim while it hit whoever was closest.
- **Cog's near-death** (6 damage at 75%, leaving 4 HP) forced a retreat. The threats line made the risk clear before the enemy moved.
- **The final turn**: Ada spent surge to fit two attacks and the apex died at 1 HP left, with a 49% chance. That moment felt good.
- **Slow moments**: rounds 4–8 were mostly walking and 2-damage hits with no change in the state. The apex's 28 HP made the fight long, and the Blightlings only added a few attacks.