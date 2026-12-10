# Cycle 0005

## Build
FAILED. Reverted to the last good commit.

cargo clippy --workspace --all-targets -- -D warnings failed:
1541 |         assert_eq!(HitChance::new(BASE_HIT, 0, 500, 0, 0).chance, 95);
     |                    ^^^^^^^^^^^^^^------------------------ argument #6 of type `i32` is missing
     |
note: associated function defined here
    --> game/core/src/game.rs:58:12
     |
  58 |     pub fn new(base: i32, cover: i32, flank: i32, height: i32, aim: i32, brace: i32) -> Self {
     |            ^^^                                                           ----------
help: provide the argument
     |
1541 |         assert_eq!(HitChance::new(BASE_HIT, 0, 500, 0, 0, /* i32 */).chance, 95);
     |                                                         +++++++++++

error[E0061]: this function takes 6 arguments but 5 arguments were supplied
    --> game/core/src/game.rs:1542:20
     |
1542 |         assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, 0, 0).chance, 70);
     |                    ^^^^^^^^^^^^^^------------------------------------------ argument #6 of type `i32` is missing
     |
note: associated function defined here
    --> game/core/src/game.rs:58:12
     |
  58 |     pub fn new(base: i32, cover: i32, flank: i32, height: i32, aim: i32, brace: i32) -> Self {
     |            ^^^                                                           ----------
help: provide the argument
     |
1542 |         assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, 0, 0, /* i32 */).chance, 70);
     |                                                                           +++++++++++

error[E0061]: this function takes 6 arguments but 5 arguments were supplied
    --> game/core/src/game.rs:1544:19
     |
1544 |         let all = HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, AIM_BONUS, BRACE_MODIFIER);
     |                   ^^^^^^^^^^^^^^--------------------------------------------------------------- argument #6 of type `i32` is missing
     |
note: associated function defined here
    --> game/core/src/game.rs:58:12
     |
  58 |     pub fn new(base: i32, cover: i32, flank: i32, height: i32, aim: i32, brace: i32) -> Self {
     |            ^^^                                                           ----------
help: provide the argument
     |
1544 |         let all = HitChance::new(BASE_HIT, COVER_SCRUB, FLANK_BONUS, AIM_BONUS, BRACE_MODIFIER, /* i32 */);
     |                                                                                               +++++++++++

error[E0061]: this function takes 6 arguments but 5 arguments were supplied
    --> game/core/src/game.rs:1547:20
     |
1547 |         assert_eq!(HitChance::new(BASE_HIT, 0, FLANK_BONUS, AIM_BONUS, 0).chance, 95);
     |                    ^^^^^^^^^^^^^^---------------------------------------- argument #6 of type `i32` is missing
     |
note: associated function defined here
    --> game/core/src/game.rs:58:12
     |
  58 |     pub fn new(base: i32, cover: i32, flank: i32, height: i32, aim: i32, brace: i32) -> Self {
     |            ^^^                                                           ----------
help: provide the argument
     |
1547 |         assert_eq!(HitChance::new(BASE_HIT, 0, FLANK_BONUS, AIM_BONUS, 0, /* i32 */).chance, 95);
     |                                                                         +++++++++++

error[E0061]: this function takes 6 arguments but 5 arguments were supplied
    --> game/core/src/game.rs:1548:20
     |
1548 | ...   assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, 0, 0, BRACE_MODIFIER).describe(), "30% to hit (base 75, cover -25, brace -2...
     |                  ^^^^^^^^^^^^^^--------------------------------------------- argument #6 of type `i32` is missing
     |
note: associated function defined here
    --> game/core/src/game.rs:58:12
     |
  58 |     pub fn new(base: i32, cover: i32, flank: i32, height: i32, aim: i32, brace: i32) -> Self {
     |            ^^^                                                           ----------
help: provide the argument
     |
1548 |         assert_eq!(HitChance::new(BASE_HIT, COVER_SCRUB, 0, 0, BRACE_MODIFIER, /* i32 */).describe(), "30% to hit (base 75, cover -25, brace -20)");
     |                                                                              +++++++++++

Some errors have detailed explanations: E0061, E0063.
For more information about an error, try `rustc --explain E0061`.
error: could not compile `brassblight-core` (lib test) due to 7 previous errors
