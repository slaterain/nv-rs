//! A shader property's methods the linker placed in `run_00bb04b0`: the constructor and
//! destructor, the deleting destructor, the copy, the clamp-mode and field setters, and the small
//! vtable slots that answer a record or a field.
//!
//! The object is 0xa0 bytes: the base `BSShaderProperty`'s 0x60, then this class's own fields at
//! +0x60 (a word), +0x68 (a float), +0x6c to +0x8c (three-word blocks), +0x90 (a counted
//! reference), +0x94 (a word), +0x98 (a byte as a word) and +0x9c (a word).
//!
//! No float maths: the float stored is an `FLD`/`FSTP` copy, `x87_quiet_bits`.

use crate::image;
use engine_core::ptr::Ptr;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// The current pass (`012005e0`).
const PASS: u32 = 0x0120_05e0;
/// The records answered: `012005c0` and `012005fc`.
const RECORD_012005C0: u32 = 0x0120_05c0;
const RTTI_012005FC: u32 = 0x0120_05fc;
/// The base property's constructor (`00ba8e50`), copy (`00ba8b10`) and destructor body
/// (`00baa0e0`); this property's vtable (`010b9008`).
const SHADER_PROPERTY_CONSTRUCT: u32 = 0x00ba_8e50;
const SHADER_PROPERTY_COPY: u32 = 0x00ba_8b10;
const PROPERTY_VTABLE: u32 = 0x010b_9008;
/// The sized free (`00aa1460`) and the interlocked imports.
const NI_FREE: u32 = 0x00aa_1460;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

image! {
    /// The shader property on PC, 0xa0 bytes: the fields this module reads, the rest unnamed.
    pub struct ShaderProperty / ShaderPropertyImage: 0xa0 {
        0x00 vtable: u32,
        0x04 base: [u8; 0x5c],
        /// A word the constructor stores and the destructor clears.
        0x60 word_60: u32,
        0x64 padding_64: u32,
        /// A float (the constructor's word, copied through the x87).
        0x68 float_68: u32,
        /// Three-word blocks (0x6c, 0x78, 0x84).
        0x6c block_6c: [u32; 3],
        0x78 block_78: [u32; 3],
        0x84 block_84: [u32; 3],
        /// A counted reference, released by the destructor.
        0x90 reference: u32,
        /// A word the setters and getters use.
        0x94 word_94: u32,
        /// A byte as a word, and a word.
        0x98 flag_98: u32,
        0x9c word_9c: u32,
    }
}

/// A reference-counted object released: `InterlockedDecrement` on its count at +4, and deleted
/// through its vtable slot +4 when that answers 0.
fn release_reference(e: &mut Engine, object: u32) {
    let left = e
        .call(INTERLOCKED_DECREMENT, &args![object.wrapping_add(4)])
        .u32();
    if left == 0 {
        e.vcall(object, 4, &args![]);
    }
}

// Typed from 00bb0490
/// A vtable entry at `010b8fa4`, no stack words: calls the shader's own vtable +0x128 with its
/// pass (`012005e0`).
pub fn start_pass(e: &mut Engine, this: Ptr) {
    let pass = e.mem.u32(PASS);
    e.vcall(this.addr(), 0x128, &args![pass]);
}

// Typed from 00bb0540
/// A vtable entry at `010b8e88` (`ECX` unread): answers the address `012005c0`.
pub fn record_c0(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(RECORD_012005C0)
}

// Typed from 00bb0cf0
/// A vtable entry at `010b90d0`, one word: +0x94 becomes 0 when the word is 3, else 3.
pub fn set_clamp_d3d(e: &mut Engine, this: Ptr, value: u32) {
    let result = if value.wrapping_sub(3) != 0 { 3 } else { 0 };
    e.mem
        .set_u32(this.addr() + ShaderProperty::word_94.off, result);
}

// Typed from 00bb0d10
/// A vtable entry at `010b9010` (`ECX` unread): answers the address `012005fc`.
pub fn rtti(_e: &mut Engine, _this: Ptr) -> Ptr {
    Ptr::new(RTTI_012005FC)
}

// Typed from 00bb0d20
/// A vtable entry at `010b90d4`: answers the word +0x94.
pub fn get_word_94(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + ShaderProperty::word_94.off)
}

// Typed from 00bb0d30
/// A vtable entry at `010b90d8`, one word: stores it at +0x94.
pub fn set_word_94(e: &mut Engine, this: Ptr, value: u32) {
    e.mem
        .set_u32(this.addr() + ShaderProperty::word_94.off, value);
}

