<!-- player 2 | seed 706731875 | ok true | agent turns 48 | 137 s -->
## Result

- Expedition 1 (Rustmoor): RETREAT in round 14. Ada, Brask and Cog extracted. The Brassback was alive, at 7 of 26 HP. Materials carried home: 5 minerals.
- Expedition 2 (Fume Fen): started. It reached round 4 when I stopped at the tool budget. The Sporemaw was alive at 34 of 34 HP.
- Ship actions: analyse, research, fit, buy, hire, select and launch all worked.
- Errors: about 10 rejected actions. All were correct rule checks. None was a crash.
- Tool calls used: about 67 of 80.

## What I tried

- Ship: analyse minerals, research plating, fit plating, analyse bio, research lens, fit lens, hire sabeth, select fumefen. Also rejected analyse apex and mutate with no offer.
- Movement: go to a wreck, go to a hex behind units, go past dormant Blightlings, move with 1 AP left.
- Wreck salvage: Ada salvaged the NW wreck (+2 minerals, 2 harpoon cards).
- Mining: Cog and Brask mined rocks (+1 mineral each).
- Cards: brace, jab, aim, harpoon (on the apex and on a Blightling), aim plus harpoon, aim plus attack.
- Mutation: Ada chose hide, then eye. Cog chose plates.
- Extraction: Brask extracted from a non-landing hex after walking onto L. Cog and Ada extracted at 0 or 2 AP left.
- Turn order: Ada, Cog and Brask took turns while the apex hunted.
- Invalid inputs: attack on a hidden unit, salvage with no wreck, go to an occupied hex, mutate with no offer, extract from a non-L hex.

## What worked

- The hit chance line shows the modifiers (cover, flank, distance, aim, lens, mutation). This made choices easy.
- The carapace text (for example "2 damage (carapace -1, mutation ignores 1)") explained the apex damage.
- Harpoon ignores the carapace. It gave the only big apex damage in the test.
- The hand note warns before a card is lost at turn end.
- The aim card note "[no target in range now: aim ends with this turn]" helped.
- Extract ended the run as RETREAT and kept the units, with no DEFEAT.
- The mutation offer and its key names were clear.
- The apex sign and the wreck lines gave useful direction.

## Problems

1. Batch end_turn passed a unit with full AP and enemies near. In expedition 2, round 4, Ada had 3 AP and two enemies close. A batch "end_turn; end_turn; end_turn" ended her turn with 3 AP unused, and the batch did not stop. The batch rule stops on some events but not on this one. I made the call, but a warning would help.
2. The go error "units in sight block every known route to (-3, 6)" is unclear. Brask and Cog were on the path, but the text does not say the squad blocks the route.
3. "carapace -0" appears in jab and attack lines when the damage comes from "mutation ignores". It reads like a bug. "carapace 0 (mutation ignores 1)" would be clearer.
4. The move "go -1 5" showed "Route: 9 steps (straight distance 8)" and moved the unit the other way, to the landing zone. The route is valid but the reason is not shown.
5. The apex hit line shows "(lethal)" only for some cases. Brask at 4 HP showed "6 damage (lethal)" in the threat line. This is correct but easy to miss.
6. The expedition text does not say that blight level 3 gives every unit mutation level 1. The blight clock is not explained in the first turn.
7. Sabeth's repair was never tested. The repair action was not offered in any state I saw.
8. The ship roster after RETREAT shows max HP 13 for Ada. The temporary +4 from Thick Hide was removed. This is right per the rules, but no note explains it at the ship.

## Balance

- Brassback (Rustmoor) is too strong for a level-0 squad. Basic hits do 1 damage. Only harpoons (4) and lens-boosted hits did real damage. Its 75% hit for 6 killed or nearly killed each unit that stood next to it.
- Brask lost 6 HP in one hit at round 7. Cog lost 5 at round 9. Ada lost 6 at round 11 and 6 at round 13. Two hits on any 10 HP mech are enough to end it.
- Harpoon cards come only from wrecks. There are 2 harpoons per wreck. This makes the harpoon the key card, and it is scarce.
- Lens (+5) made hits on Blightlings 80%. It was clearly worth the bio material.
- Blightlings were almost never a threat. In expedition 1, only one Blightling woke, far from the squad. In expedition 2, one Blightling attacked once and missed.
- Brask and Cog were never useful against the apex. Their basic attacks did 1 damage each.
- Never used: patch, repair, Sabeth's repair, rampart, ripper, agna, corvin, plating on Brask and Cog, rampart mech purchase.

## Fun

- The apex hunt was tense. Each hit or miss changed the plan.
- Mutation choices (hide, eye, plates) felt meaningful.
- Brask's extraction at 4 HP, and Cog's at 5 HP, gave a real choice to save a unit.
- Boring: many rounds with no enemy in sight. The map is large (radius 12), and the squad walked 3 hexes per turn for 3 to 5 rounds before the first contact.
- Boring: the batch and turn-end calls were repetitive. A "retreat all" action would save time.
- The blight counter gave a clock. It created pressure from round 6 onward.