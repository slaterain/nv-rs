//! `bhkConvexTransformShape` (`bhkconvextransformshape.rs`): the destructor, the Cinfo size,
//! the constructor, the Cinfo copy, the object creator, the member copy, the binary load and
//! save, the link object, the streamable registration, can-share, the clone, `CreateCinfo`,
//! `Init`, the child release, the link, the display geometry, the viewer strings, the
//! sized-delete destructor and `GetRTTI`.
//!
//! `bhkConvexTransformShape` is a `bhkShape` (0x14 bytes): its Havok shape is at `+8` and its
//! construction info at `+0xC`. The Havok shape keeps the wrapped child at `+0x18` (a `bhk`
//! wrapper whose Havok object is at `+8`) and its 4x4 transform at `+0x20` (64 bytes; the
//! translation row at `+0x50`). The construction info this class builds is a 16-byte aligned
//! 0x50-byte block: radius at `+4`, the child pointer at `+8`, the transform at `+0x10`
//! (identity, zero translation row at `+0x40`).
//!
//! **Threads.** Shapes are built, cloned, streamed and queried on the main thread and the
//! Havok threads: [`Threads::Both`] as the family. **Floats.** x87 loads and stores go through
//! [`x87_quiet`] / [`x87_quiet_bits`]; the `MULPS` lane keeps the destination operand's NaN
//! first, then the source's.

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// `operator new` (`00aa13e0`, cdecl, size), the pooled allocator at `011f6238` and its
/// allocate method `(size)` (`00aa3e40`), and the base constructor (`00c87c30`).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable` methods: `Kill`, the clone lock and unlock.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkShape` methods: `CopyMembers`, `CanShare`, `Link`, `LinkObject`.
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
const SHAPE_LINK: u32 = 0x00c8_4e50;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
/// `NiObject::RegisterStreamables` reached through `00aa0ad0`, a jump to `00a81fe0`.
const REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
/// `NiStream` methods (`this` is the stream): `00a645b0` (unnamed, no arguments) and
/// `GetObjectFromLinkID` (`00a63430`).
const STREAM_UNNAMED_READ: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `bhkStream::Endian` (`00c8c020`, cdecl, one pointer): swaps the transform at `cinfo + 0x10`.
const ENDIAN: u32 = 0x00c8_c020;
/// Two unnamed cdecl helpers: `(out, matrix)` writes 36 bytes (nine floats) for the 4x4
/// matrix (`00624b10`), and `(out, source)` writes 12 bytes (three floats, `00458620`).
const MATRIX_TO_ROTATION: u32 = 0x0062_4b10;
const COPY_POINT: u32 = 0x0045_8620;
/// The Havok transform shape constructor `(child, transform, 1)` (`00d5d7a0`) and
/// `hkReferencedObject::removeReference` (`00c905b0`).
const HK_TRANSFORM_CONSTRUCT: u32 = 0x00d5_d7a0;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The display node: constructor `(0)` (`00a5ecb0`, `this` is the 0xAC-byte block), the fixed
/// string maker (`00a5b690`) and `SetName` (`00a5b950`, takes the address of the fixed
/// string).
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const SET_NAME: u32 = 0x00a5_b950;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NODE_NAME: u32 = 0x010c_4074;
/// Imports: `InterlockedIncrement` and `InterlockedDecrement` (stdcall, one argument).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`00a7d330`, cdecl), `NiPoint3::GetViewerString` (`00a59af0`) and
/// `NiMatrix3::GetViewerString` (`00a598f0`), the last two with `this` the value and the name
/// pushed.
const VIEWER_STRING: u32 = 0x00a7_d330;
const POINT3_VIEWER_STRING: u32 = 0x00a5_9af0;
const MATRIX3_VIEWER_STRING: u32 = 0x00a5_98f0;
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_CONVEX_TRANSFORM_SHAPE: u32 = 0x010c_aa0c;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
const COUNT_CONVEX_TRANSFORM_SHAPE: u32 = 0x0126_86ac;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_86b0;
/// The identity transform used when there is no Havok shape (64 bytes), and the float
/// `1.0`-style default radius the construction info starts with.
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
/// The names the position and rotation viewer strings are made under.
const POSITION_NAME: u32 = 0x010c_6050;
const ROTATION_NAME: u32 = 0x010c_604c;