// Typed from 00bb0d40
#[allow(clippy::too_many_arguments)]
/// The property constructor (vtable `010b9008`), seven words: runs the base constructor; stores
/// the float (through the x87) at +0x68 and the first word at +0x60; copies three words from the
/// fourth word's pointer to +0x6c, the fifth's to +0x78, the third's to +0x84; clears +0x90 and
/// +0x94, stores the sixth at +0x9c and whether the seventh is non-zero at +0x98. Answers `this`.
pub fn construct(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    value: u32,
    third: u32,
    fourth: u32,
    fifth: u32,
    sixth: u32,
    seventh: u32,
) -> Ptr {
    let base = this.addr();
    e.call(SHADER_PROPERTY_CONSTRUCT, &args![base]);
    e.mem.set_u32(
        base + ShaderProperty::float_68.off,
        engine_core::x87::x87_quiet_bits(value),
    );
    e.mem.set_u32(base + ShaderProperty::word_60.off, first);
    e.mem.set_u32(base, PROPERTY_VTABLE);
    for (target, source) in [(0x6cu32, fourth), (0x78, fifth), (0x84, third)] {
        for index in 0..3 {
            let word = e.mem.u32(source + 4 * index);
            e.mem.set_u32(base + target + 4 * index, word);
        }
    }
    e.mem.set_u32(base + ShaderProperty::reference.off, 0);
    e.mem.set_u32(base + ShaderProperty::word_94.off, 0);
    e.mem.set_u32(base + ShaderProperty::word_9c.off, sixth);
    e.mem
        .set_u32(base + ShaderProperty::flag_98.off, u32::from(seventh != 0));
    this
}

// Typed from 00bb0de0
/// The property destructor: the vtable; +0x60 cleared; the reference at +0x90 released and
/// cleared; then released again when still set (the member's own destructor); the base
/// property's destructor body.
pub fn destroy(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, PROPERTY_VTABLE);
    e.mem.set_u32(base + ShaderProperty::word_60.off, 0);
    let held = e.mem.u32(base + ShaderProperty::reference.off);
    if held != 0 {
        release_reference(e, held);
        e.mem.set_u32(base + ShaderProperty::reference.off, 0);
    }
    let held = e.mem.u32(base + ShaderProperty::reference.off);
    if held != 0 {
        release_reference(e, held);
    }
    typed_call!(
        FAMILY,
        0x00ba_a0e0,
        super::effects::property_destroy(e, Ptr::new(base))
    );
}

// Typed from 00bb0e90
/// A vtable entry at `010adf7c` and `010b90bc`: answers the word +0x90.
pub fn get_reference(e: &mut Engine, this: Ptr) -> u32 {
    e.mem.u32(this.addr() + ShaderProperty::reference.off)
}

// Typed from 00bb0ea0
/// The scalar deleting destructor (slot +0), `RET 4`: [`destroy`], then with bit 0 of the flags
/// the 0xa0 bytes freed. Answers `this`.
pub fn delete_object(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00bb_0de0, destroy(e, this));
    if flags & 1 != 0 {
        e.call(NI_FREE, &args![this, 0xa0u32]);
    }
    this
}

// Typed from 00bb0ed0
/// The property's copy into `target`, two words (the target, a word passed on): the base copy;
/// +0x60 and +0x6c..+0x8c copied; then the reference at +0x90 (the target's old one released when
/// it differs, the source's taken with a count when not null) and the word +0x94.
pub fn copy_into(e: &mut Engine, this: Ptr, target: u32, word: u32) {
    let base = this.addr();
    e.call(SHADER_PROPERTY_COPY, &args![base, target, word]);
    let value = e.mem.u32(base + ShaderProperty::word_60.off);
    e.mem.set_u32(target + ShaderProperty::word_60.off, value);
    for offset in (ShaderProperty::block_6c.off..=0x8c).step_by(4) {
        let value = e.mem.u32(base + offset);
        e.mem.set_u32(target + offset, value);
    }
    let old = e.mem.u32(target + ShaderProperty::reference.off);
    if old != e.mem.u32(base + ShaderProperty::reference.off) {
        if old != 0 {
            release_reference(e, old);
        }
        let new = e.mem.u32(base + ShaderProperty::reference.off);
        e.mem.set_u32(target + ShaderProperty::reference.off, new);
        if new != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![new + 4]);
        }
    }
    let value = e.mem.u32(base + ShaderProperty::word_94.off);
    e.mem.set_u32(target + ShaderProperty::word_94.off, value);
}
