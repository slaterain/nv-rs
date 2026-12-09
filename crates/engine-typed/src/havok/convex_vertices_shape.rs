//! `bhkConvexVerticesShape` (`bhkconvexverticesshape.rs`): the Cinfo size, the destructor, the
//! constructor, the Cinfo scale, the object creator, the member copy, the binary load, the
//! clone, `Init`, the Cinfo copy, the array release, the viewer strings, `CreateCinfo`, the two
//! arrays' release, the binary save, the geometry destructor and constructor, the display
//! geometry, `KillCinfo`, the sized-delete destructor and `GetRTTI`.
//!
//! `bhkConvexVerticesShape` is a `bhkShape` (0x14 bytes): its Havok shape is at `+8` and its
//! construction info at `+0xC`. The Cinfo this class makes is a 0x20-byte block: radius at
//! `+4` and two `hkArray`s of 16-byte entries, the vertices at `+8` (data), `+0xC` (size),
//! `+0x10` (capacity) and the plane equations at `+0x14`, `+0x18`, `+0x1C`. In an `hkArray`
//! the capacity word holds the capacity in its low 30 bits and has its top bit set when the
//! storage is not owned (`0x80000000` is the empty array).
//!
//! **Threads.** Shapes are built, cloned, streamed and queried on the main thread and the
//! Havok threads: [`Threads::Both`] as the family. **Floats.** x87 loads and stores go through
//! [`x87_quiet_bits`]; the `MULPS` lane keeps the destination operand's NaN first, then the
//! source's; the plane-equation product is the x87 multiply of two floats rounded once to
//! `f32` ([`x87_mul`], [`x87_store32`]).

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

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
/// `hkArrayUtil::_reserve` (`00c908c0`, cdecl `(allocator, array, capacity, element size)`).
const ARRAY_RESERVE: u32 = 0x00c9_08c0;
/// `bhkStream::SwapHKArray` (`00cf0930`, cdecl `(cinfo, size, array)`), `bhkStream::LoadBinary`
/// (`00cf0f40`, cdecl `(stream, array)`) and `bhkStream::SaveBinary` (`00cf0cf0`, cdecl
/// `(stream, array)`).
const SWAP_HK_ARRAY: u32 = 0x00cf_0930;
const STREAM_LOAD_ARRAY: u32 = 0x00cf_0f40;
const STREAM_SAVE_ARRAY: u32 = 0x00cf_0cf0;
/// The base constructor the object constructor starts with (`00c87c30`).
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable` methods: `Kill`, the clone lock and unlock.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkShape::CopyMembers` `(source, process)` (`00c84df0`).
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
/// The Havok convex vertices shape: constructor `(vertices, planes, radius)` (`00d59bd0`),
/// `getOriginalVertices` `(out)` (`00d59200`) and `getPlaneEquations` (`00d58d50`), and
/// `hkGeometryUtility::createConvexGeometry` `(vertices, geometry)` (`00d5a5e0`).
const HK_VERTICES_CONSTRUCT: u32 = 0x00d5_9bd0;
const GET_ORIGINAL_VERTICES: u32 = 0x00d5_9200;
const GET_PLANE_EQUATIONS: u32 = 0x00d5_8d50;
const CREATE_CONVEX_GEOMETRY: u32 = 0x00d5_a5e0;
/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `NiGetViewerString` for a text (`00a7d330`, cdecl) and the string array's grow
/// (`0096ad30`) and store (`0096ae90`).
const VIEWER_STRING: u32 = 0x00a7_d330;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// The vtables of the classes the constructor passes through (RTTI-confirmed), and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_CONVEX_VERTICES_SHAPE: u32 = 0x010c_a924;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
const COUNT_CONVEX_VERTICES_SHAPE: u32 = 0x0126_869c;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_86a0;
/// The default radius float, and the name the display geometry is made under.
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const GEOMETRY_NAME: u32 = 0x010c_405c;
/// Bits of an `hkArray`'s capacity word: the capacity, and the flag that the storage is not
/// owned.
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const NOT_OWNED: u32 = 0x8000_0000;

fn increment_count(e: &mut Engine, counter: u32) {
    let value = e.global::<u32>(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// The construction info of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// The `hkArray` allocator: the memory router's allocator (`router + 0x10`).
fn array_allocator(e: &mut Engine) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    e.mem.u32(router + 0x10)
}

/// Gives the array an empty state: no data, no size, not owned.
fn init_empty_array(e: &mut Engine, array: u32) {
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, NOT_OWNED);
}

