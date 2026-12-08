//! `bhkCylinderShape` (`bhkcylindershape.obj`): the Cinfo size, the destructor, the
//! constructor, the Cinfo scale, the Cinfo copy, the factory, the member copy, the binary save,
//! the clone, `CreateCinfo`, `Init`, the display geometry, the `Init` overload that takes a
//! Cinfo, the viewer strings, the sized-delete destructor and `GetRTTI`.
//!
//! `bhkCylinderShape` is a 0x14-byte `bhkConvexShape`: `+8` the Havok cylinder shape, `+0xC`
//! its Cinfo. The Cinfo (0x50 bytes) holds, as read here, the two end points as four floats at
//! `+0x10` and `+0x20` and the radius at `+0x30`; a fresh one has a zero first point, a second
//! point (1, 0, 0, 0) and a zero radius.
//!
//! **Threads.** Shapes are built, cloned, streamed and queried on the main thread and the
//! Havok threads: [`Threads::Both`] as the family. **Floats.** x87 loads and stores go through
//! [`x87_quiet`] / [`x87_quiet_bits`]; the Cinfo scale multiplies each float in `f32` as the
//! translation does.

use engine_core::ptr::Ptr;
use engine_core::x87::{x87_quiet, x87_quiet_bits};
use engine_core::{args, typed_call, Engine};

use super::FAMILY;

/// Per-thread word the Havok-allocating functions set to 0x10 (`TLS + 0x2b4`).
const SCOPE_WORD: u32 = 0x2b4;
/// `bhkRefObject` constructor (`00c87c30`), `bhkSerializable::Kill` (`00c876a0`) and the
/// clone lock and unlock (`00c876f0`, `00c87700`).
const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;
const SERIALIZABLE_KILL: u32 = 0x00c8_76a0;
const CLONE_LOCK: u32 = 0x00c8_76f0;
const CLONE_UNLOCK: u32 = 0x00c8_7700;
/// `bhkShape::CopyMembers` (`00c84df0`, `(this, a, b)`).
const SHAPE_COPY_MEMBERS: u32 = 0x00c8_4df0;
/// Copy of a `hkVector4` into a point (`004b4db0`, thiscall on the destination, one stack
/// argument: the source).
const COPY_VECTOR: u32 = 0x004b_4db0;
/// The Havok cylinder's radius getter (`00d571a0`, answers it in `ST0`).
const GET_CYLINDER_RADIUS: u32 = 0x00d5_71a0;
/// `hkpCylinderShape` constructor (`00d57aa0`, `(block, a, b, radius, padding)`, RET 0x10) and
/// the constructor `BuildDisplayGeometry` uses (`00d58510`, RET 0x14).
const HKP_CYLINDER_CONSTRUCT: u32 = 0x00d5_7aa0;
const DISPLAY_SHAPE_CONSTRUCT: u32 = 0x00d5_8510;
/// The game heap's allocator (`00aa13e0`, cdecl size), the memory router (`00c85750`), the
/// memory manager (`011f6238`) and its allocate (`00aa3e40`), and the sized delete
/// (`00aa1460`).
const HEAP_ALLOCATE: u32 = 0x00aa_13e0;
const MEMORY_ROUTER: u32 = 0x00c8_5750;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const SIZED_DELETE: u32 = 0x00aa_1460;
/// Reference count decrement of a Havok object (`00c905b0`).
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
/// `NiGetViewerString` for a text (`00a7d330`) and a float (`00a7d550`), `NiPoint3`'s
/// (`00a59af0`, thiscall on the point with the name), the copy of a Havok vector into a
/// `NiPoint3` (`004a3970`, cdecl `(point, vector)`), and the string array's grow
/// (`0096ad30`) and store (`0096ae90`).
const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;
const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;
const VECTOR_TO_POINT: u32 = 0x004a_3970;
const STRINGS_GROW: u32 = 0x0096_ad30;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
/// Counters of live objects the constructor raises (one per base class and the class itself)
/// and the vtables it installs, in order; the destructor installs the last one.
const COUNTERS: [u32; 4] = [0x0126_80f8, 0x0126_8274, 0x0126_8250, 0x0126_868c];
const VTABLES: [u32; 4] = [0x0103_0bf4, 0x0103_0b0c, 0x0103_0a24, 0x010c_a834];
/// The `NiRTTI` global of the class.
const CYLINDER_RTTI: u32 = 0x0126_8694;
/// Default vector used when there is no Havok shape.
const DEFAULT_VECTOR: u32 = 0x0126_7e30;
/// Float constants: the Cinfo's `+4` word (`0.1f`) and the padding radius `Init` hands to the
/// Havok constructor (`0.05f`).
const CINFO_WORD_CONSTANT: u32 = 0x010c_72bc;
const PADDING_RADIUS_CONSTANT: u32 = 0x011b_153c;
/// Name strings of `GetViewerStrings` (`RAD`, `VA`, `VB`) and the class name
/// `bhkCylinderShape` that `BuildDisplayGeometry` passes.
const RADIUS_NAME: u32 = 0x0105_f388;
const FIRST_POINT_NAME: u32 = 0x010c_a918;
const SECOND_POINT_NAME: u32 = 0x010c_a914;
const CLASS_NAME_STRING: u32 = 0x010c_4048;

