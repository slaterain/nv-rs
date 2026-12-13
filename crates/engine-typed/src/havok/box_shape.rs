//! `bhkBoxShape`: its destructor, constructor, heap constructor, member copy, binary load and
//! save, clone, cinfo creation, init, display geometry and viewer strings.
//!
//! **Threads.** Shapes are built and streamed on the thread that owns the world: `Threads::Both`
//! as the family. **Floats.** The half extents are moved through x87 loads and stores
//! ([`x87_quiet_bits`]) and scaled by single-precision multiplies; the display geometry
//! doubles them in `f64` and rounds to `f32` ([`crate::native::to_float`]).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread word (`TLS + 0x2b4`) that the allocating functions set to 0x10 around their work.
const SCOPE_WORD: u32 = 0x2b4;
/// `hkMemoryRouter` lookup (`00c85750`): its `+0x10` is the allocator whose slot `+4`
/// allocates `(bytes)`.
const MEMORY_ROUTER: u32 = 0x00c8_5750;
/// The game heap's allocator (`00aa13e0`, cdecl `(size)`).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
/// `MemoryManager` allocation (`00aa3e40`, `this` = the manager at `011f6238`, `(size)`).
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `bhkRefObject` constructor (`00c87c30`: vtable `010c5b54`, clears `+8`).
const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable::Kill`, `CloneCritLock` and `CloneCritUnlock` (Xbox PDB).
const KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkConvexShape` functions (Xbox PDB): the destructor, `CopyCinfo`, `LoadBinary`,
/// `SaveBinary` and `GetViewerStrings`.
const CONVEX_DESTRUCTOR: u32 = 0x00c9_fb00;
const CONVEX_COPY_CINFO: u32 = 0x00c9_fb70;
const CONVEX_LOAD_BINARY: u32 = 0x00c9_fbc0;
const CONVEX_SAVE_BINARY: u32 = 0x00c9_fc00;
const CONVEX_GET_VIEWER_STRINGS: u32 = 0x00c9_fc50;
/// `bhkShape::CopyMembers` (Xbox PDB, `this`, `(clone, process)`).
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
/// `hkpBoxShape::hkpBoxShape` (Xbox PDB, `this` = the 0x30-byte block, `(half extents,
/// radius)`; answers `this`).
const HK_BOX_SHAPE_CONSTRUCT: u32 = 0x00c9_ddb0;
/// `hkReferencedObject` release (`00c905b0`, `this` only).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// Unnamed (`004b4db0`, `this` = the four floats written, `(vector)`): converts the four lanes
/// of the vector at its argument.
const COPY_VECTOR: u32 = 0x004b_4db0;
/// Unnamed (`00458620`, cdecl `(out, vector)`): writes three floats at `out` from the vector
/// and answers `out`.
const VECTOR_TO_FLOATS: u32 = 0x0045_8620;
/// `NiPoint3::GetViewerString` (Xbox PDB, `00a59af0`, `this` = the three floats, `(prefix)`).
const POINT_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
/// `BSTestObjects::CreateBox` (Xbox PDB, cdecl `(three floats, 0)`): answers a geometry.
const CREATE_BOX: u32 = 0x00c5_5920;
/// Interns a string (`00a5b690`, cdecl `(text)`, answers the handle) and `_atexit`.
const INTERN_STRING: u32 = 0x00a5_b690;
const AT_EXIT: u32 = 0x00ec_658f;
/// Unnamed (`00a5b950`, `this` = the geometry, `(pointer to a string handle)`): stores the
/// handle at `+8`.
const SET_NAME: u32 = 0x00a5_b950;
/// `NiGetViewerString` and the two array helpers of the viewer-string array.
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

/// The word the class passes to `NiGetViewerString`, the text `GetViewerString` of the half
/// extents gets as its prefix, and the vector (`1267e30`) used when the Havok shape is
/// missing.
const CLASS_NAME_POINTER: u32 = 0x0126_8264;
const HALF_EXTENT_PREFIX: u32 = 0x010c_72dc;
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
/// The float at `010c72bc` (the box's radius), and the double 2.0.
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const TWO: f64 = 2.0;
/// The name of the display geometry: the text at `010c40a0` (`"bhkBoxShape"`), its interned
/// handle at `0126826c`, the one-time guard at `01268270` (bit 0) and the `_atexit` function.
const NAME_TEXT: u32 = 0x010c_40a0;
const NAME_HANDLE: u32 = 0x0126_826c;
const NAME_GUARD: u32 = 0x0126_8270;
const NAME_CLEANUP: u32 = 0x00fd_e1b0;