/// Releases an `hkArray` of 16-byte entries the way the code does: the size is cleared, the
/// allocator's virtual slot `0x10` takes `(data, capacity * 16)` when the capacity word's top
/// bit is clear, and the array becomes empty and not owned.
fn release_array(e: &mut Engine, array: u32) {
    let allocator = array_allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity_word & NOT_OWNED == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity_word & CAPACITY_MASK) << 4],
        );
    }
    e.mem.set_u32(array + 8, NOT_OWNED);
    e.mem.set_u32(array, 0);
}

/// Reserves room in the `hkArray` of 16-byte entries for `wanted` entries when its capacity
/// is smaller: the larger of twice the capacity and `wanted` (signed compares).
fn reserve_array(e: &mut Engine, array: u32, wanted: u32) {
    let allocator = array_allocator(e);
    let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) as i32;
    if capacity < wanted as i32 {
        let doubled = capacity.wrapping_add(capacity);
        let grow_to = if (wanted as i32) < doubled {
            doubled
        } else {
            wanted as i32
        };
        e.call(ARRAY_RESERVE, &args![allocator, array, grow_to, 0x10u32]);
    }
}

/// `FLD`/`FMUL`/`FSTP` of two floats through the x87 stack: both operands are quieted when
/// loaded, a NaN operand wins (the larger significand, then the positive one, when both are
/// NaN), otherwise the product rounded to a float.
fn x87_mul_bits(first: u32, second: u32) -> u32 {
    x87_store32(x87_mul(x87_load32(first), x87_load32(second)))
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

/// Copies `len` bytes.
fn copy_bytes(e: &mut Engine, to: u32, from: u32, len: u32) {
    let data = e.mem.bytes(from, len);
    e.mem.write(to, &data);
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

// Typed from 00ccbb40
/// `QCinfoSize` of the convex vertices shape (the address is shared with other classes'
/// identical code, so the name is unconfirmed): takes no arguments and answers 0x20, the
/// size of the construction info this class builds.
pub fn fn_00ccbb40(_e: &mut Engine) -> u32 {
    0x20
}

// Typed from 00ccdbc0
/// `bhkConvexVerticesShape::~bhkConvexVerticesShape`: sets the class vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `0126869c` and runs the
/// `bhkConvexShape` destructor body (`00c9fb00`).
pub fn bhk_convex_vertices_shape_destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_CONVEX_VERTICES_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_CONVEX_VERTICES_SHAPE);
    e.set_global(COUNT_CONVEX_VERTICES_SHAPE, count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c9_fb00,
        super::convex_shape::bhk_convex_shape_destructor(e, this)
    );
}

// Typed from 00ccdc40
/// `bhkConvexVerticesShape` constructor: the base constructor (`00c87c30`), `+0xC` and `+0x10`
/// cleared, then the vtable of each class on the way down (`bhkShape`, `bhkSphereRepShape`,
/// `bhkConvexShape`, `bhkConvexVerticesShape`), each with its live-object count raised.
/// Answers `this`.
pub fn fn_00ccdc40(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in [
        (VTABLE_SHAPE, COUNT_SHAPE),
        (VTABLE_SPHERE_REP_SHAPE, COUNT_SPHERE_REP_SHAPE),
        (VTABLE_CONVEX_SHAPE, COUNT_CONVEX_SHAPE),
        (VTABLE_CONVEX_VERTICES_SHAPE, COUNT_CONVEX_VERTICES_SHAPE),
    ] {
        e.mem.set_u32(this.addr(), vtable);
        increment_count(e, counter);
    }
    this
}

