//! `fallout/ai/run_009d0890`: the combat procedure that attacks at range,
//! `CombatProcedureAttackRanged` (its vtable's RTTI name): its constructor (`009d0890`), the
//! destructor body (`009d0980`) and the scalar deleting destructor (`009d0950`).
//!
//! **Native.** The base constructor and destructor are other addresses' calls; the deleting
//! destructor runs this family's destructor as a typed call. The zero point and the float
//! members come from the exe's memory and its clear helper.
//!
//! **Threads and floats.** The point is copied word by word, no x87 step; main and the AI
//! threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `009ca680` (unnamed): the base constructor (`ECX` only).
const BASE_CONSTRUCT: u32 = 0x009c_a680;
/// `009ca6c0` (unnamed, `combatprocedure`): the base destructor (`ECX` only).
const BASE_DESTRUCT: u32 = 0x009c_a6c0;
/// The `CombatProcedureAttackRanged` vtable (`01090ed4`, RTTI
/// `.?AVCombatProcedureAttackRanged@@`).
const VTABLE: u32 = 0x0109_0ed4;
/// The point `0x011f426c` (three words) the code copies as a zero point.
const ZERO_POINT: u32 = 0x011f_426c;
/// `00906f60` (unnamed): stores 0.0 in the two floats at `this` (`ECX` only).
const CLEAR_TWO_FLOATS: u32 = 0x0090_6f60;
/// `operator delete` (`00401030`, `cdecl`, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 009d0980
/// Unnamed in the engine map (`thiscall`, no stack word): stores the vtable at +0 of `this`,
/// then hands it to the base destructor `009ca6c0`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 009d0890
/// Unnamed in the engine map (`ECX` only): the constructor: the base constructor, the vtable,
/// `+0x10` cleared, the zero point (`0x011f426c`) copied to `+0x14`, and the float pairs at
/// `+0x20` to `+0x40` (`00906f60`). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u32(p.wrapping_add(0x10), 0);
    for word in 0..3 {
        let value = e.mem.u32(ZERO_POINT.wrapping_add(4 * word));
        e.mem.set_u32(p.wrapping_add(0x14 + 4 * word), value);
    }
    for offset in [0x20u32, 0x28, 0x30, 0x38, 0x40] {
        e.call(CLEAR_TWO_FLOATS, &args![p.wrapping_add(offset)]);
    }
    this
}

// Typed from 009d0950
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor; the
/// destructor [`destruct`], then `operator delete` on `this` for bit 0 of `flags`. Returns
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009d_0980, destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
