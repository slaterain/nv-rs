//! `fallout/ai/run_009cbad0`: the combat procedure that attacks low, `CombatProcedureAttackLow`
//! (its vtable's RTTI name): its constructor (`009cbad0`), the constant its getter slot answers
//! (`009cbb10`, 3), the destructor body (`009cbb50`) and the scalar deleting destructor
//! (`009cbb20`).
//!
//! **Native.** The base constructor and destructor are other addresses' calls; the deleting
//! destructor runs this family's destructor as a typed call.
//!
//! **Threads and floats.** The one float is a zero stored; main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// `009ca680` (unnamed, `combatprocedureactivateobject` per the engine map): the base
/// constructor (`ECX` only).
const BASE_CONSTRUCT: u32 = 0x009c_a680;
/// `009ca6c0` (unnamed, `combatprocedure`): the base destructor (`ECX` only).
const BASE_DESTRUCT: u32 = 0x009c_a6c0;
/// The `CombatProcedureAttackLow` vtable (`01090aec`, RTTI `.?AVCombatProcedureAttackLow@@`).
const VTABLE: u32 = 0x0109_0aec;
/// `operator delete` (`00401030`, `cdecl`, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 009cbb50
/// Unnamed in the engine map (`thiscall`, no stack word): stores the vtable at +0 of `this`,
/// then hands it to the base destructor `009ca6c0`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 009cbb10
/// Unnamed in the engine map (`thiscall`, `this` unread): returns 3. The body is shared by the
/// linker (several vtables point to it).
pub fn get_type(_e: &mut Engine, _this: Ptr) -> u32 {
    3
}

// Typed from 009cbad0
/// Unnamed in the engine map (`ECX` only): the constructor: the base constructor, the vtable,
/// `+0x10` cleared, the float at `+0x14` set to 0.0 and `+0x1c` cleared. Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(p, VTABLE);
    e.mem.set_u32(p.wrapping_add(0x10), 0);
    e.mem.set_u32(p.wrapping_add(0x14), 0.0f32.to_bits());
    e.mem.set_u32(p.wrapping_add(0x1c), 0);
    this
}

// Typed from 009cbb20
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor; the
/// destructor [`destruct`], then `operator delete` on `this` for bit 0 of `flags`. Returns
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009c_bb50, destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
