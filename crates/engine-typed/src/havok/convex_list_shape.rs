//! `bhkConvexListShape` (`bhkconvexlistshape.rs`): the Cinfo size, the destructor, `GetRTTI`,
//! the constructor, the three tail-call shape queries, the sized-delete destructor, the
//! object creator, the member copy, the streamable registration, the child reference raise,
//! can-share, the display geometry, the sub-material, the clone, `Init`, the child release,
//! the link, the Cinfo copy, `CreateCinfo`, the binary load, the link object, the binary save,
//! the viewer strings and `KillCinfo`.
//!
//! `bhkConvexListShape` (0x14 bytes, like `bhkShape`) keeps its Havok list shape at `+8`, its
//! construction info at `+0xC` and its material at `+0x10`. The Havok list shape holds its
//! child shapes through an embedded object at `+0x14` (its virtual slot `+4` answers the
//! child count) and a child array at `+0x44`; each child is a `bhk` wrapper whose Havok
//! object is at `+8`. The Cinfo this class makes is a 0x1C-byte block: radius at `+4`, a flag
//! byte at `+8`, a float at `+0xC` and an `hkArray` of child pointers at `+0x10` (data),
//! `+0x14` (size), `+0x18` (capacity in the low 30 bits).
//!
//! **Threads.** Shapes are built, cloned, streamed and queried on the main thread and the
//! Havok threads: [`Threads::Both`] as the family. **Floats.** x87 loads and stores go
//! through [`x87_quiet_bits`].

use engine_core::ptr::Ptr;
use engine_core::x87::x87_quiet_bits;
use engine_core::{args, typed_call, Engine, Ret};

use super::FAMILY;

/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// `operator new` (`00aa13e0`, cdecl, size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The pooled allocator object at `011f6238` and its allocate `(size)` (`00aa3e40`) and
/// release `(block)` (`00aa4060`) methods.
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_RELEASE: u32 = 0x00aa_4060;
/// `hkArrayUtil::_reserve` (`00c908c0`, cdecl `(allocator, array, capacity, element size)`)
/// and the grow-by-one helper (`00c90940`, cdecl `(allocator, array, element size)`).
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
const ARRAY_GROW_ONE: u32 = 0x00c9_0940;
/// `bhkStream::SwapHKArray` (`00cf0930`, cdecl `(cinfo, size, array)`).
const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
/// The base constructor the object constructor starts with (`00c87c30`).
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable` methods: `Kill`, the clone lock and unlock.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkShape` methods: `CopyMembers` `(source, process)`, `CanShare`, `Link`, `LinkObject`.
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
const SHAPE_CAN_SHARE: u32 = 0x00c8_4ec0;
const SHAPE_LINK: u32 = 0x00c8_4e50;
const SHAPE_LINK_OBJECT: u32 = 0x00c8_4cc0;
/// `NiObject::RegisterStreamables` reached through `00aa0ad0`, a jump to `00a81fe0`.
const REGISTER_STREAMABLES: u32 = 0x00aa_0ad0;
/// `NiStream` helpers: `00a63430` answers the next linked object, `00a63460` the number of
/// links, `00a64670` reads the link ids.
const STREAM_GET_OBJECT_FROM_LINK_ID: u32 = 0x00a6_3430;
const STREAM_GET_LINK_COUNT: u32 = 0x00a6_3460;
const STREAM_READ_LINK_IDS: u32 = 0x00a6_4670;
/// The Havok list shape's constructor (`00d5e750`, `(array, count)`), and its flag getter
/// (`00d5e0c0`, a byte at `+0x40`).
const HK_LIST_CONSTRUCT: u32 = 0x00d5_e750;
const HK_LIST_FLAG: u32 = 0x00d5_e0c0;
/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// Imports: `InterlockedIncrement` and `InterlockedDecrement` (stdcall, one argument).
const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
/// `NiGetViewerString` overloads (cdecl) and `sprintf_s` (`00406d00`).
const VIEWER_STRING: u32 = 0x00a7_d330;
const VIEWER_STRING_INT: u32 = 0x00a7_d4d0;
const FORMAT_TEXT: u32 = 0x0040_6d00;
/// The string array's grow (`0096ad30`) and store (`0096ae90`).
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The vtables of the classes the constructor passes through (RTTI-confirmed).
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_CONVEX_LIST_SHAPE: u32 = 0x010c_abdc;
/// The live-object counters of those classes, in the same order.
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
const COUNT_CONVEX_LIST_SHAPE: u32 = 0x0126_86c0;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_86c4;
/// Bits of an `hkArray`'s capacity word: the capacity, and the flag that the storage is not
/// owned.
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;

