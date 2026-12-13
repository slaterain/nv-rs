//! `fallout/ai/run_008c6e90` (the Xbox PDB's source unit): a table of 0x4D entries, 8 bytes each
//! (a "default" byte at +0 and a float at +4): its reset, its constructor and the setter of one
//! entry. Runs on main and on the AI threads like the rest of the family; the one float it moves
//! is stored through the x87 (`x87_quiet_bits`), never computed.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{typed_call, Engine};

/// Number of entries in the table (0x4D, 8 bytes each).
const ENTRY_COUNT: i32 = 0x4d;

// Typed from 008c6eb0
/// Resets all 0x4D entries: float 0.0 (`FLDZ`) at +4, byte 1 at +0.
pub fn reset(e: &mut Engine, this: Ptr) {
    let mut index = 0i32;
    while index < ENTRY_COUNT {
        let entry = this.addr().wrapping_add((index as u32).wrapping_mul(8));
        e.mem.set_f32(entry + 4, 0.0);
        e.mem.set_u8(entry, 1);
        index += 1;
    }
}

// Typed from 008c6e90
/// The table's constructor: resets it ([`reset`]) and returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    typed_call!(FAMILY, 0x008c_6eb0, reset(e, this));
    this
}

// Typed from 008c6f00
/// For `index` in 0..0x4D: stores the float `value` (through an x87 load and store) at the entry's
/// +4 and clears its byte at +0. Out of range: nothing.
pub fn set_entry(e: &mut Engine, this: Ptr, index: i32, value: f32) {
    if !(0..ENTRY_COUNT).contains(&index) {
        return;
    }
    let entry = this.addr().wrapping_add((index as u32).wrapping_mul(8));
    e.mem.set_u32(entry + 4, x87_quiet_bits(value.to_bits()));
    e.mem.set_u8(entry, 0);
}