/// Raises the per-thread allocation word to 0x10 and answers its address and old value.
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}

/// Allocates `size` bytes from the current Havok allocator (router `+0x10`, slot `+4`) and
/// stores the size in the 16-bit word at block `+4`.
#[allow(clippy::cast_possible_truncation)] // The exe stores the size's low 16 bits.
fn havok_allocate(e: &mut Engine, size: u32) -> u32 {
    let router = e.call(MEMORY_ROUTER, &args![]).u32();
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(block + 4, size as u16);
    block
}

/// 16-byte aligned allocation from the memory manager: the block is moved up by
/// `0x10 - (address & 0xf)` bytes and that distance is kept in the byte before it.
#[allow(clippy::cast_possible_truncation)] // The distance is at most 0x10.
fn aligned_allocate(e: &mut Engine, size: u32) -> u32 {
    let block = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let distance = 0x10 - (block & 0xf);
    let aligned = block.wrapping_add(distance);
    e.mem.set_u8(aligned.wrapping_sub(1), distance as u8);
    aligned
}

/// Appends the viewer string `text` to the array `strings`: when the 16-bit size (`+0xA`) has
/// reached the capacity (`+0x8`) the array grows by the step (`+0xE`) plus the size first,
/// then the string is stored at the old size.
fn push_viewer_string(e: &mut Engine, strings: u32, text: u32) {
    let size = u32::from(e.mem.u16(strings + 0xa));
    if size >= u32::from(e.mem.u16(strings + 8)) {
        let step = u32::from(e.mem.u16(strings + 0xe));
        e.call(STRINGS_GROW, &args![strings, step + size]);
    }
    e.with_stack(4, |e, slot| {
        e.mem.set_u32(slot.addr(), text);
        e.call(STRINGS_SET_AT, &args![strings, size, slot]);
    });
}

/// Fills a fresh cylinder Cinfo: `+0` and `+0x10..=+0x1c` and `+0x30` zero, `+4` the `0.1f`
/// constant (through the x87 stack), `+0x20..=+0x2c` (1, 0, 0, 0): the exe's `FLD1` goes on
/// top of the zero it stored the rest with.
fn initialise_cinfo(e: &mut Engine, cinfo: u32) {
    e.mem.set_u32(cinfo, 0);
    let constant = x87_quiet_bits(e.global::<u32>(CINFO_WORD_CONSTANT));
    e.mem.set_u32(cinfo + 4, constant);
    for offset in (0x10..=0x1c).step_by(4) {
        e.mem.set_u32(cinfo + offset, 0);
    }
    e.mem.set_u32(cinfo + 0x30, 0);
    e.mem.set_u32(cinfo + 0x20, 0x3f80_0000);
    for offset in (0x24..=0x2c).step_by(4) {
        e.mem.set_u32(cinfo + offset, 0);
    }
}

