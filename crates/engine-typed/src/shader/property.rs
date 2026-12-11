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
const PASS_RECORD: u32 = 0x0120_05c0;
const PROPERTY_RTTI: u32 = 0x0120_05fc;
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
    Ptr::new(PASS_RECORD)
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
    Ptr::new(PROPERTY_RTTI)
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

/// The thread block's allocation context word (+0x2b4), set while a function makes its parts.
const TLS_CONTEXT: u32 = 0x2b4;
/// `BSShaderProperty::GetViewerStrings` (`00ba9890`) and the viewer-string makers: `00a7d330`
/// (a name), `00a7d4d0` (a label and an int), `00a7d550` (a float), `00a7d5a0` (a pointer),
/// `00a7d5e0` (a text), `00a7d370` (a label and a flag) and `00a7db60` (a label and a word);
/// the array's grow (`0096ad30`) and set (`0096ae90`); the texture name (`00c4bb40`).
const GET_VIEWER_STRINGS: u32 = 0x00ba_9890;
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;
const VIEWER_STRING_POINTER: u32 = 0x00a7_d5a0;
const VIEWER_STRING_FLAG: u32 = 0x00a7_d370;
const VIEWER_STRING_WORD: u32 = 0x00a7_db60;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const TEXTURE_NAME: u32 = 0x00c4_bb40;
/// The labels: the word at +0x60's, the reference's, the flag's and the +0x98's.
const LABEL_60: u32 = 0x010b_90ec;
const LABEL_REFERENCE: u32 = 0x010a_e79c;
const LABEL_FLAG: u32 = 0x010a_e344;
const LABEL_98: u32 = 0x010b_90dc;
/// `00654640` and `RenderPassArray::Add` (`00ba9ee0`).
const GEOMETRY_CALL: u32 = 0x0065_4640;
const RENDER_PASS_ARRAY_ADD: u32 = 0x00ba_9ee0;
/// An `NiPointer` assignment: nothing when the slot already holds the object; else the old one
/// released, the slot set and the new object's count incremented.
fn assign_pointer(e: &mut Engine, slot: u32, object: u32) {
    let old = e.mem.u32(slot);
    if old == object {
        return;
    }
    if old != 0 {
        release_reference(e, old);
    }
    e.mem.set_u32(slot, object);
    if object != 0 {
        e.call(INTERLOCKED_INCREMENT, &args![object.wrapping_add(4)]);
    }
}

/// Adds `text` at the end of the viewer-string array, grown first when full.
fn add_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let index = u32::from(e.mem.u16(strings + 0xa));
    if index >= u32::from(e.mem.u16(strings + 8)) {
        let grow = u32::from(e.mem.u16(strings + 0xe));
        e.call(ARRAY_SET_SIZE, &args![strings, grow.wrapping_add(index)]);
    }
    e.with_stack(4, |e, element| {
        e.mem.set_u32(element.addr(), text);
        e.call(ARRAY_SET_AT, &args![strings, index, element.addr()]);
    });
}

/// The allocation context set around `body`, put back after.
fn in_context<R>(e: &mut Engine, context: u32, body: impl FnOnce(&mut Engine) -> R) -> R {
    let tls = e.tls();
    let saved = e.mem.u32(tls + TLS_CONTEXT);
    e.mem.set_u32(tls + TLS_CONTEXT, context);
    let result = body(e);
    e.mem.set_u32(tls + TLS_CONTEXT, saved);
    result
}

// Typed from 00bb0fc0
/// A vtable entry at `010b90a8`, six words (a geometry, a key, an unread word, a high key, two
/// unread words): with the allocation context at 0x29, when the key differs from +0x38, the
/// render-pass array is made, emptied, given pass 0x2cf for the geometry and `high << 8 | key`
/// stored at +0x38. Answers the array at +0x3c.
#[allow(clippy::too_many_arguments)]
pub fn rebuild_passes(
    e: &mut Engine,
    this: Ptr,
    geometry: u32,
    key: u32,
    _unused_2: u32,
    high: u32,
    _unused_4: u32,
    _unused_5: u32,
) -> u32 {
    let base = this.addr();
    in_context(e, 0x29, |e| {
        if e.mem.u32(base + 0x38) != key {
            typed_call!(
                FAMILY,
                0x00ba_95e0,
                super::accumulator::check_create_pass_array(e, Ptr::new(base), 1)
            );
            let array = e.mem.u32(base + 0x3c);
            e.mem.set_u32(array + 0x10, 0);
            let array = e.mem.u32(base + 0x3c);
            e.call(
                RENDER_PASS_ARRAY_ADD,
                &args![array, geometry, 0x2cfu32, 1u32, 0u32, 0u32, 0u32, 0u32, 0u32],
            );
            e.mem.set_u32(base + 0x38, (high << 8) | key);
        }
        e.mem.u32(base + 0x3c)
    })
}

