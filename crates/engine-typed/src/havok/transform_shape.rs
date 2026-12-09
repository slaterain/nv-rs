//! `bhkTransformShape`: the destructor, equality thunk, matrix renormalize, stream endian
//! swap, allocate-and-construct, the member/cinfo copies, the binary stream functions, the
//! link object/link/release, the clone and cinfo creation, the Havok transform shape's init,
//! the display geometry and the viewer strings.
//! A `bhkTransformShape` is a `bhkShape` (0x14 bytes): its Havok shape at `+8`, its
//! construction info at `+0xC` and its material at `+0x10`. The Havok shape keeps the
//! wrapped child at `+0x14` (a `bhk` wrapper whose Havok object is at `+8`) and its 4x4
//! transform at `+0x30` (64 bytes; the translation row at `+0x60`). The construction info is
//! a 0x60-byte block: the child pointer at `+4` and the transform at `+0x10` (translation row
//! at `+0x40`).
//! Runs on the main and AI threads. The x87 multiply rounds to a float at its store; the
//! 16-byte vector moves are plain byte copies.

use super::bshavok::{add_viewer_string, copy_bytes, enter_scope, leave_scope};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_store32};
use engine_core::{args, typed_call, Engine};

/// The jump target of `00c8bf40`.
const JUMP_TARGET_00C8BF40: u32 = 0x00c8_4dc0;
/// `operator new` (`00aa13e0`, cdecl, size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The pooled allocator object at `011f6238` and its allocate method `(size)` (`00aa3e40`).
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
/// The base constructor the object constructor starts with (`00c87c30`).
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable::Kill`, and the clone lock and unlock.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkShape` methods: destructor body, `LoadBinary`, `SaveBinary`, `CopyMembers`
/// `(source, process)`, `CopyCinfo`, `Link`, `CanShare`, `LinkObject`, `GetViewerStrings`.
const SHAPE_DESTRUCT: u32 = 0x00c8_4c50;
const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
const SHAPE_LINK: u32 = 0x00c8_4e50;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c8_51c0;
/// `NiObject::RegisterStreamables` reached through `00aa0ad0`, a jump to `00a81fe0`.
const REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
/// `NiStream` methods (`this` is the stream): `00a645b0` (unnamed, no arguments, result
/// unused by `LoadBinary`) and `GetObjectFromLinkID` (`00a63430`).
const STREAM_UNNAMED_READ: u32 = 0x00a6_45b0;
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
/// `bhkStream::Endian` (`00c8c020`, cdecl, one pointer), in this batch.
const ENDIAN: u32 = 0x00c8_c020;
/// `bhkMatrix3::Renormalize` (`00c8bf50`, `ECX` the matrix), run by `LoadBinary` on streams
/// older than version 0x32.
const RENORMALIZE: u32 = 0x00c8_bf50;
/// The renormalizing helper `Renormalize` hands its stack copy of the three rows to
/// (`00cb2fc0`, `ECX` = the block), and the vector copy (`004b4db0`, `ECX` = destination,
/// one stack word: the source).
const RENORMALIZE_BLOCK: u32 = 0x00cb_2fc0;
const COPY_VECTOR: u32 = 0x004b_4db0;
/// Two unnamed cdecl helpers: `(out, matrix)` writes 36 bytes (nine floats) for the 4x4
/// matrix (`00624b10`), and `(out, source)` writes 12 bytes (three floats, `00458620`).
const MATRIX_TO_ROTATION: u32 = 0x0062_4b10;
const COPY_POINT: u32 = 0x0045_8620;
/// The Havok transform shape constructor (`00cf5990`, `ECX` = the block, two stack words:
/// the child, the address of the four transform rows) and `hkReferencedObject::
/// removeReference` (`00c905b0`).
const HK_TRANSFORM_CONSTRUCT: u32 = 0x00cf_5990;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// The construction info constructor (`0066d550`, `ECX` = the 16-byte aligned block,
/// answers it).
const CINFO_CONSTRUCT: u32 = 0x0066_d550;
/// The display node: constructor `(0)` (`00a5ecb0`, `this` is the 0xAC-byte block), the
/// fixed string maker (`00a5b690`, cdecl) and `SetName` (`00a5b950`, takes the address of the
/// fixed string). The fixed string `0109b220` holds is the empty string, which is not
/// released.
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const FIXED_STRING_CREATE: u32 = 0x00a5_b690;
const SET_NAME: u32 = 0x00a5_b950;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const NODE_NAME: u32 = 0x010c_3f4c;
/// Imports: `InterlockedIncrement` and `InterlockedDecrement` (stdcall, one argument).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` (`00a7d330`, cdecl), `NiPoint3::GetViewerString` (`00a59af0`) and
/// `NiMatrix3::GetViewerString` (`00a598f0`), the last two with `this` the value and the
/// name pushed.
const VIEWER_STRING: u32 = 0x00a7_d330;
const POINT3_VIEWER_STRING: u32 = 0x00a5_9af0;
const MATRIX3_VIEWER_STRING: u32 = 0x00a5_98f0;
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_TRANSFORM_SHAPE: u32 = 0x0106_6d44;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_TRANSFORM_SHAPE: u32 = 0x0126_81b0;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_81b4;
/// The identity transform used when there is no Havok shape (64 bytes).
const DEFAULT_TRANSFORM: u32 = 0x0126_8370;
/// The names the position and rotation viewer strings are made under.
const POSITION_NAME: u32 = 0x010c_6050;
const ROTATION_NAME: u32 = 0x010c_604c;

fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// The construction info of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// The wrapped child's Havok object: `this`, its Havok shape (`+8`), the child wrapper
/// (`+0x14`) and its Havok object (`+8`) in turn; 0 when any link is missing.
fn child_object(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return 0;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return 0;
    }
    let wrapper = e.mem.u32(shape + 0x14);
    if wrapper == 0 {
        return 0;
    }
    e.mem.u32(wrapper + 8)
}

/// The address of the 64-byte transform of `this`: the Havok shape's `+0x30`, or the
/// default at `01268370` when there is no `this` or no Havok shape.
fn transform_of(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        return DEFAULT_TRANSFORM;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        DEFAULT_TRANSFORM
    } else {
        shape + 0x30
    }
}

/// `FLD`/`FMUL`/`FSTP` of two floats through the x87 stack: both operands are quieted when
/// loaded, a NaN operand wins, otherwise the product rounded to a float.
fn x87_mul_bits(first: u32, second: u32) -> u32 {
    x87_store32(x87_mul(x87_load32(first), x87_load32(second)))
}

/// Byte-swaps the four words at `cinfo + 0x40` in place, then hands `cinfo + 0x10` to
/// `bhkStream::Endian`.
fn swap_transform(e: &mut Engine, cinfo: u32) {
    for offset in [0x40, 0x44, 0x48, 0x4c] {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
    typed_call!(super::FAMILY, 0x00c8_c020, endian(e, cinfo + 0x10));
}

/// The constructor `00c8c090` and `00c8c4d0` both have inline: the base constructor, `+0xC`
/// and `+0x10` cleared, then the `bhkShape` and `bhkTransformShape` vtables, each with its
/// live-object count raised.
fn construct(e: &mut Engine, block: u32) {
    e.call(BASE_CONSTRUCT, &args![block]);
    e.mem.set_u32(block, VTABLE_SHAPE);
    e.mem.set_u32(block + 0xc, 0);
    e.mem.set_u32(block + 0x10, 0);
    increment_count(e, COUNT_SHAPE);
    e.mem.set_u32(block, VTABLE_TRANSFORM_SHAPE);
    increment_count(e, COUNT_TRANSFORM_SHAPE);
}

// Typed from 00c8bed0
/// `bhkTransformShape::~bhkTransformShape` (Xbox PDB): sets the class vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `012681b0` and runs the
/// `bhkShape` destructor body (`00c84c50`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TRANSFORM_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_TRANSFORM_SHAPE);
    e.set_global(COUNT_TRANSFORM_SHAPE, count.wrapping_sub(1));
    e.call(SHAPE_DESTRUCT, &args![this]);
}

// Typed from 00c8bf40
/// `bhkTransformShape::IsEqual` (Xbox PDB): a 5-byte jump to `00c84dc0` (engine map:
/// `bhkShape::IsEqual`), passing on `this` and its one argument; returns the target result.
pub fn is_equal(e: &mut Engine, this: Ptr, other: Ptr) -> u8 {
    e.call(JUMP_TARGET_00C8BF40, &args![this, other]).u8()
}