fn increment_count(e: &mut Engine, counter: u32) {
    let value = e.global::<u32>(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// Copies `len` bytes.
fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
}

/// The Cinfo of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// The wrapped child's Havok object: `this`, its Havok shape (`+8`), the child wrapper
/// (`+0x18`) and its Havok object (`+8`) in turn; 0 when any link is missing.
fn child_object(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return 0;
    }
    let wrapper = e.mem.u32(shape + 0x18);
    if wrapper == 0 {
        return 0;
    }
    e.mem.u32(wrapper + 8)
}

/// The address of the 64-byte transform of `this`: the Havok shape's `+0x20`, or the
/// default at `01268370` when there is no `this` or no Havok shape.
fn transform_of(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return DEFAULT_TRANSFORM;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        DEFAULT_TRANSFORM
    } else {
        shape + 0x20
    }
}

/// One lane of `MULPS dest, source`: a NaN in the destination operand wins (quieted), then a
/// NaN in the source operand, otherwise the product.
fn mulps_lane(dest: u32, source: u32) -> u32 {
    let quiet_bit = 0x0040_0000;
    if f32::from_bits(dest).is_nan() {
        dest | quiet_bit
    } else if f32::from_bits(source).is_nan() {
        source | quiet_bit
    } else {
        (f32::from_bits(dest) * f32::from_bits(source)).to_bits()
    }
}

/// Byte-swaps the four words at `cinfo + 0x40` in place, then hands `cinfo + 0x10` to
/// `bhkStream::Endian`.
fn swap_transform(e: &mut Engine, cinfo: u32) {
    for offset in [0x40, 0x44, 0x48, 0x4c] {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
    e.call(ENDIAN, &args![cinfo + 0x10]);
}

/// Allocates `size` bytes from the current Havok allocator (router `+0x10`, slot `+4`) and
/// stores the size in the 16-bit word at block `+4`.
#[allow(clippy::cast_possible_truncation)] // The exe stores the size's low 16 bits.
fn allocate_havok(e: &mut Engine, size: u32) -> u32 {
    const MEMORY_ROUTER: u32 = 0x00c8_5750;
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(block + 4, size as u16);
    block
}

/// Raises the per-thread allocation word to 0x10 and answers the old value.
fn enter_scope(e: &mut Engine) -> u32 {
    let word = e.tls() + SCOPE_WORD;
    let old = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    old
}

/// Puts the per-thread allocation word back.
fn leave_scope(e: &mut Engine, old: u32) {
    let word = e.tls() + SCOPE_WORD;
    e.mem.set_u32(word, old);
}

/// Appends `text` to the viewer-string list: grows it by its grow-by (`0096ad30`) when the
/// count (`+0xA`) has reached the capacity (`+8`), then stores at the count's index
/// (`0096ae90`).
fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
    const STRINGS_GROW: u32 = 0x0096_ad30;
    const STRINGS_SET_AT: u32 = 0x0096_ae90;
    let index = u32::from(e.mem.u16(list + 0xa));
    let capacity = u32::from(e.mem.u16(list + 8));
    if index >= capacity {
        let grow_by = u32::from(e.mem.u16(list + 0xe));
        e.call(STRINGS_GROW, &args![list, grow_by + index]);
    }
    e.with_stack(4, |e, value| {
        e.mem.set_u32(value.addr(), text);
        e.call(STRINGS_SET_AT, &args![list, index, value]);
    });
}

// Typed from 00cce900
/// `bhkConvexTransformShape::~bhkConvexTransformShape`: sets the class vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `012686ac` and runs the
/// `bhkConvexShape` destructor body (`00c9fb00`).
pub fn bhk_convex_transform_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CONVEX_TRANSFORM_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_CONVEX_TRANSFORM_SHAPE);
    e.set_global(COUNT_CONVEX_TRANSFORM_SHAPE, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c9_fb00,
        super::convex_shape::bhk_convex_shape_destructor(e, this)
    );
}

// Typed from 00cce980
/// `bhkConvexTransformShape::QCinfoSize`: takes no arguments and answers 0x50, the size of
/// the construction info this class builds.
pub fn bhk_convex_transform_shape_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x50
}