// Typed from 00bb1080
/// A vtable entry at `010b9050`, one word (the clone's process): with the allocation context at
/// 0x29, allocates 0xa0 bytes; when that succeeds, runs the base constructor on them, stores 0.0
/// at +0x68, the vtable, clears +0x60, +0x90, +0x9c, sets +0x98 to 1 and +0x1c to 0x12. Then
/// this property is copied into it (a null block is passed as it is). Answers the new property.
pub fn create_clone(e: &mut Engine, this: Ptr, word: u32) -> u32 {
    in_context(e, 0x29, |e| {
        let block = e.call(0x00aa_13e0, &args![0xa0u32]).u32();
        if block != 0 {
            e.call(SHADER_PROPERTY_CONSTRUCT, &args![block]);
            e.mem.set_u32(block + ShaderProperty::float_68.off, 0);
            e.mem.set_u32(block, PROPERTY_VTABLE);
            e.mem.set_u32(block + ShaderProperty::word_60.off, 0);
            e.mem.set_u32(block + ShaderProperty::reference.off, 0);
            e.mem.set_u32(block + ShaderProperty::flag_98.off, 1);
            e.mem.set_u32(block + ShaderProperty::word_9c.off, 0);
            e.mem.set_u32(block + 0x1c, 0x12);
        }
        typed_call!(FAMILY, 0x00bb_0ed0, copy_into(e, this, block, word));
        block
    })
}

// Typed from 00bb1160
/// A vtable entry at `010b9068`: `GetViewerStrings`, one word (the string array). After the
/// base's strings it adds: the class name, the word at +0x60, the reference's texture name (or
/// the reference as a pointer), a flag when the vtable +0xcc answers 0, and the word at +0x98.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let base = this.addr();
    e.call(GET_VIEWER_STRINGS, &args![base, strings]);
    let rtti = e.mem.u32(PROPERTY_RTTI);
    let string = e.call(VIEWER_STRING, &args![rtti]).u32();
    add_viewer_string(e, strings, string);
    let value = e.mem.u32(base + ShaderProperty::word_60.off);
    let string = e.call(VIEWER_STRING_INT, &args![LABEL_60, value]).u32();
    add_viewer_string(e, strings, string);
    let reference = e.mem.u32(base + ShaderProperty::reference.off);
    if reference != 0 {
        let name = e.call(TEXTURE_NAME, &args![reference]).u32();
        let string = if name != 0 {
            e.call(VIEWER_STRING_TEXT, &args![LABEL_REFERENCE, name])
                .u32()
        } else {
            let reference = e.mem.u32(base + ShaderProperty::reference.off);
            e.call(VIEWER_STRING_POINTER, &args![LABEL_REFERENCE, reference])
                .u32()
        };
        add_viewer_string(e, strings, string);
    }
    if e.vcall(base, 0xcc, &args![]).u32() == 0 {
        let string = e.call(VIEWER_STRING_FLAG, &args![LABEL_FLAG, 1u32]).u32();
        add_viewer_string(e, strings, string);
    }
    let value = e.mem.u32(base + ShaderProperty::flag_98.off);
    let string = e.call(VIEWER_STRING_WORD, &args![LABEL_98, value]).u32();
    add_viewer_string(e, strings, string);
}

// Typed from 00bb12e0
/// A vtable entry at `010b90a4`, one word (a geometry): the geometry's +0x9c block (its
/// properties updated first when the address is null, then read as it is); its +0x14 object
/// (null: answers false). The reference at +0x90 takes the texture (+8) of the first entry of
/// that object's +0x20 array (null when there is none); the vtable +0xd0 gets bits 12..13 of
/// that entry's `u16` +4 (3 without an entry); `00654640(geometry, object)`. Answers true.
pub fn take_texture(e: &mut Engine, this: Ptr, geometry: u32) -> bool {
    let base = this.addr();
    let block = geometry.wrapping_add(0x9c);
    if block == 0 {
        typed_call!(
            crate::scene::FAMILY,
            0x00a5_a040,
            crate::scene::properties::update_properties(e, Ptr::new(geometry))
        );
    }
    let object = e.mem.u32(block.wrapping_add(0x14));
    if object == 0 {
        return false;
    }
    let entries = e.mem.u32(object + 0x20);
    let entry = e.mem.u32(entries);
    let texture = if entry != 0 { e.mem.u32(entry + 8) } else { 0 };
    assign_pointer(e, base + ShaderProperty::reference.off, texture);
    let entries = e.mem.u32(object + 0x20);
    let entry = e.mem.u32(entries);
    let mode = if entry != 0 {
        (u32::from(e.mem.u16(entry + 4)) >> 12) & 3
    } else {
        3
    };
    e.vcall(base, 0xd0, &args![mode]);
    e.call(GEOMETRY_CALL, &args![geometry, object]);
    true
}

