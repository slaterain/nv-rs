//! `fallout/ai/run_008caa70` (the Xbox PDB's source unit), part 1: the small leaves of
//! `ArrowProjectile`'s code and of the `MobileObject` base it builds on - the copy constructor,
//! the two base constructors and the clear, the critical-section forwarder, the word setters and
//! getters, the collision record's constructor, the two-word forwarder, and the cached collision
//! layer. Runs on main and on the AI threads like the rest of the family; none of these compute a
//! float.

use engine_core::ptr::Ptr;
use engine_core::typed::leaf;
use engine_core::{args, typed_call, Engine};

/// `0044fae0`: the base constructor of the object at `008caab0`.
const BASE_CONSTRUCTOR: u32 = 0x0044_fae0;
/// `0044fb00`: on its argument it calls the import slot `00fdf058` (`DeleteCriticalSection`).
const DELETE_CRITICAL_SECTION: u32 = 0x0044_fb00;
/// `005dbe10`: the collision layer, cached by [`cached_layer`] in the word at `011dfc9c`.
const COLLISION_LAYER: u32 = 0x005d_be10;
/// The word [`cached_layer`] caches the layer in.
const CACHED_LAYER_WORD: u32 = 0x011d_fc9c;
/// `00cb2d90` and `004a3f10`: the two forwarders of `008cd6a0`.
const FORWARD_FIRST: u32 = 0x00cb_2d90;
const FORWARD_SECOND: u32 = 0x004a_3f10;

// Typed from 008caa70
/// Copies the three words at `source` to `this` (a 12-byte copy constructor). Returns `this`.
pub fn copy_three_words(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    for i in 0..3 {
        let word = e.mem.u32(source.addr() + 4 * i);
        e.mem.set_u32(this.addr() + 4 * i, word);
    }
    this
}

// Typed from 008caab0
/// Runs the base constructor `0044fae0` on `this`, then clears the words at +0x44 and +0x40.
/// Returns `this`.
pub fn construct_base(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCTOR, &args![this]);
    e.mem.set_u32(this.addr() + 0x44, 0);
    e.mem.set_u32(this.addr() + 0x40, 0);
    this
}

// Typed from 008caae0
/// Clears the word at +0xc. Returns `this`.
pub fn clear_word_c(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u32(this.addr() + 0xc, 0);
    this
}

// Typed from 008cab00
/// A forwarder: it hands `this` to `0044fb00`, which calls the import slot `00fdf058`
/// (`DeleteCriticalSection`) on it.
pub fn delete_critical_section(e: &mut Engine, this: Ptr) {
    e.call(DELETE_CRITICAL_SECTION, &args![this]);
}

// Typed from 008cc6d0
/// Stores `value` in the word at +0x8C.
pub fn set_word_8c(e: &mut Engine, this: Ptr, value: u32) {
    e.mem.set_u32(this.addr() + 0x8c, value);
}

// Typed from 008cc730
/// Does nothing with `this` and its four stack words.
pub fn nothing(_e: &mut Engine, _this: Ptr, _a: u32, _b: u32, _c: u32, _d: u32) {}

// Typed from 008cdd90
/// The word at +0xA8 (the arrow's enchantment).
pub fn word_at_a8(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + 0xa8)
}

// Typed from 008cc6f0
/// The collision record's constructor: constructs in place the point (+4), the normal (+0x10),
/// the velocity (+0x1C) and the rotation (+0x30). Returns `this`.
pub fn construct_collision_record(e: &mut Engine, this: Ptr) -> Ptr {
    for offset in [0x04, 0x10, 0x1c, 0x30] {
        typed_call!(
            leaf::FAMILY,
            0x0068_15c0,
            leaf::same_word(e, this.addr() + offset)
        );
    }
    this
}

// Typed from 008cd6a0
/// Forwards `first` to `00cb2d90` on `this` and `second` to `004a3f10` on `this + 0x30`.
pub fn forward_two_words(e: &mut Engine, this: Ptr, first: u32, second: u32) {
    e.call(FORWARD_FIRST, &args![this, first]);
    e.call(FORWARD_SECOND, &args![this.addr() + 0x30, second]);
}

// Typed from 008cddb0
/// The value `005dbe10` returns, asked once and cached in the word at `011dfc9c` (asked again
/// while it is 0).
pub fn cached_layer(e: &mut Engine) -> u32 {
    if e.mem.u32(CACHED_LAYER_WORD) == 0 {
        let value = e.call(COLLISION_LAYER, &args![]).u32();
        e.mem.set_u32(CACHED_LAYER_WORD, value);
    }
    e.mem.u32(CACHED_LAYER_WORD)
}