// Typed from 00ccdc90
/// Scales a construction info, `(cinfo, scale)`: every float of every 16-byte vertex entry
/// (array at `+8`, size at `+0xC`, signed) is multiplied by `scale` (`MULPS`, the scale being
/// the destination operand), then the fourth float (`+0xC`) of every 16-byte plane equation
/// (array at `+0x14`, size at `+0x18`, signed) is multiplied by it through the x87 stack.
/// Data pointers and sizes are read again on every iteration.
pub fn fn_00ccdc90(e: &mut Engine, this: Ptr, scale: f32) {
    let scale = scale.to_bits();
    let mut index = 0u32;
    if (e.mem.u32(this.addr() + 0xc) as i32) > 0 {
        loop {
            let entry = e.mem.u32(this.addr() + 8).wrapping_add(16 * index);
            for lane in [0, 4, 8, 12] {
                let value = e.mem.u32(entry + lane);
                e.mem.set_u32(entry + lane, mulps_lane(scale, value));
            }
            index += 1;
            if (index as i32) >= (e.mem.u32(this.addr() + 0xc) as i32) {
                break;
            }
        }
    }
    let mut index = 0u32;
    if (e.mem.u32(this.addr() + 0x18) as i32) > 0 {
        loop {
            let at = e.mem.u32(this.addr() + 0x14).wrapping_add(16 * index + 0xc);
            let value = e.mem.u32(at);
            e.mem.set_u32(at, x87_mul_bits(value, scale));
            index += 1;
            if (index as i32) >= (e.mem.u32(this.addr() + 0x18) as i32) {
                break;
            }
        }
    }
}

// Typed from 00ccdd00
/// Allocates a 0x14-byte block (`operator new`) and constructs a `bhkConvexVerticesShape` in
/// it with `00ccdc40`. Answers the object, or 0 when the allocation fails.
pub fn fn_00ccdd00(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    typed_call!(FAMILY, 0x00cc_dc40, fn_00ccdc40(e, Ptr::new(block)))
}

// Typed from 00ccdd70
/// `bhkConvexVerticesShape::CopyMembers`, `(this, source, process)`: takes the Cinfo (virtual
/// slot `0xB4`); when the float at `process + 0x10` (through the x87 stack) is not 1.0 (a NaN
/// counts as not equal) scales the Cinfo by it (`00ccdc90`); then `bhkShape::CopyMembers`.
pub fn bhk_convex_vertices_shape_copy_members(
    e: &mut Engine,
    this: Ptr,
    source: u32,
    process: u32,
) {
    let cinfo = cinfo_of(e, this);
    let scale = f32::from_bits(x87_quiet_bits(e.mem.u32(process + 0x10)));
    if scale != 1.0 {
        typed_call!(FAMILY, 0x00cc_dc90, fn_00ccdc90(e, Ptr::new(cinfo), scale));
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00ccdde0
/// `bhkConvexVerticesShape::LoadBinary`: `bhkConvexShape::LoadBinary`, takes the Cinfo, sets
/// its radius (`+4`) to the default float at `010c72bc` (through the x87 stack), swaps both
/// of its arrays (`bhkStream::SwapHKArray` with the size from virtual slot `0xA8`) when the
/// stream's byte at `+0x1E5` is not 1, then loads both arrays from the stream
/// (`bhkStream::LoadBinary`).
pub fn bhk_convex_vertices_shape_load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    typed_call!(
        FAMILY,
        0x00c9_fbc0,
        super::convex_shape::bhk_convex_shape_load_binary(e, this, stream)
    );
    let cinfo = cinfo_of(e, this);
    let radius = x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS));
    e.mem.set_u32(cinfo + 4, radius);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
        e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 8]);
        e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 0x14]);
    }
    e.call(STREAM_LOAD_ARRAY, &args![stream, cinfo + 8]);
    e.call(STREAM_LOAD_ARRAY, &args![stream, cinfo + 0x14]);
}

// Typed from 00ccde60
/// `bhkConvexVerticesShape::CreateClone`: in the Havok allocation scope and between the
/// clone lock and unlock (`00c876f0`, `00c87700`), makes a new 0x14-byte shape (`operator
/// new` and the constructor `00ccdc40`; null stays null) and calls this shape's virtual slot
/// `0xC4` with `(clone, process)`. Answers the clone.
pub fn bhk_convex_vertices_shape_create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let old = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let clone = typed_call!(FAMILY, 0x00cc_dd00, fn_00ccdd00(e));
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, old);
    clone
}