/// The constant names `CreateConstantMaps` points at and the globals they describe: the ambient
/// colour (`010b8fe4`), eye position (`010b8fdc`), velocity (`0103c35c`), min (`010943dc`),
/// max (`010943e0`), params (`010b8fd4`), camera up (`010b8fcc`), the world-view-projection
/// transpose (`010a1e50`), and the two globals the map entries read: `012005e4`, `012005f0`.
const AMBIENT_COLOR: u32 = 0x010b_8fe4;
const EYE_POS: u32 = 0x010b_8fdc;
const VELOCITY: u32 = 0x0103_c35c;
const MIN: u32 = 0x0109_43dc;
const MAX: u32 = 0x0109_43e0;
const PARAMS: u32 = 0x010b_8fd4;
const CAM_UP: u32 = 0x010b_8fcc;
const WORLD_VIEW_PROJ_TRANSPOSE: u32 = 0x010a_1e50;
const EYE_POS_GLOBAL: u32 = 0x0120_05e4;
const CAM_UP_GLOBAL: u32 = 0x0120_05f0;
/// The empty constant name (`01011584`), the constant map constructor (`00b7e330`).
const EMPTY_NAME: u32 = 0x0101_1584;
const CONSTANT_MAP_CONSTRUCT: u32 = 0x00b7_e330;

/// One `0x10000006` entry: one register of 0xc bytes at `data`.
fn point_entry(name: u32, register: u32, data: u32) -> [u32; 10] {
    [
        name,
        0x1000_0006,
        0,
        register,
        1,
        EMPTY_NAME,
        0xc,
        4,
        data,
        0,
    ]
}

/// One constant map of a shader's `CreateConstantMaps`: 0x44 bytes allocated, the map
/// constructed in them with the shader's word +0x18 and `kind` (null when the allocation
/// failed), assigned to the pointer at `this + slot`.
fn make_constant_map(e: &mut Engine, this: u32, slot: u32, kind: u32) {
    let block = e.call(0x00aa_13e0, &args![0x44u32]).u32();
    let map = if block != 0 {
        let renderer = e.mem.u32(this + 0x18);
        e.call(CONSTANT_MAP_CONSTRUCT, &args![block, renderer, kind])
            .u32()
    } else {
        0
    };
    assign_pointer(e, this + slot, map);
}

/// One constant entry: the map's vtable slot +8 (the map read through the pointer at
/// `this + slot`) with the ten words.
fn add_constant_entry(e: &mut Engine, this: u32, slot: u32, words: [u32; 10]) {
    let map = e.mem.u32(this + slot);
    e.vcall(map, 8, &words);
}

// Typed from 00bb0a80
/// A vtable entry at `010b9050`... the precipitation shader's `CreateConstantMaps`, no stack
/// words: when the pixel constant map (+0x30) is null, one of kind 2 is made with the ambient
/// colour (register 0); when the vertex one (+0x34) is null, one of kind 0 is made with the
/// world-view-projection transpose (0x20000009, 4) and six point entries (eye position 8,
/// velocity 9, min 0xa, max 0xb, params 0xc, camera up 0xd), each 0xc bytes.
pub fn create_constant_maps(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    if e.mem.u32(base + 0x30) == 0 {
        make_constant_map(e, base, 0x30, 2);
        add_constant_entry(e, base, 0x30, point_entry(AMBIENT_COLOR, 0, base + 0xa0));
    }
    if e.mem.u32(base + 0x34) == 0 {
        make_constant_map(e, base, 0x34, 0);
        let entries = [
            [
                WORLD_VIEW_PROJ_TRANSPOSE,
                0x2000_0009,
                0,
                0,
                4,
                0,
                0,
                0,
                0,
                0,
            ],
            point_entry(EYE_POS, 8, EYE_POS_GLOBAL),
            point_entry(VELOCITY, 9, base + 0x6c),
            point_entry(MIN, 0xa, base + 0x78),
            point_entry(MAX, 0xb, base + 0x84),
            point_entry(PARAMS, 0xc, base + 0x90),
            point_entry(CAM_UP, 0xd, CAM_UP_GLOBAL),
        ];
        for words in entries {
            add_constant_entry(e, base, 0x34, words);
        }
    }
}
