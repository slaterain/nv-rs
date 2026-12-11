//! `fallout/ai/run_008d05c0` (the Xbox PDB's source unit): an empty vtable method, the destructor
//! of an object passed by value (its three words from the second stack word on, destroyed at their
//! address) and a method that answers the float 0.0. Runs on main and on the AI threads like the
//! rest of the family; the destructor only lays words on the stack, it computes no float.

use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

// Typed from 008d05e0
/// An empty method (in a vtable): `thiscall` with three stack words, none read.
pub fn empty_3(_e: &mut Engine, _this: Ptr, _unused_0: u32, _unused_1: u32, _unused_2: u32) {}

// Typed from 008d05c0
/// Destroys the object passed by value from the second stack word on (`00483710` on the address of
/// that word; `RET 0x10`): the three words from the second on are laid out as the exe has them on
/// the stack and the destructor gets their address. The first word is not read.
pub fn destroy_by_value(
    e: &mut Engine,
    _this: Ptr,
    _unused: u32,
    value_1: u32,
    value_2: u32,
    value_3: u32,
) {
    e.with_stack(0xc, |e, words| {
        for (i, word) in (0u32..).zip([value_1, value_2, value_3]) {
            e.mem.set_u32(words.addr() + 4 * i, word);
        }
        e.call(0x0048_3710, &args![words]);
    });
}

// Typed from 008d05f0
/// Answers 0.0 (`FLDZ`); the stack word (`RET 4`) is not read.
pub fn zero_float(_e: &mut Engine, _this: Ptr, _unused: u32) -> f32 {
    0.0
}
