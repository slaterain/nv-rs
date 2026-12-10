//! `fallout/ai/run_009cc0c0`: the combat procedure that attacks in melee,
//! `CombatProcedureAttackMelee` (its vtable's RTTI name): its constructor (`009cc0c0`), the
//! destructor body (`009cc220`) and the scalar deleting destructor (`009cc1f0`).
//!
//! **Native.** The base constructor and destructor are other addresses' calls; the deleting
//! destructor runs this family's destructor as a typed call. The float members are cleared by
//! their addresses' calls, and the constants are read from the exe's memory.
//!
//! **Threads and floats.** The two -1.0 stores are `FLD`/`FSTP` copies (quieting a signalling
//! NaN) and the time stamp's value is the negation of `FLT_MAX` loaded and stored through the
//! x87 stack, as the exe does it; main and the AI threads run it alike.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `009ca680` (unnamed): the base constructor (`ECX` only).
const BASE_CONSTRUCT: u32 = 0x009c_a680;
/// `009ca6c0` (unnamed, `combatprocedure`): the base destructor (`ECX` only).
const BASE_DESTRUCT: u32 = 0x009c_a6c0;
/// The `CombatProcedureAttackMelee` vtable (`01090c04`, RTTI `.?AVCombatProcedureAttackMelee@@`).
const VTABLE: u32 = 0x0109_0c04;
/// `00906f60` (unnamed): stores 0.0 in the two floats at `this` (`ECX` only).
const CLEAR_TWO_FLOATS: u32 = 0x0090_6f60;
/// `004300a0` (unnamed): stores 0.0 in the float at `this` (`ECX` only).
const CLEAR_FLOAT: u32 = 0x0043_00a0;
/// `009cff10` (unnamed, `combatprocedureattackmelee`): constructs the member at `+0x64`
/// (`ECX` only).
const MEMBER_CONSTRUCT: u32 = 0x009c_ff10;
/// `-1.0` (`float`, `0x01012054`) and `FLT_MAX` (`float`, `0x01090bc0`).
const MINUS_ONE: u32 = 0x0101_2054;
const FLOAT_MAX: u32 = 0x0109_0bc0;
/// `00435de0` (unnamed, `extradataobjects`): `thiscall`, one float (`RET 4`); stores it at
/// `this`.
const SET_TIME_STAMP: u32 = 0x0043_5de0;
/// `operator delete` (`00401030`, `cdecl`, one word).
const OPERATOR_DELETE: u32 = 0x0040_1030;

// Typed from 009cc220
/// Unnamed in the engine map (`thiscall`, no stack word): stores the vtable at +0 of `this`,
/// then hands it to the base destructor `009ca6c0`.
pub fn destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE);
    e.call(BASE_DESTRUCT, &args![this]);
}

// Typed from 009cc0c0
/// Unnamed in the engine map (`ECX` only): the constructor: the base constructor, the vtable,
/// the float pairs at `+0x20` to `+0x48` (`00906f60`), the float at `+0x60` (`004300a0`), the
/// member at `+0x64` (`009cff10`); then `+4` 0, `+0x1c` 0xff, `+0x10` 0, `+0x14` and `+0x18` 3,
/// `+0x54` 0x100, the byte at `+0x50` 0, the floats at `+0x58` and `+0x5c` -1.0, and `+0x60`
/// the time stamp of `-FLT_MAX` (`00435de0` on a stack local). Returns `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    let p = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(p, VTABLE);
    for offset in [0x20u32, 0x28, 0x30, 0x38, 0x40, 0x48] {
        e.call(CLEAR_TWO_FLOATS, &args![p.wrapping_add(offset)]);
    }
    e.call(CLEAR_FLOAT, &args![p.wrapping_add(0x60)]);
    e.call(MEMBER_CONSTRUCT, &args![p.wrapping_add(0x64)]);
    e.mem.set_u32(p.wrapping_add(0x4), 0);
    e.mem.set_u32(p.wrapping_add(0x1c), 0xff);
    e.mem.set_u32(p.wrapping_add(0x10), 0);
    e.mem.set_u32(p.wrapping_add(0x14), 3);
    e.mem.set_u32(p.wrapping_add(0x18), 3);
    e.mem.set_u32(p.wrapping_add(0x54), 0x100);
    e.mem.set_u8(p.wrapping_add(0x50), 0);
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.mem.set_u32(p.wrapping_add(0x58), minus_one);
    let minus_one = x87_quiet_bits(e.mem.u32(MINUS_ONE));
    e.mem.set_u32(p.wrapping_add(0x5c), minus_one);
    let negated = x87_store32(-x87_load32(e.mem.u32(FLOAT_MAX)));
    let stamp = e.with_stack(4, |e, local| {
        e.call(SET_TIME_STAMP, &args![local, negated]);
        e.mem.u32(local.addr())
    });
    e.mem.set_u32(p.wrapping_add(0x60), stamp);
    this
}

// Typed from 009cc1f0
/// Unnamed in the engine map (`thiscall`, `RET 4`): the scalar deleting destructor; the
/// destructor [`destruct`], then `operator delete` on `this` for bit 0 of `flags`. Returns
/// `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x009c_c220, destruct(e, this));
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
