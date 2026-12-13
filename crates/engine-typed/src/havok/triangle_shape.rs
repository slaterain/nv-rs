//! `bhkTriangleShape`: the destructor, constructor, deleting destructor and RTTI, the vertex
//! scaling, the cinfo copy/create/free, the clone, the binary stream functions, the member
//! copy, the Havok triangle shape's init and the viewer strings.
//! A `bhkTriangleShape` is a `bhkConvexShape` (0x14 bytes): its Havok shape at `+8`, its
//! construction info at `+0xC`; the Havok shape keeps the radius at `+0x10` and the three
//! vertices at `+0x20`, `+0x30` and `+0x40`, the construction info the radius at `+4` and the
//! vertices at `+0x10`, `+0x20` and `+0x30`. Runs on the main and AI threads. The vertex
//! scaling is an x87 multiply per lane, rounded to a float at each store.

use super::bshavok::{add_viewer_string, copy_bytes, enter_scope, havok_allocate, leave_scope};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_load32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `operator new` (`00aa13e0`, cdecl, size).
const OPERATOR_NEW: u32 = 0x00aa_13e0;
/// The pooled allocator object at `011f6238`: allocate `(size)` (`00aa3e40`) and free
/// `(pointer)` (`00aa4060`).
const POOL: u32 = 0x011f_6238;
const POOL_ALLOCATE: u32 = 0x00aa_3e40;
const POOL_FREE: u32 = 0x00aa_4060;
/// The base constructor the object constructor starts with (`00c87c30`).
const BASE_CONSTRUCT: u32 = 0x00c8_7c30;
/// `bhkSerializable` methods: `Kill`, the clone lock and unlock.
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkConvexShape` methods: destructor body, `CopyCinfo`, `LoadBinary`, `SaveBinary`,
/// `GetViewerStrings`.
const CONVEX_SHAPE_DESTRUCT: u32 = 0x00c9_fb00;
const CONVEX_SHAPE_COPY_CINFO: u32 = 0x00c9_fb70;
const CONVEX_SHAPE_LOAD_BINARY: u32 = 0x00c9_fbc0;
const CONVEX_SHAPE_SAVE_BINARY: u32 = 0x00c9_fc00;
const CONVEX_SHAPE_GET_VIEWER_STRINGS: u32 = 0x00c9_fc50;
/// `bhkShape::CopyMembers` `(source, process)`.
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
/// The vector copy (`004b4db0`, `ECX` = destination, one stack word: the source).
const COPY_VECTOR: u32 = 0x004b_4db0;
/// `hkReferencedObject::removeReference` (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `NiGetViewerString` (`00a7d330`, cdecl).
const VIEWER_STRING: u32 = 0x00a7_d330;
/// The vtables of the classes the constructor passes through (RTTI-confirmed) and their
/// live-object counts.
const VTABLE_SHAPE: u32 = 0x0103_0bf4;
const VTABLE_SPHERE_REP_SHAPE: u32 = 0x0103_0b0c;
const VTABLE_CONVEX_SHAPE: u32 = 0x0103_0a24;
const VTABLE_TRIANGLE_SHAPE: u32 = 0x010c_a3f4;
const COUNT_SHAPE: u32 = 0x0126_80f8;
const COUNT_SPHERE_REP_SHAPE: u32 = 0x0126_8274;
const COUNT_CONVEX_SHAPE: u32 = 0x0126_8250;
const COUNT_TRIANGLE_SHAPE: u32 = 0x0126_8660;
/// The global holding the text `GetViewerStrings` starts with (read as a word).
const CLASS_TEXT: u32 = 0x0126_8664;
/// The `hkpTriangleShape` vtable.
const VTABLE_HK_TRIANGLE_SHAPE: u32 = 0x010c_749c;
/// The float the construction info starts with (`+4`), and the one `Init` first puts in the
/// Havok shape's radius (`+0x10`) before the construction info's radius replaces it.
const DEFAULT_RADIUS: u32 = 0x010c_72bc;
const HK_DEFAULT_RADIUS: u32 = 0x011b_153c;
/// The sized delete (`00aa1460`, `(this, size)`).
const SIZED_DELETE: u32 = 0x00aa_1460;

fn increment_count(e: &mut Engine, counter: u32) {
    let value: u32 = e.global(counter);
    e.set_global(counter, value.wrapping_add(1));
}

/// The construction info of `this`: virtual slot `0xB4` fills a flag byte and answers it.
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, flag| e.vcall(this.addr(), 0xb4, &args![flag]))
        .u32()
}

/// `FLD`/`FMUL`/`FSTP` of two floats through the x87 stack: both operands are quieted when
/// loaded, a NaN operand wins (the larger significand, then the positive one, when both are
/// NaN), otherwise the product rounded to a float.
fn x87_mul_bits(first: u32, second: u32) -> u32 {
    x87_store32(x87_mul(x87_load32(first), x87_load32(second)))
}

/// Byte-swaps the twelve words at `cinfo + 0x10` (the three vertices) in place.
fn swap_vertices(e: &mut Engine, cinfo: u32) {
    for offset in (0x10..0x40).step_by(4) {
        let word = e.mem.u32(cinfo + offset);
        e.mem.set_u32(cinfo + offset, word.swap_bytes());
    }
}

// Typed from 00cca8d0
/// `bhkTriangleShape::~bhkTriangleShape` (Xbox PDB): sets the class vtable, runs
/// `bhkSerializable::Kill`, decrements the live-object count at `01268660` and runs the
/// `bhkConvexShape` destructor body (`00c9fb00`).
pub fn destructor(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLE_TRIANGLE_SHAPE);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNT_TRIANGLE_SHAPE);
    e.set_global(COUNT_TRIANGLE_SHAPE, count.wrapping_sub(1));
    e.call(CONVEX_SHAPE_DESTRUCT, &args![this]);
}

// Typed from 00cca940
/// `bhkTriangleShape::GetRTTI` (Xbox PDB): takes no arguments and returns the constant
/// 0x0126_8664.
pub fn get_rtti(_e: &mut Engine) -> u32 {
    0x0126_8664
}

// Typed from 00cca950
/// `bhkTriangleShape` constructor (unnamed in the engine map), `ECX` = `this`: the base
/// constructor (`00c87c30`), `+0xC` and `+0x10` cleared, then the vtable of each class on
/// the way down (`bhkShape`, `bhkSphereRepShape`, `bhkConvexShape`, `bhkTriangleShape`),
/// each with its live-object count raised. Answers `this`.
pub fn construct(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (vtable, counter) in [
        (VTABLE_SHAPE, COUNT_SHAPE),
        (VTABLE_SPHERE_REP_SHAPE, COUNT_SPHERE_REP_SHAPE),
        (VTABLE_CONVEX_SHAPE, COUNT_CONVEX_SHAPE),
        (VTABLE_TRIANGLE_SHAPE, COUNT_TRIANGLE_SHAPE),
    ] {
        e.mem.set_u32(this.addr(), vtable);
        increment_count(e, counter);
    }
    this
}

// Typed from 00cca9a0
/// `bhkTriangleShape::_scalar_deleting_destructor_` (Xbox PDB): runs the destructor body at
/// `00cca8d0`, then the sized delete (`00aa1460`, `(this, size)`) of 0x14 bytes when bit 0
/// of `flags` is set. Answers `this`.
pub fn scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(super::FAMILY, 0x00cc_a8d0, destructor(e, this));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00cca9c0
/// Scales the construction info (unnamed in the engine map), `ECX` = the construction info,
/// one stack float `scale`: multiplies the twelve floats at `+0x10` to `+0x3F` (the three
/// vertices) by it through the x87 stack, each rounded to a float on its store.
pub fn scale_vertices(e: &mut Engine, this: Ptr, scale: f32) {
    let scale = x87_quiet_bits(scale.to_bits());
    for offset in (0x10..0x40).step_by(4) {
        let lane = e.mem.u32(this.addr() + offset);
        e.mem
            .set_u32(this.addr() + offset, x87_mul_bits(lane, scale));
    }
}

// Typed from 00ccaa30
/// `bhkTriangleShape::CopyCinfo` (Xbox PDB): `bhkConvexShape::CopyCinfo`, then, when there is
/// a Havok shape, its three vertices (`+0x20`, `+0x30`, `+0x40`) into the cinfo's `+0x10`,
/// `+0x20` and `+0x30` with the vector copy (`004b4db0`).
pub fn copy_cinfo(e: &mut Engine, this: Ptr, cinfo: u32) {
    e.call(CONVEX_SHAPE_COPY_CINFO, &args![this, cinfo]);
    if this.is_null() {
        return;
    }
    let shape = e.mem.u32(this.addr() + 8);
    if shape == 0 {
        return;
    }
    let vertices = shape.wrapping_add(0x20);
    if vertices == 0 {
        return;
    }
    for index in 0..3 {
        e.call(
            COPY_VECTOR,
            &args![cinfo + 0x10 + 0x10 * index, vertices + 0x10 * index],
        );
    }
}

// Typed from 00ccaa80
/// `bhkTriangleShape` allocate-and-construct (unnamed in the engine map): allocates a
/// 0x14-byte block (`operator new`) and constructs a `bhkTriangleShape` in it. Answers the
/// object, or 0 when the allocation fails.
pub fn allocate_and_construct(e: &mut Engine) -> Ptr {
    let block = e.call(OPERATOR_NEW, &args![0x14u32]).u32();
    if block == 0 {
        return Ptr::NULL;
    }
    construct(e, Ptr::new(block))
}

// Typed from 00ccaaf0
/// `bhkTriangleShape::CopyMembers` (Xbox PDB), `(this, source, process)`: takes the cinfo
/// (virtual slot `0xB4`); when the float at `process + 0x10` (through the x87 stack) is not
/// equal to 1.0 (a NaN is not) scales the cinfo with it (`00cca9c0`). Then
/// `bhkShape::CopyMembers`.
pub fn copy_members(e: &mut Engine, this: Ptr, source: u32, process: u32) {
    let cinfo = cinfo_of(e, this);
    let scale = x87_quiet(f32::from_bits(e.mem.u32(process + 0x10)));
    if scale != 1.0 {
        scale_vertices(e, Ptr::new(cinfo), scale);
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, source, process]);
}

// Typed from 00ccab60
/// `bhkTriangleShape::LoadBinary` (Xbox PDB): `bhkConvexShape::LoadBinary`, then, when the
/// stream's byte at `+0x1E5` is not 1, takes the cinfo and byte-swaps its twelve vertex
/// words (`+0x10` to `+0x3F`).
pub fn load_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(CONVEX_SHAPE_LOAD_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e5) != 1 {
        let cinfo = cinfo_of(e, this);
        swap_vertices(e, cinfo);
    }
}

// Typed from 00ccabf0
/// `bhkTriangleShape::SaveBinary` (Xbox PDB): takes the cinfo, byte-swaps its twelve vertex
/// words when the stream's byte at `+0x1E4` is not 1, runs `bhkConvexShape::SaveBinary` and
/// swaps them back under the same condition.
pub fn save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_vertices(e, cinfo);
    }
    e.call(CONVEX_SHAPE_SAVE_BINARY, &args![this, stream]);
    if e.mem.u8(stream + 0x1e4) != 1 {
        swap_vertices(e, cinfo);
    }
}

// Typed from 00ccacf0
/// `bhkTriangleShape::CreateClone` (Xbox PDB): in the Havok allocation scope and between the
/// clone lock and unlock (`00c876f0`, `00c87700`), makes a new 0x14-byte shape (`operator
/// new` and the constructor `00cca950`; null stays null) and calls this shape's virtual
/// slot `0xC4` with `(clone, process)`. Answers the clone.
pub fn create_clone(e: &mut Engine, this: Ptr, process: u32) -> Ptr {
    let saved = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let clone = allocate_and_construct(e);
    e.vcall(this.addr(), 0xc4, &args![clone, process]);
    e.call(CLONE_UNLOCK, &args![]);
    leave_scope(e, saved);
    clone
}