fn increment_count(e: &mut Engine, counter: u32) {
    let value = e.global::<u32>(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// The Havok list shape of `this`, or 0 when `this` or the shape is null.
fn list_object(e: &Engine, this: Ptr) -> u32 {
    if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    }
}

/// The child count: the embedded object at the Havok list shape's `+0x14`, virtual slot 1
/// (`+4`); 0 without a list shape.
fn child_count(e: &mut Engine, this: Ptr) -> u32 {
    let list = list_object(e, this);
    if list == 0 {
        0
    } else {
        e.vcall(list + 0x14, 4, &args![]).u32()
    }
}

/// The Havok object of child `index` (the child array is at the list shape's `+0x44`, each
/// entry a wrapper whose `+8` is its Havok object), or 0 when any link is missing.
fn child_object(e: &Engine, this: Ptr, index: u32) -> u32 {
    let list = list_object(e, this);
    if list == 0 {
        return 0;
    }
    let children = e.mem.u32(list + 0x44);
    let wrapper = e.mem.u32(children.wrapping_add(index.wrapping_mul(4)));
    if wrapper == 0 {
        return 0;
    }
    e.mem.u32(wrapper + 8)
}

/// The `hkArray` allocator: the memory router's allocator (`router + 0x10`).
fn array_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router + 0x10)
}

/// Frees an `hkArray`'s storage the way the code does: when the capacity word's top bit is
/// clear, the allocator's virtual slot `0x10` takes `(data, capacity * 4)`.
fn free_array_storage(e: &mut Engine, allocator: u32, data: u32, capacity_word: u32) {
    if capacity_word & NOT_OWNED == 0 {
        let bytes = (capacity_word & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
}

/// Reserves room in the Cinfo's `hkArray` for `wanted` elements of 4 bytes when its capacity
/// is smaller: the larger of twice the capacity and `wanted` (signed compares).
fn reserve_array(e: &mut Engine, allocator: u32, array: u32, wanted: u32) {
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let grow_to = if (wanted as i32) < doubled {
            doubled
        } else {
            wanted as i32
        };
        e.call(ARRAY_RESERVE, &args![allocator, array, grow_to, 4u32]);
    }
}

/// A transfer through a stream's reader or writer object: the cdecl function pointer in the
/// object's `slot` (`+8` reads, `+0xC` writes) is called as `(object, buffer, size, &size, 1)`,
/// and its result is added to the object's byte count at `+4`.
fn stream_transfer(e: &mut Engine, object: u32, slot: u32, buffer: u32, size: u32) {
    let function = e.mem.u32(object + slot);
    let done = e.with_stack(4, |e, size_word| {
        e.mem.set_u32(size_word.addr(), size);
        e.call(function, &args![object, buffer, size, size_word, 1u32])
            .u32()
    });
    let count = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, count.wrapping_add(done));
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

/// Allocates `size` bytes from the current Havok allocator (router `+0x10`, slot `+4`) and
/// stores the size in the 16-bit word at block `+4`.
#[allow(clippy::cast_possible_truncation)] // The exe stores the size's low 16 bits.
fn allocate_havok(e: &mut Engine, size: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(block + 4, size as u16);
    block
}

/// Appends `text` to the viewer-string list: grows it by its grow-by when the count (`+0xA`)
/// has reached the capacity (`+8`), then stores at the count's index.
fn add_viewer_string(e: &mut Engine, list: u32, text: u32) {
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

// Typed from 00cc7d80
/// `bhkListShape::QCinfoSize` (engine map name, taken from a vtable shared by identical
/// code): takes no arguments and answers 0x1C, the size of the construction info this class
/// builds.
pub fn fn_00cc7d80(_e: &mut Engine) -> u32 {
    0x1c
}

// Typed from 00ccf740
/// `bhkConvexListShape::~bhkConvexListShape`: sets the class vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `012686c0` and runs the
/// `bhkConvexShape` destructor body (`00c9fb00`).
pub fn bhk_convex_list_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CONVEX_LIST_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_CONVEX_LIST_SHAPE);
    e.set_global(COUNT_CONVEX_LIST_SHAPE, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c9_fb00,
        super::convex_shape::bhk_convex_shape_destructor(e, this)
    );
}

