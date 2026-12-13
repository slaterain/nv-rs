//! `bhkBvTreeShape`: its destructor, Cinfo copy, member copy, binary load and save, link
//! object, register streamables, display geometry build and destroy, can-share, the wrapped
//! shape release, link and viewer strings.
//!
//! **Threads.** Shapes are built and streamed on the thread that owns the world: `Threads::Both`
//! as the family. **Floats.** None of these do float arithmetic; words are moved as words.

use engine_core::ptr::Ptr;
use engine_core::{args, layout, typed_call, Engine};

use super::FAMILY;

/// `bhkSerializable::Kill` (`00c876a0`).
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
/// `bhkShape` base functions: destructor body, `LinkObject`, `LoadBinary`, `SaveBinary`,
/// `CopyMembers`, `CopyCinfo`, `Link`, `CanShare` and `GetViewerStrings`.
const SHAPE_DESTRUCT: u32 = 0x00c8_4c50;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
const SHAPE_LOAD_BINARY: u32 = 0x00c8_4d00;
const SHAPE_SAVE_BINARY: u32 = 0x00c8_4d50;
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const SHAPE_COPY_CINFO: u32 = 0x00c8_4e20;
const SHAPE_LINK: u32 = 0x00c8_4e50;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
const SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c8_51c0;
/// The base `RegisterStreamables` the unit ends in (`00aa0ad0`).
const BASE_REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
/// `NiStream` read at the start of `LoadBinary` (`00a645b0`) and the stream's link-object
/// lookup (`00a63430`).
const STREAM_READ: u32 = 0x00a6_45b0;
const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;
/// `NiGetViewerString` and the string array's resize and store.
const GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRING_ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;
/// `kernel32` `InterlockedIncrement` / `InterlockedDecrement` import slots.
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// The vtable of `bhkBvTreeShape`, the object counter the destructor lowers and its RTTI
/// (whose first word is the class name).
const BV_TREE_SHAPE_VTABLE: u32 = 0x0104_dbac;
const BV_TREE_SHAPE_COUNT: u32 = 0x0126_82cc;
const BV_TREE_SHAPE_RTTI: u32 = 0x0126_82d0;
/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;

layout! {
    /// `bhkBvTreeShape` (Xbox PDB, 0x14 bytes): a `bhkShape`.
    pub struct BhkBvTreeShape: 0x14 {
        /// `phkObject` (Xbox PDB): the Havok bounding-volume tree.
        0x08 phkObject: Ptr,
        /// `pInfo` (Xbox PDB): the Cinfo, as `CreateCinfo` (virtual `+0xb4`) answers it.
        0x0C pInfo: Ptr,
        /// `eMaterial` (Xbox PDB).
        0x10 eMaterial: u32,
    }

    /// `hkBvTreeShapeCinfo` (Xbox PDB, 8 bytes).
    pub struct HkBvTreeShapeCinfo: 0x08 {
        /// `m_userData` (Xbox PDB).
        0x00 m_userData: u32,
        /// `m_shapeCollection` (Xbox PDB): the Havok shape collection.
        0x04 m_shapeCollection: Ptr,
    }
}

/// Sets the per-thread word `TLS + 0x2b4` to 0x10, answering the thread block and the old
/// value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let thread = e.tls();
    let saved = e.mem.u32(thread + SCOPE_WORD);
    e.mem.set_u32(thread + SCOPE_WORD, 0x10);
    (thread, saved)
}

fn leave_scope(e: &mut Engine, scope: (u32, u32)) {
    e.mem.set_u32(scope.0 + SCOPE_WORD, scope.1);
}

/// The container the tree's Havok object answers (virtual `+0x10`), or 0 when `this` or its
/// Havok object is null.
fn container_of(e: &mut Engine, this: u32) -> u32 {
    if this == 0 {
        return 0;
    }
    let tree = e.mem.u32(this + 8);
    if tree == 0 {
        return 0;
    }
    e.vcall(tree, 0x10, &args![]).u32()
}

/// The `bhkShape` that wraps the tree's shape collection: the collection is the container
/// minus 0x10 and the wrapper is its `+8`. Answers 0 when any link of the chain is null.
fn wrapped_shape(e: &mut Engine, this: u32) -> u32 {
    let container = container_of(e, this);
    if container == 0 {
        return 0;
    }
    let collection = container.wrapping_sub(0x10);
    if collection == 0 {
        return 0;
    }
    e.mem.u32(collection + 8)
}

/// Stores the string pointer `text` in the string array: grows the array by its grow-by
/// (`0096ad30`) when the size (`+0xa`) has reached the capacity (`+8`), then stores through
/// `0096ae90` (array, index = the old size, address of the pointer).
fn store_text(e: &mut Engine, array: u32, text: u32) {
    let size = u32::from(e.mem.u16(array + 0xa));
    if size >= u32::from(e.mem.u16(array + 8)) {
        let grow_by = u32::from(e.mem.u16(array + 0xe));
        e.call(STRING_ARRAY_SET_SIZE, &args![array, grow_by + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRING_ARRAY_SET_AT, &args![array, size, slot]);
    });
}