/// Byte-swaps the eight Cinfo words at `+0x10..=+0x2c` unless the stream's byte at `+0x1E4`
/// is 1.
fn swap_cinfo_words(e: &mut Engine, cinfo: u32, stream: u32) {
    if e.mem.u8(stream + 0x1e4) != 1 {
        for offset in (0x10..=0x2c).step_by(4) {
            let word = e.mem.u32(cinfo + offset);
            e.mem.set_u32(cinfo + offset, word.swap_bytes());
        }
    }
}

/// The Cinfo of `this` through virtual slot `0xB4` (its out argument points at an unused stack
/// byte).
fn cinfo_of(e: &mut Engine, this: Ptr) -> u32 {
    e.with_stack(4, |e, slot| {
        e.vcall(this.addr(), 0xb4, &args![slot.addr() + 3])
    })
    .u32()
}

// Typed from 00ccb140
/// `bhkCylinderShape::QCinfoSize`: the size of the Cinfo, 0x40 (takes no arguments).
pub fn bhk_cylinder_shape_q_cinfo_size(_e: &mut Engine) -> u32 {
    0x40
}

// Typed from 00ccd080
/// `bhkCylinderShape::~bhkCylinderShape`: installs the cylinder vtable, runs
/// `bhkSerializable::Kill`, decrements the live cylinder counter and runs the
/// `bhkConvexShape` destructor body.
pub fn bhk_cylinder_shape_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), VTABLES[3]);
    e.call(SERIALIZABLE_KILL, &args![this]);
    let count = e.global::<u32>(COUNTERS[3]);
    e.set_global(COUNTERS[3], count.wrapping_sub(1));
    typed_call!(
        FAMILY,
        0x00c9_fb00,
        super::convex_shape::bhk_convex_shape_destructor(e, this)
    );
}

// Typed from 00ccd100
/// `bhkCylinderShape` constructor: runs the `bhkRefObject` constructor, clears `+0xC` and
/// `+0x10`, then installs each base class's vtable in turn and raises its counter by one,
/// ending with the cylinder's. Returns `this`.
pub fn fn_00ccd100(e: &mut Engine, this: Ptr) -> Ptr {
    e.call(REF_OBJECT_CONSTRUCT, &args![this]);
    e.mem.set_u32(this.addr() + 0xc, 0);
    e.mem.set_u32(this.addr() + 0x10, 0);
    for (counter, vtable) in COUNTERS.into_iter().zip(VTABLES) {
        e.mem.set_u32(this.addr(), vtable);
        let count = e.global::<u32>(counter);
        e.set_global(counter, count.wrapping_add(1));
    }
    this
}

// Typed from 00ccd170
/// Scales a cylinder Cinfo: multiplies the nine floats at `+0x10..=+0x30` by `scale`. Each
/// product is formed on the x87 stack from a loaded float and the loaded scale and stored
/// back as a float.
pub fn fn_00ccd170(e: &mut Engine, cinfo: Ptr, scale: f32) {
    let scale = x87_quiet(scale);
    for offset in (0x10..=0x30).step_by(4) {
        let value = x87_quiet(e.mem.f32(cinfo.addr() + offset));
        e.mem
            .set_f32(cinfo.addr() + offset, x87_quiet(value * scale));
    }
}

// Typed from 00ccd1d0
/// `bhkCylinderShape::CopyCinfo`: the `bhkConvexShape` copy, then, from the Havok shape
/// (`+8`; the default vector `01267e30` without one or without `this`), the vectors at shape
/// `+0x20` and `+0x30` into Cinfo `+0x10` and `+0x20`, and the shape's radius (`00d571a0`, or
/// `0.0`) into Cinfo `+0x30`.
pub fn bhk_cylinder_shape_copy_cinfo(e: &mut Engine, this: Ptr, cinfo: Ptr) {
    typed_call!(
        FAMILY,
        0x00c9_fb70,
        super::convex_shape::bhk_convex_shape_copy_cinfo(e, this, cinfo.addr())
    );
    let shape = if this.addr() != 0 {
        e.mem.u32(this.addr() + 8)
    } else {
        0
    };
    let first = if shape != 0 {
        shape + 0x20
    } else {
        DEFAULT_VECTOR
    };
    e.call(COPY_VECTOR, &args![cinfo.addr() + 0x10, first]);
    let second = if shape != 0 {
        shape + 0x30
    } else {
        DEFAULT_VECTOR
    };
    e.call(COPY_VECTOR, &args![cinfo.addr() + 0x20, second]);
    let radius = if shape != 0 {
        x87_quiet(e.call(GET_CYLINDER_RADIUS, &args![shape]).f32())
    } else {
        0.0
    };
    e.mem.set_f32(cinfo.addr() + 0x30, radius);
}