// Typed from 00c8bf50
/// `bhkMatrix3::Renormalize` (Xbox PDB), `ECX` = `this` (three rows of four floats at `+0`,
/// `+0x10` and `+0x20`): copies the rows to a stack block, hands the block to the
/// renormalizing helper (`00cb2fc0`, `ECX` = the block) and copies the three rows back
/// (`004b4db0`).
pub fn matrix3_renormalize(e: &mut Engine, this: Ptr) {
    e.with_stack(0x30, |e, rows| {
        copy_bytes(e, rows.addr(), this.addr(), 0x30);
        e.call(RENORMALIZE_BLOCK, &args![rows]);
        for offset in [0, 0x10, 0x20] {
            e.call(
                COPY_VECTOR,
                &args![this.addr() + offset, rows.addr() + offset],
            );
        }
    });
}

// Typed from 00c8c020
/// `bhkStream::Endian` (Xbox PDB), cdecl: byte-swaps the twelve words at `transform` in
/// place (the first three rows of a 4x4 transform).
pub fn endian(e: &mut Engine, transform: u32) {
    for index in 0..12 {
        let word = e.mem.u32(transform + 4 * index);
        e.mem.set_u32(transform + 4 * index, word.swap_bytes());
    }
}

// Typed from 00c8c090
/// `bhkTransformShape` allocate-and-construct (unnamed in the engine map): allocates a
/// 0x14-byte block (`operator new`) and constructs a `bhkTransformShape` in it. Answers the
/// object, or 0 when the allocation fails.
pub fn allocate_and_construct(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, block);
    Ptr::new(block)
}

// Typed from 00c8c130
/// `bhkTransformShape::CopyMembers` (Xbox PDB), `(this, source, process)`: takes the cinfo
/// (virtual slot `0xB4`) and its child's Havok object (`+8` of the wrapper at `+4`). With the
/// float at `process + 0x10` (through the x87 stack) equal to 1.0 the child is cloned
/// (virtual slot `0x48` with `process`) only when it exists and its virtual slot `0xD0`
/// (with `process`) answers false; otherwise the four floats at the cinfo's `+0x40` are
/// multiplied by that float and the child is always cloned (a missing child reads through
/// address 0). A clone replaces the cinfo's `+4` with its Havok object (`+8`), 0 when there
/// is no clone. Then `bhkShape::CopyMembers`.
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    let wrapper = e.mem.u32(cinfo + 4);
    let child = if wrapper != 0 {
        e.mem.u32(wrapper + 8)
    } else {
        0
    };
    let scale_bits = engine_core::x87::x87_quiet_bits(e.mem.u32(process + 0x10));
    let mut clone_child = true;
    if f32::from_bits(scale_bits) == 1.0 {
        clone_child = child != 0 && !e.vcall(child, 0xd0, &args![process]).bool();
    } else {
        for offset in [0x40, 0x44, 0x48, 0x4c] {
            let lane = e.mem.u32(cinfo + offset);
            e.mem
                .set_u32(cinfo + offset, x87_mul_bits(lane, scale_bits));
        }
    }
    if clone_child {
        let clone = e.vcall(child, 0x48, &args![process]).u32();
        let replacement = if clone != 0 { e.mem.u32(clone + 8) } else { 0 };
        e.mem.set_u32(cinfo + 4, replacement);
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00c8c1e0
/// `bhkTransformShape::LoadBinary` (Xbox PDB): calls the stream's unnamed method `00a645b0`
/// (result unused), runs `bhkShape::LoadBinary`, takes the cinfo and clears its `+4`; when
/// the stream's byte at `+0x1E5` is not 1 swaps the transform's four words at `+0x40` and
/// runs `bhkStream::Endian` on `cinfo + 0x10`; when the stream's version (`+4`) is below
/// 0x32 runs `bhkMatrix3::Renormalize` on `cinfo + 0x10`.
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(STREAM_UNNAMED_READ, &args![stream]);
    e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
    if e.mem.u8(stream + 0x1e5) != 1 {
        swap_transform(e, cinfo);
    }
    if e.mem.u32(stream + 4) < 0x32 {
        typed_call!(
            super::FAMILY,
            0x00c8_bf50,
            matrix3_renormalize(e, Ptr::new(cinfo + 0x10))
        );
    }
}

// Typed from 00c8c260
/// `bhkTransformShape::SaveBinary` (Xbox PDB): hands the child's Havok object (0 without
/// one) to the stream's virtual slot `0x30`, takes the cinfo and clears its `+4`, swaps its
/// transform (see `LoadBinary`) when the stream's byte at `+0x1E4` is not 1, runs
/// `bhkShape::SaveBinary`, clears the cinfo's `+4` again and swaps the transform back under
/// the same condition.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let child = child_object(e, this);
    e.vcall(stream, 0x30, &args![child]);
    let cinfo = cinfo_of(e, this);
    e.mem.set_u32(cinfo + 4, 0);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_transform(e, cinfo);
    }
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
    e.mem.set_u32(cinfo + 4, 0);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_transform(e, cinfo);
    }
}