/// Class vtable and the three base-class vtables the inlined constructors store before it,
/// each with its object counter.
const VTABLE_CLASS: u32 = 0x0103_093c;
const COUNT_CLASS: u32 = 0x0126_825c;
const BASE_VTABLES: [(u32, u32); 3] = [
    (0x0103_0bf4, 0x0126_80f8),
    (0x0103_0b0c, 0x0126_8274),
    (0x0103_0a24, 0x0126_8250),
];

/// Sets the allocation-scope word to 0x10 and returns its address and old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

fn count_up(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// The byte swap of the four cinfo words (`+0x10..+0x1C`) that `LoadBinary` and `SaveBinary`
/// apply when the stream's flag byte is not 1.
fn swap_cinfo_words(e: &mut Engine, cinfo: u32) {
    for offset in [0x10u32, 0x14, 0x18, 0x1c] {
        let word = e.mem.u32(cinfo.wrapping_add(offset));
        e.mem.set_u32(cinfo.wrapping_add(offset), word.swap_bytes());
    }
}

/// The half extents vector of the box: `+0x20` of the Havok shape at `this + 8`, or the
/// default vector when `this` or the shape is missing.
fn half_extents(e: &mut Engine, this: u32) -> u32 {
    let shape = if this == 0 { 0 } else { e.mem.u32(this + 8) };
    if shape == 0 {
        DEFAULT_VECTOR
    } else {
        shape + 0x20
    }
}

/// Appends `text` to the viewer-string array: grown by the step at `+0xE` plus the size when
/// the 16-bit size at `+0xA` has reached the capacity at `+0x8`, then stored at the old size.
fn append_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    let capacity = u32::from(e.mem.u16(strings + 8));
    if size >= capacity {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

// Typed from 00c9fd70
/// `bhkBoxShape::~bhkBoxShape` (Xbox PDB): stores the class vtable, runs `Kill` (`00c876a0`),
/// decrements the class counter and runs the `bhkConvexShape` destructor (`00c9fb00`).
pub fn bhk_box_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    e.call(KILL, &args![this]);
    let count: u32 = e.global(COUNT_CLASS);
    e.set_global(COUNT_CLASS, count.wrapping_sub(1));
    e.call(CONVEX_DESTRUCTOR, &args![this]);
}

// Typed from 00c9fde0
/// Unnamed (the constructor, `this` only): runs the `bhkRefObject` constructor (`00c87c30`),
/// clears `+0xC` and `+0x10`, stores the vtable and counts the object for each of the three
/// base classes and then for the class itself. Answers `this`.
pub fn fn_00c9fde0(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in BASE_VTABLES {
        e.mem.set_u32(this.addr(), vtable);
        count_up(e, counter);
    }
    e.mem.set_u32(this.addr(), VTABLE_CLASS);
    count_up(e, COUNT_CLASS);
    this
}

// Typed from 00c9fe30
/// Unnamed (cdecl, no arguments): `new bhkBoxShape`, a 0x14-byte block from the game heap
/// built by `00c9fde0`; 0 when the heap answers 0.
pub fn fn_00c9fe30(e: &mut Engine) -> u32 {
    let object = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    if object == 0 {
        return 0;
    }
    typed_call!(FAMILY, 0x00c9_fde0, fn_00c9fde0(e, Ptr::new(object))).addr()
}

// Typed from 00c9fea0
/// `bhkBoxShape::CopyMembers` (Xbox PDB): takes the cinfo (virtual slot 0xB4, given a
/// scratch out-pointer), multiplies its four floats at `+0x10..+0x1C` by the float at
/// `process + 0x10` and runs `bhkShape::CopyMembers` (`00c84df0`) on `(this, clone,
/// process)`.
pub fn bhk_box_shape_copy_members(e: &mut Engine, this: Ptr, clone: u32, process: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    let scale = x87_quiet(e.mem.f32(process.addr() + 0x10));
    for offset in [0x10u32, 0x14, 0x18, 0x1c] {
        let value = x87_quiet(e.mem.f32(cinfo + offset));
        e.mem.set_f32(cinfo + offset, value * scale);
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, clone, process]);
}