// Typed from 00ccf7c0
/// `bhkConvexListShape` constructor: the base constructor (`00c87c30`), `+0xC` and `+0x10`
/// cleared, then the vtable of each class on the way down (`bhkShape`, `bhkSphereRepShape`,
/// `bhkConvexShape`, `bhkConvexListShape`), each with its live-object count raised. Answers
/// `this`.
pub fn fn_00ccf7c0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in [
        (VTABLE_SHAPE, COUNT_SHAPE),
        (VTABLE_SPHERE_REP_SHAPE, COUNT_SPHERE_REP_SHAPE),
        (VTABLE_CONVEX_SHAPE, COUNT_CONVEX_SHAPE),
        (VTABLE_CONVEX_LIST_SHAPE, COUNT_CONVEX_LIST_SHAPE),
    ] {
        e.mem.set_u32(this.addr(), vtable);
        increment_count(e, counter);
    }
    this
}

/// `bhkConvexListShape::GetSupportingVertex` body: with a Havok list shape, a tail jump to its
/// virtual slot `0x38` with the two stack words (its result is returned); otherwise nothing.
fn get_supporting_vertex(e: &mut Engine, this: Ptr, first: u32, second: u32) -> Ret {
    let list = list_object(e, this);
    if list == 0 {
        return Ret::default();
    }
    e.vcall(list, 0x38, &args![first, second])
}

// Typed from 00ccf810
/// `bhkConvexListShape::GetSupportingVertex`: `this`, then the words, forwarded to the list.
pub fn get_supporting_vertex_entry(e: &mut Engine, words: &[u32]) -> Ret {
    get_supporting_vertex(e, Ptr::new(words[0]), words[1], words[2])
}

/// `bhkConvexListShape::ConvertVertexIdsToVertices` body: a tail jump to the Havok list shape's
/// virtual slot `0x3C` with the three stack words, when it exists.
fn convert_vertex_ids_to_vertices(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
    third: u32,
) -> Ret {
    let list = list_object(e, this);
    if list == 0 {
        return Ret::default();
    }
    e.vcall(list, 0x3c, &args![first, second, third])
}

// Typed from 00ccf830
/// `bhkConvexListShape::ConvertVertexIdsToVertices`: `this`, then the words, forwarded.
pub fn convert_vertex_ids_to_vertices_entry(e: &mut Engine, words: &[u32]) -> Ret {
    convert_vertex_ids_to_vertices(e, Ptr::new(words[0]), words[1], words[2], words[3])
}

/// `bhkConvexListShape::GetFirstVertex` body: a tail jump to the Havok list shape's virtual slot
/// `0x34` with the stack word, when it exists.
fn get_first_vertex(e: &mut Engine, this: Ptr, first: u32) -> Ret {
    let list = list_object(e, this);
    if list == 0 {
        return Ret::default();
    }
    e.vcall(list, 0x34, &args![first])
}