// Typed from 00c8c330
/// `bhkTransformShape::LinkObject` (Xbox PDB): takes the cinfo, the next linked object of
/// the stream (`00a63430`) and stores that object's Havok object (`+8`, 0 when there is
/// none) at the cinfo's `+4`; then `bhkShape::LinkObject`.
pub fn link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
    let object = if linked != 0 {
        e.mem.u32(linked + 8)
    } else {
        0
    };
    e.mem.set_u32(cinfo + 4, object);
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00c8c390
/// `bhkTransformShape::RegisterStreamables` (Xbox PDB; a `bool` there): registers the
/// child's Havok object through its virtual slot `0x54` with the stream, when there is one;
/// then `NiObject::RegisterStreamables` (through `00aa0ad0`), whose answer it answers (the
/// exe ends on that call and leaves its `EAX`).
pub fn register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let child = child_object(e, this);
    if child != 0 {
        e.vcall(child, 0x54, &args![stream]);
    }
    e.call(REGISTER_STREAMABLES, &args![this, stream]).u8()
}

// Typed from 00c8c3d0
/// `bhkTransformShape::CanShare` (Xbox PDB): `bhkShape::CanShare`, and while that answers
/// true and the child's Havok object exists, that object's virtual slot `0xD0` with `other`
/// decides.
pub fn can_share(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    if e.call(SHAPE_CAN_SHARE, &args![this, other]).u8() == 0 {
        return 0;
    }
    let child = child_object(e, this);
    if child == 0 {
        return 1;
    }
    e.vcall(child, 0xd0, &args![other]).u8()
}

// Typed from 00c8c410
/// `bhkTransformShape::CopyCinfo` (Xbox PDB): `bhkShape::CopyCinfo`, then the Havok shape's
/// child wrapper pointer (`+0x14`, 0 without a Havok shape) into the cinfo's `+4` and the
/// 64-byte transform (the Havok shape's `+0x30`, or the default at `01268370`) into the
/// cinfo's `+0x10`, a row at a time through the vector copy (`004b4db0`).
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    e.call(SHAPE_COPY_CINFO, &args![this, cinfo]);
    let shape = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let wrapper = if shape == 0 {
        0
    } else {
        e.mem.u32(shape + 0x14)
    };
    e.mem.set_u32(cinfo + 4, wrapper);
    let source = transform_of(e, this);
    e.with_stack(0x40, |e, rows| {
        copy_bytes(e, rows.addr(), source, 0x40);
        for offset in [0, 0x10, 0x20, 0x30] {
            e.call(
                COPY_VECTOR,
                &args![cinfo + 0x10 + offset, rows.addr() + offset],
            );
        }
    });
}

// Typed from 00c8c4d0
/// `bhkTransformShape::CreateClone` (Xbox PDB): in the Havok allocation scope and between
/// the clone lock and unlock (`00c876f0`, `00c87700`), makes a new 0x14-byte shape
/// (`operator new` and the constructor, inline; null stays null) and calls this shape's
/// virtual slot `0xC4` with `(clone, process)`. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let saved = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block != 0 {
        construct(e, block);
    }
    e.vcall(this.addr(), 0xc4, &args![block, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, saved);
    Ptr::new(block)
}

// Typed from 00c8c5b0
/// `bhkTransformShape::Init` (Xbox PDB): in the Havok allocation scope builds a 0x70-byte
/// Havok transform shape from the cinfo's child (`+4`) and a stack copy of its transform
/// rows (`+0x10` to `+0x4F`) with `00cf5990`, hands it to virtual slot `0x8C`, releases it,
/// then calls virtual slot `0xBC` with the cinfo. When the shape now has a Havok shape whose
/// child's Havok object exists, the shape's material (`+0x10`) becomes that object's
/// material (`+0x10`) in the low five bits.
pub fn init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let block = super::bshavok::havok_allocate(e, 0x70);
    let child = e.mem.u32(cinfo + 4);
    let shape = e.with_stack(0x40, |e, rows| {
        copy_bytes(e, rows.addr(), cinfo + 0x10, 0x40);
        e.call(HK_TRANSFORM_CONSTRUCT, &args![block, child, rows])
            .u32()
    });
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
    leave_scope(e, saved);
}