// Typed from 00ccdf20
/// `bhkConvexVerticesShape::Init`: in the Havok allocation scope builds a 0x70-byte Havok
/// convex vertices shape (`00d59bd0`) from a vertex array view made of the Cinfo's vertex
/// data (`+8`) and size (`+0xC`) with capacity 0x10, the Cinfo's plane equations (`+0x14`)
/// and the default radius float (`010c72bc`, through the x87 stack), hands it to virtual
/// slot `0x8C`, releases it, then calls virtual slot `0xBC` with the Cinfo.
pub fn bhk_convex_vertices_shape_init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let old = enter_scope(e);
    e.with_stack(0xc, |e, view| {
        let data = e.mem.u32(cinfo + 8);
        let size = e.mem.u32(cinfo + 0xc);
        e.mem.set_u32(view.addr(), data);
        e.mem.set_u32(view.addr() + 4, size);
        e.mem.set_u32(view.addr() + 8, 0x10);
        let block = allocate_havok(e, 0x70);
        let radius = x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS));
        let shape = e
            .call(
                HK_VERTICES_CONSTRUCT,
                &args![block, view, cinfo + 0x14, radius],
            )
            .u32();
        e.vcall(this.addr(), 0x8c, &args![shape]);
        e.call(REMOVE_REFERENCE, &args![shape]);
        e.vcall(this.addr(), 0xbc, &args![cinfo]);
    });
    leave_scope(e, old);
}

// Typed from 00cce010
/// `bhkConvexVerticesShape::CopyCinfo`: `bhkConvexShape::CopyCinfo`, then, when `this` and
/// its Havok shape exist, the Havok shape's original vertices go into the Cinfo's vertex
/// array (`getOriginalVertices` with `cinfo + 8`) and its plane equations
/// (`getPlaneEquations`) are copied into the Cinfo's second array: when that array's
/// capacity is smaller than the planes' count (signed) its storage is freed (virtual slot
/// `0x10` of the allocator with `(data, capacity * 16)`, when the capacity word's top bit is
/// clear) and replaced by the allocator's virtual slot `0xC` block for `count * 16` bytes
/// (the size it grants, divided by 16 with the signed rounding the compiler uses, becomes the
/// capacity word); then the size (`+0x18`) is set and the entries are copied.
pub fn bhk_convex_vertices_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    typed_call!(
        FAMILY,
        0x00c9_fb70,
        super::convex_shape::bhk_convex_shape_copy_cinfo(e, this, cinfo)
    );
    if this.is_null() {
        return;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return;
    }
    e.call(GET_ORIGINAL_VERTICES, &args![shape, cinfo + 8]);
    let planes = e.call(GET_PLANE_EQUATIONS, &args![shape]).u32();
    let allocator = array_allocator(e);
    let capacity_word = e.mem.u32(cinfo + 0x1c);
    let capacity = capacity_word & CAPACITY_MASK;
    if (capacity as i32) < (e.mem.u32(planes + 4) as i32) {
        if capacity_word & NOT_OWNED == 0 {
            let data = e.mem.u32(cinfo + 0x14);
            e.vcall(allocator, 0x10, &args![data, capacity << 4]);
        }
        let wanted = e.mem.u32(planes + 4) << 4;
        let (block, granted) = e.with_stack(4, |e, size| {
            e.mem.set_u32(size.addr(), wanted);
            let block = e.vcall(allocator, 0xc, &args![size]).u32();
            (block, e.mem.u32(size.addr()) as i32)
        });
        e.mem.set_u32(cinfo + 0x14, block);
        let capacity = (granted + ((granted >> 31) & 0xf)) >> 4;
        e.mem.set_u32(cinfo + 0x1c, capacity as u32);
    }
    let count = e.mem.u32(planes + 4);
    let target = e.mem.u32(cinfo + 0x14);
    e.mem.set_u32(cinfo + 0x18, count);
    let source = e.mem.u32(planes);
    if (count as i32) > 0 {
        copy_bytes(e, target, source, count << 4);
    }
}

// Typed from 00cce0d0
/// Releases an `hkArray` of 16-byte entries: clears its size at `+4`, frees its storage
/// through the allocator's virtual slot `0x10` with `(data, capacity * 16)` when the capacity
/// word's top bit is clear, and leaves it empty and not owned.
pub fn fn_00cce0d0(e: &mut Engine, array: Ptr) {
    release_array(e, array.addr());
}

// Typed from 00cce110
/// `bhkConvexVerticesShape::GetViewerStrings`: in the Havok allocation scope runs
/// `bhkConvexShape::GetViewerStrings` and appends the viewer string of the text in the
/// global at `012686a0`.
pub fn bhk_convex_vertices_shape_get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let old = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_fc50,
        super::convex_shape::bhk_convex_shape_get_viewer_strings(e, this, list)
    );
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    leave_scope(e, old);
}