// Typed from 00ccf850
/// `bhkConvexListShape::GetFirstVertex`: `this` and the word, forwarded to the list.
pub fn get_first_vertex_entry(e: &mut Engine, words: &[u32]) -> Ret {
    get_first_vertex(e, Ptr::new(words[0]), words[1])
}

// Typed from 00ccf870
/// `bhkConvexListShape::_scalar_deleting_destructor_`: runs the destructor body at `00ccf740`,
/// then the sized delete (`00aa1460`, `(this, size)`) of 0x14 bytes when bit 0 of `flags` is
/// set. Answers `this`.
pub fn bhk_convex_list_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(
        FAMILY,
        0x00cc_f740,
        bhk_convex_list_shape_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00ccf890
/// Allocates a 0x14-byte block (`operator new`, `00aa13e0`) and constructs a
/// `bhkConvexListShape` in it (`00ccf7c0`); 0 when the allocation fails.
pub fn fn_00ccf890(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00cc_f7c0, fn_00ccf7c0(e, Ptr::new(block)))
}

// Typed from 00ccf900
/// `bhkConvexListShape::CopyMembers`, `(this, source, process)`: for each child pointer in
/// the Cinfo's array (virtual slot `0xB4` answers the Cinfo; size `+0x14`, data `+0x10`)
/// whose object's virtual slot `0xD0` (with `process`) answers false, replaces it with the
/// Havok object (`+8`) of the clone that object's slot `0x48` makes (0 when there is no
/// clone); then `bhkShape::CopyMembers`.
pub fn bhk_convex_list_shape_copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = e
        .with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32();
    let count = e.mem.u32(cinfo + 0x14) as i32;
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(cinfo + 0x10);
        let child = e.mem.u32(data + 4 * index as u32);
        if child != 0 {
            let object = e.mem.u32(child + 8);
            if object != 0 && !e.vcall(object, 0xd0, &args![process]).bool() {
                let clone = e.vcall(object, 0x48, &args![process]).u32();
                let replacement = if clone != 0 { e.mem.u32(clone + 8) } else { 0 };
                let data = e.mem.u32(cinfo + 0x10);
                e.mem.set_u32(data + 4 * index as u32, replacement);
            }
        }
        index += 1;
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00ccf990
/// `bhkConvexListShape::RegisterStreamables`: registers each child's Havok object through
/// its virtual slot `0x54` with the stream (children counted unsigned), then
/// `NiObject::RegisterStreamables` (through `00aa0ad0`), whose `AL` it answers.
pub fn bhk_convex_list_shape_register_streamables(e: &mut Engine, this: Ptr, stream: u32) -> u8 {
    let count = child_count(e, this);
    let mut index = 0;
    while index < count {
        let object = child_object(e, this, index);
        if object != 0 {
            e.vcall(object, 0x54, &args![stream]);
        }
        index += 1;
    }
    e.call(REGISTER_STREAMABLES, &args![this, stream]).u8()
}

// Typed from 00ccfa00
/// Raises the reference count (`+4`, `InterlockedIncrement`) of the Havok object of every
/// child, last to first.
pub fn fn_00ccfa00(e: &mut Engine, this: Ptr) {
    if list_object(e, this) == 0 {
        return;
    }
    let mut remaining = child_count(e, this);
    while remaining != 0 {
        remaining = remaining.wrapping_sub(1);
        let object = child_object(e, this, remaining);
        if object != 0 {
            e.call(INTERLOCKED_INCREMENT, &args![object + 4]);
        }
    }
}

// Typed from 00ccfa50
/// `bhkConvexListShape::CanShare`: `bhkShape::CanShare`, and while that holds, every child's
/// Havok object's virtual slot `0xD0` with `other`, the answers ANDed in a byte (children
/// counted signed).
pub fn bhk_convex_list_shape_can_share(e: &mut Engine, this: Ptr, other: u32) -> u8 {
    let mut result = e.call(SHAPE_CAN_SHARE, &args![this, other]).u8();
    if result == 0 {
        return 0;
    }
    let count = child_count(e, this) as i32;
    let mut index = 0;
    while index < count {
        let object = child_object(e, this, index as u32);
        if object != 0 {
            result &= e.vcall(object, 0xd0, &args![other]).u8();
        }
        index += 1;
        if result == 0 {
            break;
        }
    }
    result
}