// Typed from 00cce990
/// `bhkConvexTransformShape` constructor: the base constructor (`00c87c30`), `+0xC` and
/// `+0x10` cleared, then the vtable of each class on the way down (`bhkShape`,
/// `bhkSphereRepShape`, `bhkConvexShape`, `bhkConvexTransformShape`), each with its
/// live-object count raised. Answers `this`.
pub fn fn_00cce990(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in [
        (VTABLE_SHAPE, COUNT_SHAPE),
        (VTABLE_SPHERE_REP_SHAPE, COUNT_SPHERE_REP_SHAPE),
        (VTABLE_CONVEX_SHAPE, COUNT_CONVEX_SHAPE),
        (VTABLE_CONVEX_TRANSFORM_SHAPE, COUNT_CONVEX_TRANSFORM_SHAPE),
    ] {
        e.mem.set_u32(this.addr(), vtable);
        increment_count(e, counter);
    }
    this
}

// Typed from 00ccea00
/// `bhkConvexTransformShape::CopyCinfo`: `bhkConvexShape::CopyCinfo`, then the Havok
/// shape's child wrapper pointer (`+0x18`, 0 without a Havok shape) into the Cinfo's `+8`
/// and the 64-byte transform (the Havok shape's `+0x20`, or the default at `01268370`) into
/// the Cinfo's `+0x10`.
pub fn bhk_convex_transform_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    typed_call!(
        FAMILY,
        0x00c9_fb70,
        super::convex_shape::bhk_convex_shape_copy_cinfo(e, this, cinfo)
    );
    let shape = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let wrapper = if shape == 0 {
        0
    } else {
        e.mem.u32(shape + 0x18)
    };
    e.mem.set_u32(cinfo + 8, wrapper);
    let source = transform_of(e, this);
    copy_bytes(e, cinfo + 0x10, source, 0x40);
}

// Typed from 00ccea70
/// Allocates a 0x14-byte block (`operator new`) and constructs a `bhkConvexTransformShape`
/// in it with `00cce990`. Answers the object, or 0 when the allocation fails.
pub fn fn_00ccea70(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00cc_e990, fn_00cce990(e, Ptr::new(block)))
}

// Typed from 00cceae0
/// `bhkConvexTransformShape::CopyMembers`, `(this, source, process)`: takes the Cinfo
/// (virtual slot `0xB4`) and its child's Havok object (`+8` of the wrapper at `+8`). With the
/// float at `process + 0x10` (through the x87 stack) equal to 1.0 the child is cloned
/// (virtual slot `0x48` with `process`) only when it exists and its virtual slot `0xD0`
/// (with `process`) answers false; otherwise the four floats at the Cinfo's `+0x40` are
/// multiplied by that float (`MULPS`) and the child is always cloned (a missing child reads
/// through address 0). A clone replaces the Cinfo's `+8` with its Havok object (`+8`), 0 when
/// there is no clone. Then `bhkShape::CopyMembers`.
pub fn bhk_convex_transform_shape_copy_members(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    process: u32,
) {
    let cinfo = cinfo_of(e, this);
    let wrapper = e.mem.u32(cinfo + 8);
    let child = if wrapper != 0 {
        e.mem.u32(wrapper + 8)
    } else {
        0
    };
    let scale_bits = x87_quiet_bits(e.mem.u32(process + 0x10));
    let mut clone_child = true;
    if f32::from_bits(scale_bits) == 1.0 {
        clone_child = child != 0 && !e.vcall(child, 0xd0, &args![process]).bool();
    } else {
        for offset in [0x40, 0x44, 0x48, 0x4c] {
            let lane = e.mem.u32(cinfo + offset);
            e.mem.set_u32(cinfo + offset, mulps_lane(scale_bits, lane));
        }
    }
    if clone_child {
        let clone = e.vcall(child, 0x48, &args![process]).u32();
        let replacement = if clone != 0 { e.mem.u32(clone + 8) } else { 0 };
        e.mem.set_u32(cinfo + 8, replacement);
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00cceb90
/// `bhkConvexTransformShape::LoadBinary`: calls the stream's unnamed method `00a645b0`
/// (result unused), runs `bhkConvexShape::LoadBinary`, takes the Cinfo and clears its
/// `+8`; when the stream's byte at `+0x1E5` is not 1 swaps the transform's four words at
/// `+0x40` and runs `bhkStream::Endian` on `cinfo + 0x10`.
pub fn bhk_convex_transform_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(STREAM_UNNAMED_READ, &args![stream]);
    typed_call!(
        FAMILY,
        0x00c9_fbc0,
        super::convex_shape::bhk_convex_shape_load_binary(e, this, stream)
    );
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 8, 0);
    if e.mem.u8(stream + 0x1e5) != 1 {
        swap_transform(e, cinfo);
    }
}