// Typed from 00ccd250
/// `bhkCylinderShape` factory: allocates 0x14 bytes from the game heap and, when that worked,
/// constructs a cylinder in them. Answers the object or 0 (takes no arguments).
pub fn fn_00ccd250(e: &mut Engine) -> u32 {
    let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    if block != 0 {
        typed_call!(FAMILY, 0x00cc_d100, fn_00ccd100(e, Ptr::new(block))).addr()
    } else {
        0
    }
}

// Typed from 00ccd2c0
/// `bhkCylinderShape::CopyMembers`: gets the Cinfo through virtual slot `0xB4`, reads the
/// float at `context + 0x10` and, unless it is exactly 1.0 (a NaN is not), scales the Cinfo by
/// it (`00ccd170`); then the `bhkShape` copy of `(this, source, context)`.
pub fn bhk_cylinder_shape_copy_members(e: &mut Engine, this: Ptr, source: u32, context: u32) {
    let cinfo = cinfo_of(e, this);
    let scale = x87_quiet(e.mem.f32(context + 0x10));
    if scale != 1.0 {
        typed_call!(FAMILY, 0x00cc_d170, fn_00ccd170(e, Ptr::new(cinfo), scale));
    }
    e.call(SHAPE_COPY_MEMBERS, &args![this, source, context]);
}

// Typed from 00ccd3a0
/// Cylinder `SaveBinary` (the engine map lists the address as `bhkCapsuleShape::SaveBinary`,
/// which shares its code): gets the Cinfo through virtual slot `0xB4`, byte-swaps its eight
/// words at `+0x10..=+0x2c` when the stream's byte at `+0x1E4` is not 1, runs the
/// `bhkConvexShape` save, and swaps them back under the same test (read again).
pub fn fn_00ccd3a0(e: &mut Engine, this: Ptr, stream: u32) {
    let cinfo = cinfo_of(e, this);
    swap_cinfo_words(e, cinfo, stream);
    typed_call!(
        FAMILY,
        0x00c9_fc00,
        super::convex_shape::bhk_convex_shape_save_binary(e, this, stream)
    );
    swap_cinfo_words(e, cinfo, stream);
}

// Typed from 00ccd460
/// `bhkCylinderShape::CreateClone`: with the allocation-scope word at 0x10 and the clone lock
/// held, allocates and constructs a cylinder (0x14 bytes from the game heap; null when the
/// allocation fails), has `this` fill it through virtual slot `0xC4` (`CopyMembers`, with
/// `context`), and answers the clone.
pub fn bhk_cylinder_shape_create_clone(e: &mut Engine, this: Ptr, context: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    e.call(CLONE_LOCK, &args![]);
    let block = e.call(HEAP_ALLOCATE, &args![0x14u32]).u32();
    let clone = if block != 0 {
        typed_call!(FAMILY, 0x00cc_d100, fn_00ccd100(e, Ptr::new(block))).addr()
    } else {
        0
    };
    e.vcall(this.addr(), 0xc4, &args![clone, context]);
    e.call(CLONE_UNLOCK, &args![]);
    e.mem.set_u32(word, saved);
    clone
}