// Typed from 00cce1c0
/// `bhkConvexVerticesShape::CreateCinfo`, `(this, created)`: in the Havok allocation scope
/// stores into the byte at `created` whether the shape had no Cinfo (`+0xC` null); in that
/// case allocates a 0x20-byte block from the pool at `011f6238` (null stays null), fills it
/// (`+0` zero, `+4` the float at `010c72bc` through the x87 stack, both arrays empty and not
/// owned), stores it at `+0xC` and, when the shape has a Havok shape, fills it with
/// `CopyCinfo` (`00cce010`; also with a null Cinfo). Answers the Cinfo at `+0xC`.
pub fn bhk_convex_vertices_shape_create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let old = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), u8::from(missing));
    if missing {
        let cinfo = e.call(POOL_ALLOCATE, &args![POOL, 0x20u32]).u32();
        if cinfo != 0 {
            e.mem.set_u32(cinfo, 0);
            let radius = x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS));
            e.mem.set_u32(cinfo + 4, radius);
            init_empty_array(e, cinfo + 8);
            init_empty_array(e, cinfo + 0x14);
        }
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if e.mem.u32(this.addr() + 8) != 0 {
            bhk_convex_vertices_shape_copy_cinfo(e, this, cinfo);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, old);
    cinfo
}

// Typed from 00cce290
/// Releases both arrays of a construction info: the plane equations (`+0x14`) first, then
/// the vertices (`+8`), each as `00cce0d0` does.
pub fn fn_00cce290(e: &mut Engine, cinfo: Ptr) {
    release_array(e, cinfo.addr() + 0x14);
    release_array(e, cinfo.addr() + 8);
}

// Typed from 00cce340
/// `bhkConvexVerticesShape::SaveBinary`: takes the Cinfo (virtual slot `0xB4`, which also
/// fills a flag saying whether it was just created) and moves both of its arrays into
/// locals, leaving the Cinfo's arrays empty and not owned. When the stream's byte at
/// `+0x1E4` is not 1 it swaps the (now empty) arrays (`bhkStream::SwapHKArray` with the size
/// from virtual slot `0xA8`); then `bhkConvexShape::SaveBinary`, both local arrays written to
/// the stream (`bhkStream::SaveBinary`) and virtual slot `0xA4` called with the flag (its
/// upper three bytes are stack leftovers in the exe; here 0). When the flag's low byte is
/// clear and the stream's byte is not 1 the empty arrays are swapped again. Finally both
/// local arrays are released (second first).
pub fn bhk_convex_vertices_shape_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.with_stack(0x20, |e, block| {
        let first = block.addr();
        let second = first + 0xc;
        let flag = first + 0x18;
        let cinfo = e.vcall(this.addr(), 0xb4, &args![flag]).u32();
        for (from, to) in [(cinfo + 8, first), (cinfo + 0x14, second)] {
            for offset in [0, 4, 8] {
                let word = e.mem.u32(from + offset);
                e.mem.set_u32(to + offset, word);
            }
            init_empty_array(e, from);
        }
        if e.mem.u8(stream + 0x1e4) != 1 {
            let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
            e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 8]);
            e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 0x14]);
        }
        typed_call!(
            FAMILY,
            0x00c9_fc00,
            super::convex_shape::bhk_convex_shape_save_binary(e, this, stream)
        );
        e.call(STREAM_SAVE_ARRAY, &args![stream, first]);
        e.call(STREAM_SAVE_ARRAY, &args![stream, second]);
        let created = e.mem.u32(flag);
        e.vcall(this.addr(), 0xa4, &args![created]);
        if e.mem.u8(flag) == 0 && e.mem.u8(stream + 0x1e4) != 1 {
            let size = e.vcall(this.addr(), 0xa8, &args![]).u32();
            e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 8]);
            e.call(SWAP_HK_ARRAY, &args![cinfo, size, cinfo + 0x14]);
        }
        release_array(e, second);
        release_array(e, first);
    });
}

// Typed from 00cce530
/// `hkGeometry::~hkGeometry`: releases the geometry's two arrays of 16-byte entries, the one
/// at `+0xC` first, then the one at `+0`, each as `00cce0d0` does.
pub fn hk_geometry_destructor(e: &mut Engine, geometry: Ptr) {
    release_array(e, geometry.addr() + 0xc);
    release_array(e, geometry.addr());
}