// Typed from 00ccec00
/// `bhkConvexTransformShape::SaveBinary`: hands the child's Havok object (0 without one) to
/// the stream's virtual slot `0x30`, takes the Cinfo, swaps its transform (see `LoadBinary`)
/// when the stream's byte at `+0x1E4` is not 1, runs `bhkConvexShape::SaveBinary`, and swaps
/// the transform back under the same condition.
pub fn bhk_convex_transform_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let child = child_object(e, this);
    e.vcall(stream, 0x30, &args![child]);
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_transform(e, cinfo);
    }
    typed_call!(
        FAMILY,
        0x00c9_fc00,
        super::convex_shape::bhk_convex_shape_save_binary(e, this, stream)
    );
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_transform(e, cinfo);
    }
}

// Typed from 00ccecc0
/// `bhkConvexTransformShape::LinkObject`: takes the Cinfo, the next linked object of the
/// stream (`00a63430`) and stores that object's Havok object (`+8`, 0 when there is none) at
/// the Cinfo's `+8`; then `bhkShape::LinkObject`.
pub fn bhk_convex_transform_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let object = if linked != 0 {
        e.mem.u32(linked + 8)
    } else {
        0
    };
    e.mem.set_u32(cinfo + 8, object);
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00cced20
/// `bhkConvexTransformShape::RegisterStreamables`: registers the child's Havok object
/// through its virtual slot `0x54` with the stream, when there is one; then
/// `NiObject::RegisterStreamables` (through `00aa0ad0`), whose `AL` it answers: the exe ends
/// on that call, and `RegisterStreamables` is `bool` in the Xbox PDB.
pub fn bhk_convex_transform_shape_register_streamables(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
) -> u8 {
    let child = child_object(e, this);
    if child != 0 {
        e.vcall(child, 0x54, &args![stream]);
    }
    e.call(REGISTER_STREAMABLES, &args![this, stream]).u8()
}

// Typed from 00cced60
/// `bhkConvexTransformShape::CanShare`: `bhkShape::CanShare`, and while that answers true
/// and the child's Havok object exists, that object's virtual slot `0xD0` with `other`
/// decides.
pub fn bhk_convex_transform_shape_can_share(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    if e.call(SHAPE_CAN_SHARE, &args![this, other]).u8() == 0 {
        return 0;
    }
    let child = child_object(e, this);
    if child == 0 {
        return 1;
    }
    e.vcall(child, 0xd0, &args![other]).u8()
}

// Typed from 00cceda0
/// `bhkConvexTransformShape::CreateClone`: in the Havok allocation scope and between the
/// clone lock and unlock (`00c876f0`, `00c87700`), makes a new 0x14-byte shape (`operator
/// new` and the constructor `00cce990`; null stays null) and calls this shape's virtual
/// slot `0xC4` with `(clone, process)`. Answers the clone.
pub fn bhk_convex_transform_shape_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let old = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let clone = fn_00ccea70(e);
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, old);
    clone
}