// Typed from 00ccfad0
/// `bhkConvexListShape::BuildDisplayGeometry`: calls each child's Havok object's virtual
/// slot `0xD4` with the two stack words (children counted signed).
pub fn bhk_convex_list_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    let count = child_count(e, this) as i32;
    let mut index = 0;
    while index < count {
        let object = child_object(e, this, index as u32);
        if object != 0 {
            e.vcall(object, 0xd4, &args![first, second]);
        }
        index += 1;
    }
}

// Typed from 00ccfb40
/// `bhkConvexListShape::QSubMaterial`: for an index other than -1 that is not above the
/// child count and has a child object, that object's material (`+0x10`) in the low five
/// bits; otherwise this shape's own material (`+0x10`) in the low five bits.
pub fn bhk_convex_list_shape_q_sub_material(e: &mut Engine, this: Ptr, index: u32) -> u32 {
    if index != 0xffff_ffff {
        let count = child_count(e, this);
        if index <= count {
            let object = child_object(e, this, index);
            if object != 0 {
                return e.mem.u32(object + 0x10) & 0x1f;
            }
        }
    }
    e.mem.u32(this.addr() + 0x10) & 0x1f
}

// Typed from 00ccfba0
/// `bhkConvexListShape::CreateClone`: in the Havok allocation scope and between the clone
/// lock and unlock (`00c876f0`, `00c87700`), makes a new 0x14-byte shape (`operator new` and
/// the constructor `00ccf7c0`; null stays null) and calls this shape's virtual slot `0xC4`
/// with `(clone, process)`. Answers the clone.
pub fn bhk_convex_list_shape_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let old = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00cc_f7c0, fn_00ccf7c0(e, Ptr::new(block)))
    } else {
        Ptr::NULL
    };
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, old);
    clone
}

// Typed from 00ccfc60
/// `bhkConvexListShape::Init`: in the Havok allocation scope, builds a 0x50-byte Havok list
/// shape from the Cinfo's child array (`+0x10`) and size (`+0x14`) (`00d5e750`), hands it to
/// virtual slot `0x8C`, releases it, then calls virtual slot `0xBC` with the Cinfo.
pub fn bhk_convex_list_shape_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let old = enter_scope(e);
    let size = e.mem.u32(cinfo + 0x14);
    let array = e.mem.u32(cinfo + 0x10);
    let block = allocate_havok(e, 0x50);
    let shape = e.call(HK_LIST_CONSTRUCT, &args![block, array, size]).u32();
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, old);
}

// Typed from 00ccfd40
/// In the Havok allocation scope, lowers the reference count (`+4`, `InterlockedDecrement`)
/// of the Havok object of every child, last to first, and runs that object's virtual slot 1
/// (`+4`) when it reaches zero.
pub fn fn_00ccfd40(e: &mut Engine, this: Ptr) {
    let old = enter_scope(e);
    if list_object(e, this) != 0 {
        let mut remaining = child_count(e, this);
        while remaining != 0 {
            remaining = remaining.wrapping_sub(1);
            let object = child_object(e, this, remaining);
            if object != 0 {
                let left = e.call(INTERLOCKED_DECREMENT, &args![object + 4]).u32();
                if left == 0 {
                    e.vcall(object, 4, &args![]);
                }
            }
        }
    }
    leave_scope(e, old);
}