// Typed from 00cce5e0
/// Constructor of the geometry that `00cce530` destroys: both arrays of 16-byte entries
/// (`+0` and `+0xC`) become empty and not owned. Answers `geometry`.
pub fn fn_00cce5e0(e: &mut Engine, geometry: Ptr) -> Ptr {
    init_empty_array(e, geometry.addr());
    init_empty_array(e, geometry.addr() + 0xc);
    geometry
}

// Typed from 00cce600
/// `bhkConvexVerticesShape::BuildDisplayGeometry`, `(this, parent, extra)`: in the Havok
/// allocation scope asks the Havok shape (a null shape reads through address 0) for its
/// vertex count (virtual slot `0x2C`), reserves room for that many 16-byte entries in a
/// scratch array, has the shape fill it (virtual slot `0x30` with the array's data, answering
/// the vertices' address), copies the vertices into a second array of the same size, builds a
/// convex geometry from it (`hkGeometryUtility::createConvexGeometry`, with the array viewed
/// with capacity 0x10) and calls this shape's virtual slot `0xDC` with
/// `(parent, geometry, extra, name)` (the name is the text at `010c405c`). Then the geometry
/// and both arrays are released.
pub fn bhk_convex_vertices_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    parent: u32,
    extra: u32,
) {
    let old = enter_scope(e);
    let shape = if this.is_null() {
        0
    } else {
        e.mem.u32(this.addr() + 8)
    };
    let count = e.vcall(shape, 0x2c, &args![]).u32();
    e.with_stack(0x3c, |e, block| {
        let scratch = block.addr();
        let copy = scratch + 0xc;
        let view = scratch + 0x18;
        let geometry = scratch + 0x24;
        init_empty_array(e, scratch);
        reserve_array(e, scratch, count);
        let data = e.mem.u32(scratch);
        e.mem.set_u32(scratch + 4, count);
        let vertices = e.vcall(shape, 0x30, &args![data]).u32();
        init_empty_array(e, copy);
        reserve_array(e, copy, count);
        e.mem.set_u32(copy + 4, count);
        if (count as i32) > 0 {
            let target = e.mem.u32(copy);
            copy_bytes(e, target, vertices, count << 4);
        }
        let target = e.mem.u32(copy);
        let size = e.mem.u32(copy + 4);
        e.mem.set_u32(view, target);
        e.mem.set_u32(view + 4, size);
        e.mem.set_u32(view + 8, 0x10);
        typed_call!(FAMILY, 0x00cc_e5e0, fn_00cce5e0(e, Ptr::new(geometry)));
        e.call(CREATE_CONVEX_GEOMETRY, &args![view, geometry]);
        e.vcall(
            this.addr(),
            0xdc,
            &args![parent, geometry, extra, GEOMETRY_NAME],
        );
        typed_call!(
            FAMILY,
            0x00cc_e530,
            hk_geometry_destructor(e, Ptr::new(geometry))
        );
        release_array(e, copy);
        release_array(e, scratch);
    });
    leave_scope(e, old);
}

// Typed from 00cce860
/// `bhkConvexVerticesShape::KillCinfo`: when the low byte of `kill` is set, in the Havok
/// allocation scope releases the Cinfo's arrays (`00cce290`) and the Cinfo block to the pool
/// (`00aa4060`) if there is one, and clears `+0xC`.
pub fn bhk_convex_vertices_shape_kill_cinfo(e: &mut Engine, this: Ptr, kill: u32) {
    let old = enter_scope(e);
    if kill & 0xff != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        if cinfo != 0 {
            typed_call!(FAMILY, 0x00cc_e290, fn_00cce290(e, Ptr::new(cinfo)));
            e.call(POOL_RELEASE, &args![POOL, cinfo]);
        }
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    leave_scope(e, old);
}

// Typed from 00cd7f30
/// `bhkConvexVerticesShape::_scalar_deleting_destructor_`: runs the destructor body at
/// `00ccdbc0`, then the sized delete (`00aa1460`, `(this, size)`) of 0x14 bytes when bit 0 of
/// `flags` is set. Answers `this`.
pub fn bhk_convex_vertices_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u32,
) -> Ptr {
    const SIZED_DELETE: u32 = 0x00aa_1460;
    typed_call!(
        FAMILY,
        0x00cc_dbc0,
        bhk_convex_vertices_shape_destructor(e, this)
    );
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00ccdc30
/// `bhkConvexVerticesShape::GetRTTI`: takes no arguments and returns the constant
/// `012686a0`.
pub fn bhk_convex_vertices_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_86a0
}
