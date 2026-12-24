//! Steam traps: a squad unit places one with the one-use item trap (`cards::Card::Trap`). A trap stays on the
//! map until an enemy completes a move to its hex or to an adjacent hex. Then it snaps: `cards::TRAP_DAMAGE`
//! damage, and the turn of the enemy ends. `Game` applies the rules (`Game::snap_trap`).

use crate::hex::Hex;
use serde::Serialize;

/// The glyph on the map in the text mode.
pub const TRAP_GLYPH: char = 'T';

/// One steam trap on the map. The squad knows all of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Trap {
    pub pos: Hex,
    /// The id of the unit that placed it. This unit gets the kill when the trap kills.
    pub owner: u32,
    /// The name of this unit, also after it left the map. Not in the JSON: the id is there.
    #[serde(skip)]
    pub owner_name: String,
}
