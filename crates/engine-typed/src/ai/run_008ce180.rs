//! `fallout/ai/run_008ce180` (the Xbox PDB's source unit), part 1: two one-load readers of
//! `ArrowProjectile` - the word at +0x8C and the `bAddedToInventory` byte at +0xC1. Runs on main
//! and on the AI threads like the rest of the family; neither reads a float.

use engine_core::ptr::Ptr;
use engine_core::Engine;

// Typed from 008ce390
/// The word at +0x8C (the arrow's state).
pub fn word_at_8c(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0x8c)
}

// Typed from 008ce370
/// `bAddedToInventory` (the byte at +0xC1).
pub fn added_to_inventory(e: &mut Engine, this: Ptr) -> u8 {
    e.mem.u8(this.addr() + 0xc1)
}
