//! The shader layer's small unnamed helpers that belong to no larger set-up: the texture object's
//! borrowed byte and its field at +0xc, and a shader property's `SaveBinary` jump.
//!
//! No floats; the helpers only store words or pass a call on.

use super::low8;
use engine_core::ptr::Ptr;
use engine_core::{args, Engine};

/// `BSShaderProperty::SaveBinary` (`00ba9380`, `thiscall`, one word: the stream).
const SAVE_BINARY: u32 = 0x00ba_9380;

// Typed from 00ba3750
/// `thiscall(object, word)`: stores the word's low byte at +2 (the borrowed byte).
pub fn set_borrowed_byte(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u8(this.addr() + 2, low8(value));
}

// Typed from 00ba3760
/// `thiscall(object, word)`: stores the word at +0xc.
pub fn set_word_at_c(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0xc, value);
}

// Typed from 00bb7160
/// A slot of several shader properties' vtables (`+0x58`): jumps to `SaveBinary` (`00ba9380`) with
/// the stream unchanged.
pub fn shader_property_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(SAVE_BINARY, &args![this, stream]);
}