// Typed from 00ccfe20
/// `bhkConvexListShape::Link`: when the low byte of `flag` is set references every child
/// (`00ccfa00`), otherwise releases them (`00ccfd40`); then `bhkShape::Link` with the same
/// word.
pub fn bhk_convex_list_shape_link(e: &mut Engine, this: Ptr, flag: u32) {
    if flag & 0xff != 0 {
        typed_call!(FAMILY, 0x00cc_fa00, fn_00ccfa00(e, this));
    } else {
        typed_call!(FAMILY, 0x00cc_fd40, fn_00ccfd40(e, this));
    }
    e.call(SHAPE_LINK, &args![this, flag]);
}

// Typed from 00ccfe50
/// `bhkConvexListShape::CopyCinfo`: in the Havok allocation scope, `bhkConvexShape::CopyCinfo`,
/// then fills the Cinfo: the float at the Havok list shape's `+0x18` into `+0xC` (a float copy
/// through the x87 stack, 0 without a list shape), the byte from `00d5e0c0` into `+8` (0
/// without one), and the child array (`+0x10`, size `+0x14`) rebuilt: grown if its capacity is
/// smaller than the child count (the larger of twice the capacity and the count, through
/// `hkArrayUtil::_reserve`), then each child pointer copied from the list shape's array while
/// the embedded object's slots 2 and 3 (`+8`, `+0xC`) step an iteration token.
pub fn bhk_convex_list_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    let old = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_fb70,
        super::convex_shape::bhk_convex_shape_copy_cinfo(e, this, cinfo)
    );
    let list = list_object(e, this);
    let radius = if list == 0 {
        0
    } else {
        x87_quiet_bits(e.mem.u32(list + 0x18))
    };
    e.mem.set_u32(cinfo + 0xc, radius);
    let flag = if list == 0 {
        0
    } else {
        e.call(HK_LIST_FLAG, &args![list]).u8()
    };
    e.mem.set_u8(cinfo + 8, flag);
    let count = child_count(e, this);
    e.mem.set_u32(cinfo + 0x14, 0);
    let allocator = array_allocator(e);
    reserve_array(e, allocator, cinfo + 0x10, count);
    e.mem.set_u32(cinfo + 0x14, count);
    let list = list_object(e, this);
    let mut token = if list == 0 {
        0
    } else {
        e.vcall(list + 0x14, 8, &args![]).u32()
    };
    let mut index = 0;
    while index < count {
        let list = list_object(e, this);
        let child = if list == 0 {
            0
        } else {
            let children = e.mem.u32(list + 0x44);
            e.mem.u32(children.wrapping_add(4 * index))
        };
        let data = e.mem.u32(cinfo + 0x10);
        e.mem.set_u32(data.wrapping_add(4 * index), child);
        let list = list_object(e, this);
        token = if list == 0 {
            0
        } else {
            e.vcall(list + 0x14, 0xc, &args![token]).u32()
        };
        index += 1;
    }
    leave_scope(e, old);
}

// Typed from 00ccffd0
/// `bhkConvexListShape::CreateCinfo`, `(this, created)`: in the Havok allocation scope stores
/// into the byte at `created` whether the shape had no Cinfo (`+0xC` null); in that case
/// allocates a 0x1C-byte block from the pool at `011f6238` (null stays null), initialises it
/// (`+0` and `+0x10`, `+0x14` zero, `+4` the float at `010c72bc` through the x87 stack,
/// `+0x18` the not-owned empty capacity), stores it at `+0xC` and, when the shape has a
/// Havok list shape, fills it with `CopyCinfo`. Answers the Cinfo at `+0xC`.
pub fn bhk_convex_list_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let old = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let cinfo = e.call(POOL_ALLOCATE, &args![POOL, 0x1cu32]).u32();
        if cinfo != 0 {
            e.mem.set_u32(cinfo, 0);
            let radius = x87_quiet_bits(e.mem.u32(0x010c_72bc));
            e.mem.set_u32(cinfo + 4, radius);
            e.mem.set_u32(cinfo + 0x10, 0);
            e.mem.set_u32(cinfo + 0x14, 0);
            e.mem.set_u32(cinfo + 0x18, NOT_OWNED);
        }
        let has_list = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_list {
            bhk_convex_list_shape_copy_cinfo(e, this, cinfo);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, old);
    cinfo
}

