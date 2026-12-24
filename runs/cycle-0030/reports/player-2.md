<!-- player 2 | seed 66203336 | ok true | agent turns 49 | 147 s -->
## Result

- Expedition 1: 11 rounds. Ended in RETREAT. Brask and Ada extracted. The Brassback stayed alive (26 HP). Cog was destroyed.
- Expedition 2: started with Ada, Sabeth and Tilda. Played to round 3, then stopped. The run is still open.
- Ship: analysed minerals and bio, researched plating and lens, fitted plating and lens, hired Sabeth, and launched twice.
- Kills: 2 Blightlings (Ada). Materials carried home: 4 minerals, 2 bio.
- Rejected inputs: 4 (no enemy id in sight, off-map move, a ridge given to `go`, `play patch` with no card). No crashes or game errors.
- Tool calls used: about 60 of 80.

## What I tried

- Ship: analyse, research, fit, hire, launch.
- Movement: `move`, `go` to a far hex, `go` to a wreck, `climb` (listed only), `end_turn` with AP left.
- Cards: `play aim` then `attack`, `play brace`, `play harpoon` x2, `play jab`.
- Wreck: `salvage` (harpoon cards, +2 minerals), `salvage` on a wreck with the patch card.
- Rock: `mine` for +1 mineral (3 times).
- Combat: `attack` on Blightlings and on the Brassback.
- Mutation: chose claw, eye, plates from the offers.
- Repair: `repair` by Ada (+4 HP).
- Extract: Brask and Ada, from the landing zone with AP left.
- Illegal inputs: `attack 4` with no unit in sight, `move 9 9` (off map), `go 3 1` (ridge), `play patch 3` with no card, `move 4 3` that woke an enemy.

## What worked

- Rejection messages name the cause. Example: "`go 3 1` is a ridge: go does not climb; walk next to it, then 'climb 3 1'."
- Batch stops on a wake or a HP loss, as documented. Example: `move 4 3; salvage` stopped at "enemy woke: Blightling f".
- Preview lines are useful. They show hit chance, cover, flank, brace, and the expected threat before each action.
- Hit chance math matched the output. `play aim` plus `attack` gave 95% on a 75% base.
- The landing zone rule worked. Brask went to 0 AP on L and then extracted.
- The wreck harpoon hit for 4 at 50%. A second harpoon on the same turn was also legal.
- Ship hire of Sabeth gave the mechanic trait (6 HP repair). The legend showed "+6 HP" for her.

## Problems

1. Brassback damage is hard to read. At mutation 9 the attack preview shows "4 damage" with no carapace line. The player cannot tell the carapace is fully ignored. At level 0 the preview does show "(carapace -2)".
2. `observe` output is very long. It repeats a full JSON tile list (about 400 entries) on every call. This costs a lot of reading time.
3. Automatic turn end inside a batch prints "BATCH STOPPED ... Not run: end_turn". It is documented, but it reads like an error.
4. `go 0 -6` stopped one hex short of a wreck with 3 AP used. A second call was needed. The route says 7 steps, so this is expected, but a hint would help.
5. Discarded cards are often lost. Brask's jab, Ada's aim and Cog's brace were discarded at end of turn. Two of those discards happened with an enemy 6+ hexes away. Current rule text is correct, but the player loses value often.
6. Cog's death was my choice, but the game gave no warning. The Brassback preview showed "60% to hit, 6 damage" on Cog at 6 HP. The preview did not say "lethal".
7. The `flank` action, `climb`, `patch`, and the piston, piercer, rampart and ripper paths were never run.

## Balance

- Brassback is too strong early. It has 26 HP. Our level-0 attacks do 1 damage. Its hit (6 damage at 60–75%) kills a 10 HP mech in 2 hits. It killed Cog in one hit.
- Blightling is fair. 12 HP, 4 damage. About 4 hits to kill with 3-damage attacks.
- Aim plus attack is very strong. Lens Eye (+10) and aim gave 85–95%.
- Harpoon is strong per AP (4 damage, 1 AP) and ignores carapace. It exists only from wrecks.
- Brace (-20 to hit) matters. The enemy hit chance dropped from 75% to 55%.
- Scale Plates cut the Brassback hit from 6 to 5. This is weak compared with the 6-damage hits.
- Mutation pace: a kill gives +2. Blight adds +1 per round from round 6. Ada reached level 3 at round 10.
- Never used: patch (kept in hand, Cog died before use), flank, climb, piston, piercer, rampart, ripper, Thick Hide, Steam Heart, Regrowth.

## Fun

- Interesting: the salvage of a wreck changes the hand. It gives cards and minerals in one action.
- Interesting: the Brassback roams and then hunts. The SIGNS and APEX SIGN lines create real tension.
- Interesting: the blight timer forces a pace. Waiting costs mutation.
- Interesting: Blightling f walked onto the landing zone. The squad had to fight there.
- Boring: several rounds of Sabeth and Tilda ending turns with no enemy in sight. Expedition 2 rounds 1–3 had almost nothing to decide.
- Boring: the long `observe` output hides the few lines that matter.