// Typed from 00ccadb0
/// `bhkTriangleShape::CreateCinfo` (Xbox PDB), `(this, created)`: in the Havok allocation
/// scope stores into the byte at `created` whether the shape had no cinfo (`+0xC` null). In
/// that case it takes 0x40 bytes from the pool at `011f6238` and, when that succeeds, writes
/// the cinfo (`+0` zero, `+4` the float at `010c72bc` through the x87 stack, the twelve
/// vertex words at `+0x10` to `+0x3F` zero; `+8` and `+0xC` are left as the pool gave
/// them), stores it (or 0) at `+0xC` and, when the shape has a Havok shape, fills it with
/// `CopyCinfo` (`00ccaa30`). Answers the cinfo at `+0xC`.
pub fn create_cinfo(e: &mut Engine, this: Ptr, created: Ptr) -> u32 {
    let saved = enter_scope(e);
    let missing = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created.addr(), missing as u8);
    if missing {
        let cinfo = e.call(POOL_ALLOCATE, &args![POOL, 0x40u32]).u32();
        if cinfo != 0 {
            e.mem.set_u32(cinfo, 0);
            let radius = x87_quiet_bits(e.mem.u32(DEFAULT_RADIUS));
            e.mem.set_u32(cinfo + 4, radius);
            for offset in (0x10..0x40).step_by(4) {
                e.mem.set_u32(cinfo + offset, 0);
            }
        }
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            copy_cinfo(e, this, cinfo);
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    leave_scope(e, saved);
    cinfo
}