// Typed from 00cd00a0
/// `bhkConvexListShape::LoadBinary`: reads the link ids (`00a64670`), loads the
/// `bhkConvexShape` part, takes the Cinfo (virtual slot `0xB4`), swaps its array
/// (`bhkStream::SwapHKArray` with the size from slot `0xA8`) when the stream's byte at
/// `+0x1E5` is not 1, reads the Cinfo's byte at `+8` and dword at `+0xC` through the reader
/// (`+0x24C`), and swaps the array again when that byte is not 1.
pub fn bhk_convex_list_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(STREAM_READ_LINK_IDS, &args![stream]);
    typed_call!(
        FAMILY,
        0x00c9_fbc0,
        super::convex_shape::bhk_convex_shape_load_binary(e, this, stream)
    );
    let cinfo = e
        .with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32();
    if e.mem.u8(stream + 0x1e5) != 1 {
        let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
        e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 0x10]);
    }
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, cinfo + 8, 1);
    let reader = e.mem.u32(stream + 0x24c);
    stream_transfer(e, reader, 8, cinfo + 0xc, 4);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
        e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 0x10]);
    }
}

// Typed from 00cd0170
/// `bhkConvexListShape::LinkObject`: in the Havok allocation scope, takes the Cinfo (slot
/// `0xB4`) and the link count of the stream (`00a63460`), frees the Cinfo's child array and
/// resets it, reserves room for the count, then for each link takes the linked object from
/// the stream and, when there is one, appends its Havok object (`+8`) to the array (growing
/// by one when full); then `bhkShape::LinkObject`.
pub fn bhk_convex_list_shape_link_object(e: &mut Engine, this: Ptr, stream: u32) {
    let old = enter_scope(e);
    let cinfo = e
        .with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32();
    let count = e.call(STREAM_GET_LINK_COUNT, &args![stream]).u32();
    let array = cinfo + 0x10;
    let allocator = array_allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    let data = e.mem.u32(array);
    free_array_storage(e, allocator, data, capacity_word);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    let allocator = array_allocator(e);
    reserve_array(e, allocator, array, count);
    let mut remaining = count;
    while remaining != 0 {
        let linked = e.call(STREAM_GET_OBJECT_FROM_LINK_ID, &args![stream]).u32();
        if linked != 0 {
            let object = e.mem.u32(linked + 8);
            let allocator = array_allocator(e);
            let capacity = e.mem.u32(array + 8) & CAPACITY_MASK;
            if e.mem.u32(array + 4) == capacity {
                e.call(ARRAY_GROW_ONE, &args![allocator, array, 4u32]);
            }
            let size = e.mem.u32(array + 4);
            let data = e.mem.u32(array);
            e.mem.set_u32(data + 4 * size, object);
            e.mem.set_u32(array + 4, size.wrapping_add(1));
        }
        remaining -= 1;
    }
    e.call(SHAPE_LINK_OBJECT, &args![this, stream]);
    leave_scope(e, old);
}