/// Calls `CreateCinfo` (virtual `+0xb4`, with the address of a scratch bool) and answers the
/// Cinfo.
fn create_cinfo(e: &mut Engine, this: u32) -> Ptr<HkBvTreeShapeCinfo> {
    let cinfo = e.with_stack(4, |e, created| e.vcall(this, 0xb4, &args![created]).u32());
    Ptr::new(cinfo)
}

// Typed from 00ca4da0
/// `bhkBvTreeShape::~bhkBvTreeShape` (Xbox PDB): sets the vtable, runs `Kill` (`00c876a0`),
/// lowers the object counter (`012682cc`) and runs the `bhkShape` destructor body
/// (`00c84c50`).
pub fn bhk_bv_tree_shape_destructor(e: &mut Engine, this: Ptr<BhkBvTreeShape>) {
    e.mem.set_u32(this.addr(), BV_TREE_SHAPE_VTABLE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.mem.u32(BV_TREE_SHAPE_COUNT);
    e.mem.set_u32(BV_TREE_SHAPE_COUNT, count.wrapping_sub(1));
    e.call(SHAPE_DESTRUCT, &args![this]);
}

// Typed from 00ca4e10
/// `bhkBvTreeShape::CopyCinfo` (engine map name), `(cinfo)`: the base `bhkShape::CopyCinfo`
/// (`00c84e20`), then the Cinfo's shape collection (`+4`) is the tree's container minus
/// 0x10, or 0 when the object or its Havok object is null or the container is null.
pub fn bhk_bv_tree_shape_copy_cinfo(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    cinfo: Ptr<HkBvTreeShapeCinfo>,
) {
    e.call(SHAPE_COPY_CINFO, &args![this, cinfo]);
    let container = container_of(e, this.addr());
    let collection = if container != 0 {
        container.wrapping_sub(0x10)
    } else {
        0
    };
    e.set(
        cinfo,
        HkBvTreeShapeCinfo::m_shapeCollection,
        Ptr::new(collection),
    );
}

// Typed from 00ca4e50
/// `bhkBvTreeShape::CopyMembers` (engine map name), `(clone, process)`: takes the Cinfo
/// (`CreateCinfo`, virtual `+0xb4`); if its shape collection is set and wraps a shape (`+8`)
/// that answers false to `CanShare(process)` (virtual `+0xd0`), the Cinfo's collection
/// becomes the Havok object (`+8`) of that shape's clone (virtual `+0x48`, 0 when the clone
/// is null). Then the base `bhkShape::CopyMembers` (`00c84df0`) with `(this, clone,
/// process)`.
pub fn bhk_bv_tree_shape_copy_members(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    clone: Ptr,
    process: Ptr,
) {
    let cinfo = create_cinfo(e, this.addr());
    let collection = e.get(cinfo, HkBvTreeShapeCinfo::m_shapeCollection).addr();
    if collection != 0 {
        let wrapped = e.mem.u32(collection + 8);
        if wrapped != 0 && !e.vcall(wrapped, 0xd0, &args![process]).bool() {
            let copy = e.vcall(wrapped, 0x48, &args![process]).u32();
            let havok = if copy != 0 { e.mem.u32(copy + 8) } else { 0 };
            e.set(
                cinfo,
                HkBvTreeShapeCinfo::m_shapeCollection,
                Ptr::new(havok),
            );
        }
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, clone, process]);
}

// Typed from 00ca4ec0
/// `bhkBvTreeShape::LoadBinary` (engine map name): reads from the stream (`00a645b0`), runs
/// `bhkShape::LoadBinary` (`00c84d00`), then clears the Cinfo's shape collection.
pub fn bhk_bv_tree_shape_load_binary(e: &mut Engine, this: Ptr<BhkBvTreeShape>, stream: Ptr) {
    e.call(STREAM_READ, &args![stream]);
    e.call(SHAPE_LOAD_BINARY, &args![this, stream]);
    let cinfo = create_cinfo(e, this.addr());
    e.set(cinfo, HkBvTreeShapeCinfo::m_shapeCollection, Ptr::new(0));
}

// Typed from 00ca4f00
/// `bhkBvTreeShape::LinkObject` (engine map name): takes the Cinfo, stores into its shape
/// collection the Havok object (`+8`) of the next linked object the stream hands out
/// (`00a63430`, when not null), then runs `bhkShape::LinkObject` (`00c84cc0`).
pub fn bhk_bv_tree_shape_link_object(e: &mut Engine, this: Ptr<BhkBvTreeShape>, stream: Ptr) {
    let cinfo = create_cinfo(e, this.addr());
    let linked = e.call(STREAM_GET_LINK_OBJECT, &args![stream]).u32();
    if linked != 0 {
        let havok = e.mem.u32(linked + 8);
        e.set(
            cinfo,
            HkBvTreeShapeCinfo::m_shapeCollection,
            Ptr::new(havok),
        );
    }
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
}