// Typed from 00ccee60
/// `bhkConvexTransformShape::CreateCinfo`, `(this, created)`: in the Havok allocation scope
/// stores into the byte at `created` whether the shape had no Cinfo (`+0xC` null). In that
/// case it takes 0x60 bytes from the pool at `011f6238` (no null check), moves forward to the
/// next 16-byte boundary (1 to 16 bytes, recorded in the byte before the block), writes the
/// Cinfo (`+0` and `+8` zero, `+4` the float at `010c72bc` through the x87 stack, the
/// transform at `+0x10` as the identity with a zero translation row at `+0x40`; `+0xC` is
/// left as the pool gave it), stores it at `+0xC` and, when the shape has a Havok shape,
/// fills it with `CopyCinfo` (`00ccea00`). Answers the Cinfo at `+0xC`.
#[allow(clippy::cast_possible_truncation)] // The alignment distance is at most 0x10.
pub fn bhk_convex_transform_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let old = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let raw = e.call(POOL_ALLOCATE, &args![POOL, 0x60u32]).u32();
        let adjust = 0x10 - (raw & 0xf);
        let cinfo = raw.wrapping_add(adjust);
        e.mem.set_u8(cinfo.wrapping_sub(1), adjust as u8);
        e.mem.set_u32(cinfo, 0);
        let radius = x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS));
        e.mem.set_u32(cinfo + 8, 0);
        e.mem.set_u32(cinfo + 4, radius);
        for offset in (0x10..0x50).step_by(4) {
            e.mem.set_u32(cinfo + offset, 0);
        }
        let one = 1.0f32.to_bits();
        e.mem.set_u32(cinfo + 0x10, one);
        e.mem.set_u32(cinfo + 0x24, one);
        e.mem.set_u32(cinfo + 0x38, one);
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            bhk_convex_transform_shape_copy_cinfo(e, this, cinfo);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, old);
    cinfo
}

// Typed from 00ccef50
/// `bhkConvexTransformShape::Init`: in the Havok allocation scope builds a 0x60-byte Havok
/// transform shape from the Cinfo's child (`+8`) and transform (`+0x10`) with `00d5d7a0`,
/// hands it to virtual slot `0x8C`, releases it, then calls virtual slot `0xBC` with the
/// Cinfo. When the shape now has a Havok shape whose child's Havok object exists, the
/// shape's material (`+0x10`) becomes that object's material (`+0x10`) in the low five bits.
pub fn bhk_convex_transform_shape_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let old = enter_scope(e);
    let block = allocate_havok(e, 0x60);
    let child = e.mem.u32(cinfo + 8);
    let shape = e
        .call(
            HK_TRANSFORM_CONSTRUCT,
            &args![block, child, cinfo + 0x10, 1u32],
        )
        .u32();
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    if e.mem.u32(this.addr() + 8) != 0 {
        let object = child_object(e, this);
        if object != 0 {
            let material = e.mem.u32(object + 0x10) & 0x1f;
            e.mem.set_u32(this.addr() + 0x10, material);
        }
    }
    leave_scope(e, old);
}

// Typed from 00ccf060
/// In the Havok allocation scope lowers the reference count (`+4`, `InterlockedDecrement`)
/// of the child's Havok object and runs that object's virtual slot 1 (`+4`) when it reaches
/// zero.
pub fn fn_00ccf060(e: &mut Engine, this: Ptr) {
    let old = enter_scope(e);
    let child = child_object(e, this);
    if child != 0 {
        let left = e.call(INTERLOCKED_DECREMENT, &args![child + 4]).u32();
        if left == 0 {
            e.vcall(child, 4, &args![]);
        }
    }
    leave_scope(e, old);
}

// Typed from 00ccf100
/// `bhkConvexTransformShape::Link`: when the low byte of `flag` is set raises the reference
/// count (`+4`, `InterlockedIncrement`) of the child's Havok object (when it exists),
/// otherwise releases it (`00ccf060`); then `bhkShape::Link` with the same word.
pub fn bhk_convex_transform_shape_link(e: &mut Engine, this: Ptr, flag: u32) {
    if flag & 0xff != 0 {
        let child = child_object(e, this);
        if child != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![child + 4]);
        }
    } else {
        typed_call!(FAMILY, 0x00cc_f060, fn_00ccf060(e, this));
    }
    e.call(SHAPE_LINK, &args![this, flag]);
}

