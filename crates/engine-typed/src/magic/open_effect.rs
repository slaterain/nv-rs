//! The `OpenEffect` constructor and its factory (the Xbox PDB units `run_008260b0` and
//! `run_00826260`, translated in `run_008260b0.rs` and `run_00826260.rs`): an `ActiveEffect`
//! subclass that stores the `OpenEffect` vtable.
//!
//! **Native.** The `ActiveEffect` constructor is a call by address; the factory's constructor call
//! is a typed call of [`open_effect_construct`]. No floats.

use super::FAMILY;
use engine_core::prelude::*;

/// The `ActiveEffect` constructor (`00803d30`, thiscall: this, caster, spell, effect).
const ACTIVE_EFFECT_CONSTRUCT: u32 = 0x0080_3d30;
/// `OpenEffect`'s vtable (RTTI `.?AVOpenEffect@@`).
const OPEN_EFFECT_VTABLE: u32 = 0x0107_bf1c;
/// The allocator (`00401000`, cdecl: size).
const ALLOCATE: u32 = 0x0040_1000;

// Typed from 008260b0
/// The `OpenEffect` constructor (by the vtable it stores; unnamed in the engine map;
/// `thiscall`, `RET 0xc`): runs the base constructor `00803d30` with the three words, then
/// stores the vtable. Returns `this`.
pub fn open_effect_construct(
    e: &mut Engine,
    this: Ptr,
    caster: u32,
    spell: u32,
    effect: u32,
) -> Ptr {
    e.call(ACTIVE_EFFECT_CONSTRUCT, &args![this, caster, spell, effect]);
    e.mem.set_u32(this.addr(), OPEN_EFFECT_VTABLE);
    this
}

// Typed from 00826260
/// Unnamed in the engine map (`cdecl`, three words): allocates a 0x48-byte `OpenEffect`
/// (`00401000`) and constructs it with the three words (`008260b0`); returns it, or null when
/// the allocation fails.
pub fn open_effect_make(e: &mut Engine, caster: u32, spell: u32, effect: u32) -> u32 {
    let block = e.call(ALLOCATE, &args![0x48u32]).u32();
    if block == 0 {
        return 0;
    }
    typed_call!(
        FAMILY,
        0x0082_60b0,
        open_effect_construct(e, Ptr::new(block), caster, spell, effect)
    )
    .addr()
}

/// This module's functions, by exe address.
pub(super) fn funcs() -> Vec<(u32, AbiFn)> {
    vec![
        entry!(0x0082_60b0, open_effect_construct(Ptr, u32, u32, u32) -> Ptr),
        entry!(0x0082_6260, open_effect_make(u32, u32, u32) -> u32),
    ]
}