// Typed from 00ccd520
/// `bhkCylinderShape::CreateCinfo`: with the allocation-scope word at 0x10, writes whether
/// there was no Cinfo yet into the byte at `created`; if there was none, allocates a 0x50-byte
/// 16-aligned block, fills it as a fresh Cinfo, stores it at `+0xC` and, when the Havok shape
/// (`+8`) exists, fills it from the shape with `CopyCinfo`. Answers the Cinfo.
pub fn bhk_cylinder_shape_create_cinfo(e: &mut Engine, this: Ptr, created: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let none_yet = e.mem.u32(this.addr() + 0xc) == 0;
    e.mem.set_u8(created, u8::from(none_yet));
    if none_yet {
        let cinfo = aligned_allocate(e, 0x50);
        initialise_cinfo(e, cinfo);
        let has_shape = e.mem.u32(this.addr() + 8) != 0;
        e.mem.set_u32(this.addr() + 0xc, cinfo);
        if has_shape {
            typed_call!(
                FAMILY,
                0x00cc_d1d0,
                bhk_cylinder_shape_copy_cinfo(e, this, Ptr::new(cinfo))
            );
        }
    }
    let cinfo = e.mem.u32(this.addr() + 0xc);
    e.mem.set_u32(word, saved);
    cinfo
}

// Typed from 00ccd610
/// `bhkCylinderShape::Init`: with the allocation-scope word at 0x10, allocates 0x60 bytes from
/// the Havok allocator, constructs the Havok cylinder in them from the two end-point vectors,
/// the radius (through the x87 stack) and the `0.05f` padding constant, gives it to `this`
/// through virtual slot `0x8C` and drops the construction reference.
pub fn bhk_cylinder_shape_init(e: &mut Engine, this: Ptr, first: u32, second: u32, radius: f32) {
    let (word, saved) = enter_scope(e);
    let block = havok_allocate(e, 0x60);
    let padding = x87_quiet_bits(e.global::<u32>(PADDING_RADIUS_CONSTANT));
    let shape = e
        .call(
            HKP_CYLINDER_CONSTRUCT,
            &args![block, first, second, x87_quiet(radius), padding],
        )
        .u32();
    e.vcall(this.addr(), 0x8c, &args![shape]);
    e.call(REMOVE_REFERENCE, &args![shape]);
    e.mem.set_u32(word, saved);
}

// Typed from 00ccd6f0
/// `bhkCylinderShape::BuildDisplayGeometry`: with the allocation-scope word at 0x10, fills a
/// temporary fresh Cinfo from `this` (`CopyCinfo`), allocates 0x90 bytes from the Havok
/// allocator and constructs a display shape in them (`00d58510`) from the two end-point
/// vectors, the radius, `9` and `1`; calls its virtual slot `0x10`; and, when the object has a
/// word at `+8`, calls `this` virtual slot `0xDC` with `(first, that word, second,
/// "bhkCylinderShape")`.
pub fn bhk_cylinder_shape_build_display_geometry(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) {
    let (word, saved) = enter_scope(e);
    e.with_stack(0x50, |e, cinfo| {
        let cinfo = cinfo.addr();
        initialise_cinfo(e, cinfo);
        typed_call!(
            FAMILY,
            0x00cc_d1d0,
            bhk_cylinder_shape_copy_cinfo(e, this, Ptr::new(cinfo))
        );
        let block = havok_allocate(e, 0x90);
        let radius = x87_quiet(e.mem.f32(cinfo + 0x30));
        e.with_stack(0x20, |e, vectors| {
            let end_b = vectors.addr();
            let end_a = end_b + 0x10;
            for lane in 0..4 {
                let high = e.mem.u32(cinfo + 0x20 + 4 * lane);
                let low = e.mem.u32(cinfo + 0x10 + 4 * lane);
                e.mem.set_u32(end_a + 4 * lane, high);
                e.mem.set_u32(end_b + 4 * lane, low);
            }
            let display = e
                .call(
                    DISPLAY_SHAPE_CONSTRUCT,
                    &args![block, end_b, end_a, radius, 9u32, 1u32],
                )
                .u32();
            e.vcall(display, 0x10, &args![]);
            let inner = e.mem.u32(display + 8);
            if inner != 0 {
                e.vcall(
                    this.addr(),
                    0xdc,
                    &args![first, inner, second, CLASS_NAME_STRING],
                );
            }
        });
    });
    e.mem.set_u32(word, saved);
}

