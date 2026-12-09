//! `fallout/ai/run_009d2520`: the combat procedure for being in cover, `CombatProcedureBeInCover`
//! (its vtable's RTTI name): its destructor body (`009d2550`) and its scalar deleting destructor
//! (`009d2520`).
//!
//! **Native.** The base destructor is another address's call; the deleting destructor runs this
//! family's destructor as a typed call.
//!
//! **Threads and floats.** No floats: main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

/// The `CombatProcedureBeInCover` vtable (`010910f4`, RTTI `.?AVCombatProcedureBeInCover@@`).
const VTABLE: u32 = 0x0109_10f4;
/// `009ca6c0` (unnamed, `combatprocedure`): the base destructor (`ECX` only).
const BASE_DESTRUCT: u32 = 0x009c_a6c0;
/// `operator delete` (`00401030`, `cdecl`, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 009d2550
/// Unnamed in the engine map (`thiscall`, no stack word): stores the vtable at +0 of `this`,
/// then hands it to `009ca6c0` (the base destructor).
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 009d2520
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor; the
/// destructor [`destruct`], then `operator delete` on `this` for bit 0 of `flags`. Returns
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009d_2550, destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