// Typed from 00ccae90
/// Frees the cinfo (unnamed in the engine map), `(this, flag)` with only the low byte of
/// `flag` used: in the Havok allocation scope, when that byte is not 0 gives the cinfo at
/// `+0xC` back to the pool at `011f6238` (`00aa4060`) and clears `+0xC`.
pub fn free_cinfo(e: &mut Engine, this: Ptr, flag: u32) {
    let saved = enter_scope(e);
    if flag & 0xff != 0 {
        let cinfo = e.mem.u32(this.addr() + 0xc);
        e.call(POOL_FREE, &args![POOL, cinfo]);
        e.mem.set_u32(this.addr() + 0xc, 0);
    }
    leave_scope(e, saved);
}

// Typed from 00ccaee0
/// `bhkTriangleShape::Init` (Xbox PDB): in the Havok allocation scope allocates the 0x60-byte
/// `hkpTriangleShape` (vtable `010c749c`) and builds it in place from the cinfo: size word
/// at `+4`, the float at `011b153c` (through the x87 stack) at `+0x10` and then the cinfo's
/// radius (`+4`, likewise) over it, the three vertices from the cinfo's `+0x10` to `+0x3F`
/// at `+0x20`, the words `+0x14` and `+0x16`/`+0x17` cleared and set to 6, `+6` to 1, `+8` to
/// 0, `+0xC` to 3, and 16 zero bytes at `+0x50`. Hands it to virtual slot `0x8C`, releases it
/// (`00c905b0`) and calls virtual slot `0xBC` with the cinfo.
pub fn init(e: &mut Engine, this: Ptr, cinfo: u32) {
    let saved = enter_scope(e);
    let shape = havok_allocate(e, 0x60);
    let default_radius = x87_quiet_bits(e.mem.u32(HK_DEFAULT_RADIUS));
    e.mem.set_u32(shape + 0x10, default_radius);
    copy_bytes(e, shape + 0x20, cinfo + 0x10, 0x30);
    e.mem.set_u16(shape + 0x14, 0);
    e.mem.set_u8(shape + 0x17, 0);
    e.mem.set_u16(shape + 6, 1);
    e.mem.set_u32(shape + 8, 0);
    e.mem.set_u32(shape + 0xc, 3);
    e.mem.set_u32(shape, VTABLE_HK_TRIANGLE_SHAPE);
    e.mem.set_u8(shape + 0x16, 6);
    e.mem.write(shape + 0x50, &[0; 16]);
    let radius = x87_quiet_bits(e.mem.u32(cinfo + 4));
    e.mem.set_u32(shape + 0x10, radius);
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
    leave_scope(e, saved);
}

// Typed from 00ccb080
/// `bhkTriangleShape::GetViewerStrings` (Xbox PDB): in the Havok allocation scope runs
/// `bhkConvexShape::GetViewerStrings` and appends the viewer string of the text in the
/// global at `01268664`.
pub fn get_viewer_strings(e: &mut Engine, this: Ptr, list: u32) {
    let saved = enter_scope(e);
    e.call(CONVEX_SHAPE_GET_VIEWER_STRINGS, &args![this, list]);
    let class_text = e.global::<u32>(CLASS_TEXT);
    let text = e.call(VIEWER_STRING, &args![class_text]).u32();
    add_viewer_string(e, list, text);
    leave_scope(e, saved);
}
