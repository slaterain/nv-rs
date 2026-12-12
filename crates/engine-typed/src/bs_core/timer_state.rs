//! `BSCore/run_00aa50f0` (Xbox PDB source unit), subsystem `BSCore`: its functions in
//! FalloutNV.exe 1.4.0.525, typed.

use engine_core::prelude::*;

// Typed from 00aa50f0
/// Unnamed in the engine map (thiscall, `RET 4`): clears the byte at +0, stores 0.0 in the
/// floats at +4, +8 and +0xc (`FLDZ`/`FSTP`), clears the word at +0x14, stores `value` at
/// +0x18 and clears the bytes at +0x1d and +0x1c (in that order). The word at +0x10 is not
/// written. `EAX` is left holding `value` (a by-product of the last store, not a result).
pub fn fn_00aa50f0(e: &mut Engine, this: Ptr, value: u32) {
    let base = this.addr();
    e.mem.set_u8(base, 0);
    for offset in [4u32, 8, 0xc] {
        e.mem.set_u32(base + offset, 0.0f32.to_bits());
    }
    e.mem.set_u32(base + 0x14, 0);
    e.mem.set_u32(base + 0x18, value);
    e.mem.set_u8(base + 0x1d, 0);
    e.mem.set_u8(base + 0x1c, 0);
}

pub(super) fn registrations() -> Vec<(u32, AbiFn)> {
    vec![entry!(0x00aa_50f0, fn_00aa50f0(Ptr, u32))]
}