// Typed from 00c9ff00
/// `bhkBoxShape::LoadBinary` (Xbox PDB): `bhkConvexShape::LoadBinary` (`00c9fbc0`), then
/// the cinfo (virtual slot 0xB4, given a scratch out-pointer): when the byte at
/// `stream + 0x1E5` is not 1 its four words at `+0x10..+0x1C` are byte swapped.
pub fn bhk_box_shape_load_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    e.call(CONVEX_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream.addr() + 0x1e5) != 1 {
        let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00c9ff50
/// `bhkBoxShape::SaveBinary` (Xbox PDB): gets the cinfo (virtual slot 0xB4), byte swaps its
/// four words at `+0x10..+0x1C` when the byte at `stream + 0x1E4` is not 1, runs
/// `bhkConvexShape::SaveBinary` (`00c9fc00`) and swaps them back under the same test.
pub fn bhk_box_shape_save_binary(e: &mut Engine, this: Ptr, stream: Ptr) {
    let cinfo = e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]).u32());
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
    e.call(CONVEX_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream.addr() + 0x1e4) != 1 {
        swap_cinfo_words(e, cinfo);
    }
}

// Typed from 00c9ffd0
/// `bhkBoxShape::CreateClone` (Xbox PDB), with the allocation scope word set to 0x10 and the
/// clone lock held (`00c876f0`, `00c87700`): builds a new object (a 0x14-byte block from the
/// game heap and `00c9fde0`; 0 when the heap answers 0) and runs virtual slot 0xC4
/// (`CopyMembers`) on `(clone, process)`. Answers the clone.
pub fn bhk_box_shape_create_clone(e: &mut Engine, this: Ptr, process: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let object = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    let clone = if object == 0 {
        0
    } else {
        typed_call!(FAMILY, 0x00c9_fde0, fn_00c9fde0(e, Ptr::new(object))).addr()
    };
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ca0090
/// `bhkBoxShape::CreateCinfo` (Xbox PDB), with the allocation scope word set to 0x10:
/// stores in the byte at `created` whether the cinfo at `+0xC` was missing; then builds it:
/// a 0x30-byte block from the memory manager (`00aa3e40`, the answer is not checked) moved
/// up to the next 16-byte boundary (the distance, 1 to 16, is stored in the byte before the
/// cinfo), with `+0` cleared, `+4` the float at `010c72bc` and the vector at `+0x10` set to
/// (1, 1, 1, 0). When the Havok shape (`+8`) exists, `bhkConvexShape::CopyCinfo`
/// (`00c9fb70`) runs and the vector at `+0x10` is converted (`004b4db0`) from the shape's
/// half extents. Answers the cinfo.
pub fn bhk_box_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let (word, saved) = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        #[allow(clippy::cast_possible_truncation)] // The exe stores the pad byte.
        let block = e
            .call(MEMORY_ALLOCATE, &args![MEMORY_MANAGER, 0x30u32])
            .u32();
        let pad = 0x10 - (block & 0xf);
        let cinfo = block.wrapping_add(pad);
        e.mem.set_u8(cinfo.wrapping_sub(1), pad as u8);
        e.mem.set_u32(cinfo, 0);
        let radius = x87_quiet_bits(e.global::<u32>(DEFAULT_RADIUS));
        e.mem.set_u32(cinfo + 4, radius);
        let one = 1.0f32.to_bits();
        for lane in 0..3u32 {
            e.mem.set_u32(cinfo + 0x10 + 4 * lane, one);
        }
        e.mem.set_u32(cinfo + 0x1c, 0);
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            e.call(CONVEX_COPY_CINFO, &args![this, cinfo]);
            let source = half_extents(e, this.addr());
            e.call(COPY_VECTOR, &args![cinfo + 0x10, source]);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00ca0190
/// `bhkBoxShape::Init` (Xbox PDB), with the allocation scope word set to 0x10: builds the
/// 0x30-byte `hkpBoxShape` (`00c9ddb0`, `(vector, radius)`; the memory-size word at `+4` is
/// set to 0x30) from the four floats at `info + 0x10` and the float at `010c72bc`, hands it
/// to virtual slot 0x8C, releases the creation reference (`00c905b0`) and runs virtual slot
/// 0xBC with the cinfo.
pub fn bhk_box_shape_init(e: &mut Engine, this: Ptr, info: Ptr) {
    let (word, saved) = enter_scope(e);
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(block + 4, 0x30);
    let radius = x87_quiet_bits(e.global::<u32>(DEFAULT_RADIUS));
    let shape = e.with_stack(0x10, |e, vector| {
        for lane in 0..4u32 {
            let value = e.mem.u32(info.addr() + 0x10 + 4 * lane);
            e.mem.set_u32(vector.addr() + 4 * lane, value);
        }
        e.call(HK_BOX_SHAPE_CONSTRUCT, &args![block, vector, radius])
            .u32()
    });
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![info]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ca02b0
/// `bhkBoxShape::BuildDisplayGeometry` (Xbox PDB), with the allocation scope word set to
/// 0x10: converts the half extents vector (the Havok shape's at `+0x20`, or the default at
/// `01267e30`; copied to the stack first) to three floats (`00458620`), doubles each (the
/// double 2.0 at `01011590`) and builds a box geometry from them (`00c55920`, `(floats,
/// 0)`). When it exists: the first time only, interns the text at `010c40a0` into the
/// handle at `0126826c` (guard bit 0 of `01268270`; `_atexit` registers `00fde1b0`), stores
/// the handle in the geometry (`00a5b950`) and runs virtual slot 0xDC of `node` with
/// `(geometry, 1)`. The second stack word (`RET 8`) is not read.
pub fn bhk_box_shape_build_display_geometry(e: &mut Engine, this: Ptr, node: Ptr, _unused_2: u32) {
    let (word, saved) = enter_scope(e);
    let source = half_extents(e, this.addr());
    let geometry = e.with_stack(0x20, |e, buffer| {
        let vector = buffer.addr() + 0x10;
        for lane in 0..4u32 {
            let value = e.mem.u32(source + 4 * lane);
            e.mem.set_u32(vector + 4 * lane, value);
        }
        e.call(VECTOR_TO_FLOATS, &args![buffer, vector]);
        for lane in 0..3u32 {
            let value = x87_quiet(e.mem.f32(buffer.addr() + 4 * lane));
            e.mem.set_f32(
                buffer.addr() + 4 * lane,
                crate::native::to_float(f64::from(value) * TWO),
            );
        }
        e.call(CREATE_BOX, &args![buffer, 0u32]).u32()
    });
    if geometry != 0 {
        let guard: u32 = e.global(NAME_GUARD);
        if guard & 1 == 0 {
            e.set_global(NAME_GUARD, guard | 1);
            let handle = e.call(INTERN_STRING, &args![NAME_TEXT]).u32();
            e.set_global(NAME_HANDLE, handle);
            e.call(AT_EXIT, &args![NAME_CLEANUP]);
        }
        e.call(SET_NAME, &args![geometry, NAME_HANDLE]);
        e.vcall(node.addr(), 0xdc, &args![geometry, 1u32]);
    }
    e.mem.set_u32(word, saved);
}

// Typed from 00ca0410
/// `bhkBoxShape::GetViewerStrings` (Xbox PDB), with the allocation scope word set to 0x10:
/// runs `bhkConvexShape::GetViewerStrings` (`00c9fc50`) on `(this, strings)`, appends the
/// string `NiGetViewerString` makes of the word at `01268264`, then converts the half
/// extents vector (the Havok shape's at `+0x20`, or the default at `01267e30`) to three
/// floats (`00458620`) and appends the string `NiPoint3::GetViewerString` (`00a59af0`)
/// makes of them with the prefix text at `010c72dc`.
pub fn bhk_box_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: Ptr) {
    let (word, saved) = enter_scope(e);
    e.call(CONVEX_GET_VIEWER_STRINGS, &args![this, strings]);
    let class_name = e.global::<u32>(CLASS_NAME_POINTER);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    append_viewer_string(e, strings.addr(), text);
    let source = half_extents(e, this.addr());
    let extents_text = e.with_stack(0x18, |e, buffer| {
        let floats = e.call(VECTOR_TO_FLOATS, &args![buffer, source]).u32();
        let copy = buffer.addr() + 0xc;
        for lane in 0..3u32 {
            let value = e.mem.u32(floats + 4 * lane);
            e.mem.set_u32(copy + 4 * lane, value);
        }
        e.call(POINT_GET_VIEWER_STRING, &args![copy, HALF_EXTENT_PREFIX])
            .u32()
    });
    append_viewer_string(e, strings.addr(), extents_text);
    e.mem.set_u32(word, saved);
}