// Typed from 00ccd8c0
/// `bhkCylinderShape::Init_ov2`: copies the Cinfo's two end-point vectors (`+0x10..` and
/// `+0x20..`, four words each) into stack vectors and its radius (`+0x30`, through the x87
/// stack) and calls `Init` (`00ccd610`) with them, then virtual slot `0xBC` on `this` with the
/// Cinfo.
pub fn bhk_cylinder_shape_init_ov2(e: &mut Engine, this: Ptr, cinfo: u32) {
    let radius = x87_quiet(e.mem.f32(cinfo + 0x30));
    e.with_stack(0x20, |e, vectors| {
        let first = vectors.addr();
        let second = first + 0x10;
        for lane in 0..4 {
            let low = e.mem.u32(cinfo + 0x10 + 4 * lane);
            let high = e.mem.u32(cinfo + 0x20 + 4 * lane);
            e.mem.set_u32(first + 4 * lane, low);
            e.mem.set_u32(second + 4 * lane, high);
        }
        typed_call!(
            FAMILY,
            0x00cc_d610,
            bhk_cylinder_shape_init(e, this, first, second, radius)
        );
    });
    e.vcall(this.addr(), 0xbc, &args![cinfo]);
}

// Typed from 00ccd960
/// `bhkCylinderShape::GetViewerStrings`: with the allocation-scope word at 0x10, runs the
/// `bhkConvexShape` strings, appends the class name, fills a temporary fresh Cinfo from `this`
/// (`CopyCinfo`) and appends its radius (`RAD`) and its two end points as `NiPoint3` strings
/// (`VA` for the vector at Cinfo `+0x10`, `VB` for `+0x20`).
pub fn bhk_cylinder_shape_get_viewer_strings(e: &mut Engine, this: Ptr, strings: u32) {
    let (word, saved) = enter_scope(e);
    typed_call!(
        FAMILY,
        0x00c9_fc50,
        super::convex_shape::bhk_convex_shape_get_viewer_strings(e, this, strings)
    );
    let class_name = e.global::<u32>(CYLINDER_RTTI);
    let text = e.call(NI_GET_VIEWER_STRING, &args![class_name]).u32();
    push_viewer_string(e, strings, text);
    e.with_stack(0x50, |e, cinfo| {
        let cinfo = cinfo.addr();
        initialise_cinfo(e, cinfo);
        typed_call!(
            FAMILY,
            0x00cc_d1d0,
            bhk_cylinder_shape_copy_cinfo(e, this, Ptr::new(cinfo))
        );
        let radius = x87_quiet(e.mem.f32(cinfo + 0x30));
        let text = e
            .call(NI_GET_VIEWER_STRING_FLOAT, &args![RADIUS_NAME, radius])
            .u32();
        push_viewer_string(e, strings, text);
        e.with_stack(0x20, |e, scratch| {
            let point = scratch.addr();
            let vector = point + 0x10;
            for (group, name) in [(0x10, FIRST_POINT_NAME), (0x20, SECOND_POINT_NAME)] {
                for lane in 0..4 {
                    let word = e.mem.u32(cinfo + group + 4 * lane);
                    e.mem.set_u32(vector + 4 * lane, word);
                }
                e.call(VECTOR_TO_POINT, &args![point, vector]);
                let text = e
                    .call(NI_POINT3_GET_VIEWER_STRING, &args![point, name])
                    .u32();
                push_viewer_string(e, strings, text);
            }
        });
    });
    e.mem.set_u32(word, saved);
}

// Typed from 00ccd150
/// `bhkCylinderShape::_scalar_deleting_destructor_`: runs the destructor body at `00ccd080`,
/// then the sized delete (`00aa1460`, `(this, size)`) of 0x14 bytes when bit 0 of `flags` is
/// set. Answers `this`.
pub fn bhk_cylinder_shape_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    typed_call!(FAMILY, 0x00cc_d080, bhk_cylinder_shape_destruct(e, this));
    if flags & 1 != 0 {
        e.call(SIZED_DELETE, &args![this, 0x14u32]);
    }
    this
}

// Typed from 00ccd0f0
/// `bhkCylinderShape::GetRTTI`: takes no arguments and returns the constant `01268694`.
pub fn bhk_cylinder_shape_get_r_t_t_i(_e: &mut Engine) -> u32 {
    0x0126_8694
}