// Typed from 00c8c770
/// Release of the child (unnamed in the engine map): in the Havok allocation scope lowers
/// the reference count (`+4`, `InterlockedDecrement`) of the child's Havok object and runs
/// that object's virtual slot 1 (`+4`) when it reaches zero.
pub fn release_child(e: &mut Engine, this: Ptr) {
    let saved = enter_scope(e);
    let child = child_object(e, this);
    if child != 0 {
        let left = e.call(INTERLOCKED_DECREMENT, &args![child + 4]).u32();
        if left == 0 {
            e.vcall(child, 4, &args![]);
        }
    }
    leave_scope(e, saved);
}

// Typed from 00c8c810
/// `bhkTransformShape::Link` (Xbox PDB): when the low byte of `flag` is set raises the
/// reference count (`+4`, `InterlockedIncrement`) of the child's Havok object (when it
/// exists), otherwise releases it (`00c8c770`); then `bhkShape::Link` with the same word.
pub fn link(e: &mut Engine, this: Ptr, flag: u32) {
    if flag as u8 != 0 {
        let child = child_object(e, this);
        if child != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![child + 4]);
        }
    } else {
        release_child(e, this);
    }
    e.call(SHAPE_LINK, &args![this, flag]);
}

// Typed from 00c8c860
/// `bhkTransformShape::BuildDisplayGeometry` (Xbox PDB), `(this, parent, extra)`: in the
/// Havok allocation scope copies the 64-byte transform (the Havok shape's `+0x30`, or the
/// default at `01268370`), derives the nine-float rotation (`00624b10`) and the three-float
/// translation row (`00458620`, from the transform's `+0x30`), makes a 0xAC-byte node
/// (constructor `00a5ecb0` with 0; a failed allocation leaves the node null, which the
/// stores below then fault on) named with the text at `010c3f4c` (`00a5b690`, `SetName`;
/// the name is released unless it is the empty string at `0109b220`), attaches it to
/// `parent` (virtual slot `0xDC` with `(node, 1)`), stores the translation at the node's
/// `+0x58` and the rotation at its `+0x34`, and, when the child's Havok object exists, calls
/// its virtual slot `0xD4` with `(node, extra)`.
pub fn build_display_geometry(e: &mut Engine, this: Ptr, parent: u32, extra: u32) {
    let saved = enter_scope(e);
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
    leave_scope(e, saved);
}

// Typed from 00c8ca60
/// `bhkTransformShape::CreateCinfo` (Xbox PDB), `(this, created)`: in the Havok allocation
/// scope stores into the byte at `created` whether the shape had no cinfo (`+0xC` null). In
/// that case it takes 0x60 bytes from the pool at `011f6238` (no null check), moves forward
/// to the next 16-byte boundary (1 to 16 bytes, recorded in the byte before the block),
/// constructs the cinfo there (`0066d550`, `ECX` = the block, answers it), stores it at
/// `+0xC` and, when the shape has a Havok shape, fills it with `CopyCinfo` (`00c8c410`).
/// Answers the cinfo at `+0xC`.
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let saved = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), missing as u8);
    if missing {
        let raw = e.call(POOL_ALLOCATE, &args![POOL, 0x60u32]).u32();
        let adjust = 0x10 - (raw as u8 & 0xf);
        let aligned = raw.wrapping_add(adjust as u32);
        e.mem.set_u8(aligned.wrapping_sub(1), adjust);
        let cinfo = e.call(CINFO_CONSTRUCT, &args![aligned]).u32();
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            typed_call!(super::FAMILY, 0x00c8_c410, copy_cinfo(e, this, cinfo));
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, saved);
    cinfo
}

// Typed from 00c8cb20
/// `bhkTransformShape::GetViewerStrings` (Xbox PDB): in the Havok allocation scope runs
/// `bhkShape::GetViewerStrings`, appends the viewer string of the text in the global at
/// `012681b4`, derives the rotation (`00624b10`) and translation row (`00458620`) of the
/// transform as `BuildDisplayGeometry` does, appends the viewer string of the translation
/// under the name at `010c6050` and of the rotation under the name at `010c604c`, and
/// finally calls the child's Havok object's virtual slot `0x60` with the list, when it
/// exists.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    e.call(SHAPE_GET_VIEWER_STRINGS, &args![this, list]);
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
    leave_scope(e, saved);
}
