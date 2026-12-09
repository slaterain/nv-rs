//! The tall grass shader property's methods the linker placed in `run_00baa660.cpp`: its RTTI
//! getter, the initialising slot that runs the shader's set-ups inside an allocation context, two
//! field setters and a pass set-up.
//!
//! No floats; the slots only store words or pass a word on.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// The RTTI record the class answers (`01200508`).
const RTTI: u32 = 0x0120_0508;
/// `00e80570` (`thiscall`, no stack words; answers a bool in `AL`).
const INITIALIZE: u32 = 0x00e8_0570;
/// The thread block's allocation context word (+0x2b4), set to 0x1c while the shader
/// initializes.
const TLS_CONTEXT: u32 = 0x2b4;
const CONTEXT_VALUE: u32 = 0x1c;

// Typed from 00baa630
/// `GetRTTI` (vtable slot +8): answers the RTTI record `01200508`. No arguments.
pub fn tall_grass_get_rtti(_e: &mut Engine) -> Ptr {
    Ptr::new(RTTI)
}

// Typed from 00baa660
/// The tall grass shader's slot +0x4c, no stack words: with the thread's allocation context set
/// to 0x1c (put back at the end), runs `00e80570`; when it answers true, runs the shader's slots
/// +0x12c, +0x134 and +0x130 and answers true, otherwise false.
pub fn tall_grass_initialize(e: &mut Engine, this: Ptr) -> bool {
    let this = this.addr();
    let at = e.tls().wrapping_add(TLS_CONTEXT);
    let saved = e.mem.u32(at);
    e.mem.set_u32(at, CONTEXT_VALUE);
    let result = (|| {
        if !e.call(INITIALIZE, &args![this]).bool() {
            return false;
        }
        for slot in [0x12cu32, 0x134, 0x130] {
            e.vcall(this, slot, &args![]);
        }
        true
    })();
    e.mem.set_u32(at, saved);
    result
}

// Typed from 00baa640
/// Slot 78 of the class's vtable, two words: stores the first at +0x120 and the second's low
/// byte at +0x124.
pub fn tall_grass_set_fields(e: &mut Engine, this: Ptr, value: u32, flag: u8) {
    e.mem.set_u32(this.addr() + 0x120, value);
    e.mem.set_u8(this.addr() + 0x124, flag);
}

// Typed from 00baa700
/// Slot 21 of the class's vtable, seven words of which only the fourth is read: the object at
/// +0x1c gets its slot +0x24 with that word's +0x10. Answers 0.
#[allow(clippy::too_many_arguments)]
pub fn tall_grass_pass_word(
    e: &mut Engine,
    this: Ptr,
    _unused_0: u32,
    _unused_1: u32,
    _unused_2: u32,
    holder: Ptr,
    _unused_4: u32,
    _unused_5: u32,
    _unused_6: u32,
) -> u32 {
    let object = e.mem.u32(this.addr() + 0x1c);
    let word = e.mem.u32(holder.addr() + 0x10);
    e.vcall(object, 0x24, &args![word]);
    0
}