// Typed from 00ccf150
/// `bhkConvexTransformShape::BuildDisplayGeometry`, `(this, parent, extra)`: in the Havok
/// allocation scope copies the 64-byte transform (the Havok shape's `+0x20`, or the default
/// at `01268370`), derives the nine-float rotation (`00624b10`) and the three-float
/// translation row (`00458620`, from the transform's `+0x30`), makes a 0xAC-byte node
/// (constructor `00a5ecb0` with 0; a failed allocation leaves the node null, which the stores
/// below then fault on) named with the text at `010c4074` (`00a5b690`, `SetName`; the name is
/// released unless it is the empty string at `0109b220`), attaches it to `parent` (virtual
/// slot `0xDC` with `(node, 1)`), stores the translation at the node's `+0x58` and the
/// rotation at its `+0x34`, and, when the child's Havok object exists, calls its virtual slot
/// `0xD4` with `(node, extra)`.
pub fn bhk_convex_transform_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
    extra: u32,
) {
    let old = enter_scope(e);
    let source = transform_of(e, this);
    e.with_stack(0x70, |e, local| {
        let matrix = local.addr();
        let rotation = matrix + 0x40;
        let translation = matrix + 0x64;
        copy_bytes(e, matrix, source, 0x40);
        e.call(MATRIX_TO_ROTATION, &args![rotation, matrix]);
        e.call(COPY_POINT, &args![translation, matrix + 0x30]);
        let block = e.call(OPERATOR_NEW, &args![0xacu32]).u32();
        let node = if block != 0 {
            e.call(NODE_CONSTRUCT, &args![block, 0u32]).u32()
        } else {
            0
        };
        let name = e.call(FIXED_STRING_CREATE, &args![NODE_NAME]).u32();
        e.with_stack(4, |e, holder| {
            e.mem.set_u32(holder.addr(), name);
            e.call(SET_NAME, &args![node, holder]);
        });
        if name != e.global::<u32>(EMPTY_FIXED_STRING) {
            e.call(INTERLOCKED_DECREMENT, &args![name.wrapping_sub(8)]);
        }
        e.vcall(parent, 0xdc, &args![node, 1u32]);
        copy_bytes(e, node + 0x58, translation, 0xc);
        copy_bytes(e, node + 0x34, rotation, 0x24);
        let child = child_object(e, this);
        if child != 0 {
            e.vcall(child, 0xd4, &args![node, extra]);
        }
    });
    leave_scope(e, old);
}

// Typed from 00ccf350
/// `bhkConvexTransformShape::GetViewerStrings`: in the Havok allocation scope runs
/// `bhkConvexShape::GetViewerStrings`, appends the viewer string of the text in the global
/// at `012686b0`, derives the rotation (`00624b10`) and translation row (`00458620`) of the
/// transform as `BuildDisplayGeometry` does, appends the viewer string of the translation
/// under the name at `010c6050` and of the rotation under the name at `010c604c`, and
/// finally calls the child's Havok object's virtual slot `0x60` with the list, when it
/// exists.
pub fn bhk_convex_transform_shape_get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let old = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_fc50,
        super::convex_shape::bhk_convex_shape_get_viewer_strings(e, this, list)
    );
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    let source = transform_of(e, this);
    e.with_stack(0x30, |e, local| {
        let rotation = local.addr();
        let translation = rotation + 0x24;
        e.call(MATRIX_TO_ROTATION, &args![rotation, source]);
        e.call(COPY_POINT, &args![translation, source + 0x30]);
        let text = e
            .call(POINT3_VIEWER_STRING, &args![translation, POSITION_NAME])
            .u32();
        add_viewer_string(e, list, text);
        let text = e
            .call(MATRIX3_VIEWER_STRING, &args![rotation, ROTATION_NAME])
            .u32();
        add_viewer_string(e, list, text);
    });
    let child = child_object(e, this);
    if child != 0 {
        e.vcall(child, 0x60, &args![list]);
    }
    leave_scope(e, old);
}

// Typed from 00cce9e0
/// `bhkConvexTransformShape::_scalar_deleting_destructor_`: runs the destructor body at
/// `00cce900`, then the sized delete (`00aa1460`, `(this, size)`) of 0x14 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn bhk_convex_transform_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(
        FAMILY,
        0x00cc_e900,
        bhk_convex_transform_shape_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00cce970
/// `bhkConvexTransformShape::GetRTTI`: takes no arguments and returns the constant
/// `012686b0`.
pub fn bhk_convex_transform_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_86b0
}