// Typed from 00ca4f40
/// `bhkBvTreeShape::RegisterStreamables` (engine map name; a `bool` in the Xbox PDB):
/// registers the wrapped shape (virtual `+0x54` on it) when there is one, then the base
/// registration (`00aa0ad0`), whose answer it answers (the exe ends on that call and leaves
/// its `EAX`).
pub fn bhk_bv_tree_shape_register_streamables(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    stream: Ptr,
) -> u8 {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0x54, &args![stream]);
    }
    e.call(BASE_REGISTER_STREAMABLES, &args![this, stream]).u8()
}

// Typed from 00ca4f80
/// `bhkBvTreeShape::SaveBinary` (engine map name): calls the stream's virtual `+0x30` with
/// the wrapped shape (0 when there is none), then `bhkShape::SaveBinary` (`00c84d50`).
pub fn bhk_bv_tree_shape_save_binary(e: &mut Engine, this: Ptr<BhkBvTreeShape>, stream: Ptr) {
    let wrapped = wrapped_shape(e, this.addr());
    e.vcall(stream.addr(), 0x30, &args![wrapped]);
    e.call(SHAPE_SAVE_BINARY, &args![this, stream]);
}

// Typed from 00ca4fd0
/// `bhkBvTreeShape::BuildDisplayGeometry` (engine map name), two words: forwards both to the
/// wrapped shape's virtual `+0xd4` when there is one (a tail jump), else does nothing.
pub fn bhk_bv_tree_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    first: u32,
    second: u32,
) {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0xd4, &args![first, second]);
    }
}

// Typed from 00ca5010
/// `bhkBvTreeShape::DestroyDisplayGeometry` (engine map name): the wrapped shape's virtual
/// `+0xd8` when there is one (a tail jump).
pub fn bhk_bv_tree_shape_destroy_display_geometry(e: &mut Engine, this: Ptr<BhkBvTreeShape>) {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0xd8, &args![]);
    }
}

// Typed from 00ca5040
/// `bhkBvTreeShape::CanShare` (engine map name), `(other)`: the wrapped shape's virtual
/// `+0xd0` with `other` when there is one (a tail jump, its answer returned), else the base
/// `bhkShape::CanShare` (`00c84ec0`).
pub fn bhk_bv_tree_shape_can_share(e: &mut Engine, this: Ptr<BhkBvTreeShape>, other: Ptr) -> u8 {
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        return e.vcall(wrapped, 0xd0, &args![other]).u8();
    }
    e.call(SHAPE_CAN_SHARE, &args![this, other]).u8()
}

// Typed from 00ca5080
/// Releases the wrapped shape (unconfirmed name; `Link` calls it): inside the
/// `TLS + 0x2b4 = 0x10` scope, `InterlockedDecrement` of the wrapped shape's reference count
/// (`+4`) and, when that reaches 0, its virtual `+4` (`DeleteThis`).
pub fn fn_00ca5080(e: &mut Engine, this: Ptr<BhkBvTreeShape>) {
    let scope = enter_scope(e);
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 && e.call(INTERLOCKED_DECREMENT, &args![wrapped + 4]).u32() == 0 {
        e.vcall(wrapped, 4, &args![]);
    }
    leave_scope(e, scope);
}

// Typed from 00ca5130
/// `bhkBvTreeShape::Link` (Xbox PDB `Link`, virtual `+0x90`), one word of which the low byte
/// is tested: when set, the wrapped shape (if there is one) gets `InterlockedIncrement` on
/// its reference count (`+4`); when clear, `00ca5080` releases it. Then the base
/// `bhkShape::Link` (`00c84e50`) with the same word.
pub fn bhk_bv_tree_shape_link(e: &mut Engine, this: Ptr<BhkBvTreeShape>, link: u32) {
    if link & 0xff != 0 {
        let wrapped = wrapped_shape(e, this.addr());
        if wrapped != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![wrapped + 4]);
        }
    } else {
        typed_call!(FAMILY, 0x00ca_5080, fn_00ca5080(e, this));
    }
    e.call(SHAPE_LINK, &args![this, link]);
}

// Typed from 00ca5190
/// `bhkBvTreeShape::GetViewerStrings` (Xbox PDB): inside the `TLS + 0x2b4 = 0x10` scope,
/// the base strings (`00c851c0`), the class name (`NiGetViewerString` of the first word of
/// the RTTI at `012682d0`) stored in the string array, then the wrapped shape's virtual
/// `+0x60` with the array when there is one.
pub fn bhk_bv_tree_shape_get_viewer_strings(
    e: &mut Engine,
    this: Ptr<BhkBvTreeShape>,
    strings: Ptr,
) {
    let scope = enter_scope(e);
    e.call(SHAPE_GET_VIEWER_STRINGS, &args![this, strings]);
    let name = e.mem.u32(BV_TREE_SHAPE_RTTI);
    let text = e.call(GET_VIEWER_STRING, &args![name]).u32();
    store_text(e, strings.addr(), text);
    let wrapped = wrapped_shape(e, this.addr());
    if wrapped != 0 {
        e.vcall(wrapped, 0x60, &args![strings]);
    }
    leave_scope(e, scope);
}