// Typed from 00cd02d0
/// `bhkConvexListShape::SaveBinary`: takes the Cinfo (slot `0xB4`) and moves its child array
/// into locals, leaving the Cinfo's array empty (not owned). When the stream's byte at
/// `+0x1E4` is not 1 it swaps the (now empty) array. Through the writer (`+0x250`) it writes
/// the array's size (4 bytes), then, for each of the Havok list shape's children (counted
/// again each time, signed), the stream's virtual slot `0x30` with the saved pointer's `+8`
/// (0 for a null pointer, advancing the index either way); then `bhkConvexShape::SaveBinary`,
/// the Cinfo's byte at `+8` (1 byte) and dword at `+0xC` (4 bytes), and finally frees the
/// saved array storage.
pub fn bhk_convex_list_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = e
        .with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32();
    let size = e.mem.u32(cinfo + 0x14);
    let array = cinfo + 0x10;
    let data = e.mem.u32(array);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
    if e.mem.u8(stream + 0x1e4) != 1 {
        let swap_size = e.vcall(this.addr(), 0xa8, &args![]).u32();
        e.call(SWAP_HK_ARRAY, &args![cinfo, swap_size, array]);
    }
    let writer = e.mem.u32(stream + 0x250);
    e.with_stack(4, |e, local| {
        e.mem.set_u32(local.addr(), size);
        stream_transfer(e, writer, 0xc, local.addr(), 4);
    });
    let mut index = 0u32;
    loop {
        let hk = e.mem.u32(this.addr() + 8);
        let total = if hk == 0 {
            0
        } else {
            e.vcall(hk + 0x14, 4, &args![]).u32()
        };
        if (index as i32) >= (total as i32) {
            break;
        }
        let item = e.mem.u32(data.wrapping_add(4 * index));
        let link = if item != 0 { e.mem.u32(item + 8) } else { 0 };
        e.vcall(stream, 0x30, &args![link]);
        index += 1;
    }
    typed_call!(
        FAMILY,
        0x00c9_fc00,
        super::convex_shape::bhk_convex_shape_save_binary(e, this, stream)
    );
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, cinfo + 8, 1);
    let writer = e.mem.u32(stream + 0x250);
    stream_transfer(e, writer, 0xc, cinfo + 0xc, 4);
    let allocator = array_allocator(e);
    free_array_storage(e, allocator, data, capacity_word);
}

// Typed from 00cd0480
/// `bhkConvexListShape::GetViewerStrings`: in the Havok allocation scope,
/// `bhkConvexShape::GetViewerStrings`, then appends the viewer string of the text in the
/// global at `012686c4` and the one for the child count under the name at `010c41b0`; then,
/// once per child (signed count), formats the index into a 0x20-byte buffer with the format
/// at `010c6040` (the formatted text is not used).
pub fn bhk_convex_list_shape_get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let old = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_fc50,
        super::convex_shape::bhk_convex_shape_get_viewer_strings(e, this, list)
    );
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    let count = child_count(e, this);
    let text = e
        .call(VIEWER_STRING_INT, &args![0x010c_41b0u32, count])
        .u32();
    add_viewer_string(e, list, text);
    let mut index = 0;
    while index < count as i32 {
        e.with_stack(0x20, |e, buffer| {
            e.call(FORMAT_TEXT, &args![buffer, 0x20u32, 0x010c_6040u32, index]);
        });
        index += 1;
    }
    leave_scope(e, old);
}

// Typed from 00cd05e0
/// `bhkConvexListShape::KillCinfo`: when the low byte of `kill` is set, in the Havok
/// allocation scope frees the Cinfo's child array storage, empties it, releases the Cinfo
/// block to the pool (`00aa4060`) and clears `+0xC`.
pub fn bhk_convex_list_shape_kill_cinfo(e: &mut Engine, this: Ptr, kill: u32) {
    let old = enter_scope(e);
    if kill & 0xff != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        if cinfo != 0 {
            let allocator = array_allocator(e);
            let capacity_word = e.mem.u32(cinfo + 0x18);
            e.mem.set_u32(cinfo + 0x14, 0);
            let data = e.mem.u32(cinfo + 0x10);
            free_array_storage(e, allocator, data, capacity_word);
            e.mem.set_u32(cinfo + 0x10, 0);
            e.mem.set_u32(cinfo + 0x18, NOT_OWNED);
            e.call(POOL_RELEASE, &args![POOL, cinfo]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    leave_scope(e, old);
}

// Typed from 00ccf7b0
/// `bhkConvexListShape::GetRTTI`: takes no arguments and returns the constant `012686c4`.
pub fn bhk_convex_list_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_86c4
}
