//! SpeedTreeRT's tree object and indexed-geometry accessors (the Xbox PDB unit
//! `SpeedTree/speedtreert`), native: the bounding box and leaf lighting, the parse-error and
//! string destruction, the collision-object count, the frond geometry's deletion, the geometry
//! record's getters and the strip accessors.
//!
//! The objects stay in guest memory where the game made them; fields are read and written through
//! `e.mem` at the PC offsets the translation uses. The x87 steps go through engine-core's x87
//! helpers, in the exe's order, each rounded at the running thread's precision and stored as a
//! float where the exe stores one.

use super::branch::{vector_at, vector_len};
use super::FAMILY;
use crate::crt;
use crate::forms;
use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_add, x87_load32, x87_m32, x87_mul, x87_quiet_bits, x87_store32};
use engine_core::{args, typed_call, Engine};

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree).
const TREE_SIZES: u32 = 0x40;
const TARGET_ALPHA: u32 = 0x44;
const INSTANCE_REF_COUNT: u32 = 0x30;
const INSTANCE_DATA: u32 = 0x34;
const COLLISION_OBJECTS: u32 = 0x58;
const FROND_GEOMETRY: u32 = 0x60;
const BRANCH_GEOMETRY: u32 = 0x04;
const LIGHTING_ENGINE: u32 = 0x0C;
const LEAF_LOD_TRANSITION_RADIUS: u32 = 0x1C;

/// `std::vector` fields.
const FIRST: u32 = 0x0C;
const LAST: u32 = 0x10;

/// The addresses called by these functions: `memcpy` (`00ec44d0`), `SetError` (`00b09270`), the
/// exception destructor and copy constructor, `_invalid_parameter_noinfo`, the string tidy, the
/// leaf lighting's entry point, the frond geometry's destructor, the memory manager and its block
/// operations, the geometry record's discrete level, the strip pointer, the leaf level count, the
/// transition values and the formatting.
const MEMCPY: u32 = 0x00ec_44d0;
const SET_ERROR: u32 = 0x00b0_9270;
const EXCEPTION_DESTRUCT: u32 = 0x00ec_79a1;
const EXCEPTION_COPY_CONSTRUCT: u32 = 0x00ac_a270;
const INVALID_PARAMETER: u32 = 0x00ec_7c56;
const STRING_TIDY: u32 = 0x0044_a730;
const COMPUTE_LEAF_STATIC_LIGHTING: u32 = 0x00b2_a210;
const FROND_GEOMETRY_DESTRUCT: u32 = 0x00b2_e9c0;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
const DISCRETE_BRANCH_LOD: u32 = 0x00b0_8530;
const FIRST_STRIP: u32 = 0x00b3_0730;
const LEAF_LEVEL_COUNT: u32 = 0x00b0_8710;
const LOD_LEVEL: u32 = 0x00b0_8440;
const TRANSITION_VALUES: u32 = 0x00b0_c8d0;
const FORMAT_STRING: u32 = 0x00b1_8860;

/// The statics and constants: the discrete leaf level flag, the sentinel float, the half, the
/// transition constant, the error messages, the caught-exception formats and the vtable values.
const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;
const SENTINEL: u32 = 0x0101_2054;
const HALF: u32 = 0x0101_1588;
const TRANSITION_ONE: u32 = 0x0102_3cd8;
const BOUNDING_BOX_ERROR: u32 = 0x010a_5118;
const BRANCH_GEOMETRY_ERROR: u32 = 0x010a_53c0;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;
const PARSE_ERROR_VTABLE: u32 = 0x010a_307c;
const PARSE_ERROR_COPY_VTABLE: u32 = 0x010a_51e0;
const NAME_COMPUTE_LEAF_STATIC_LIGHTING: u32 = 0x010a_5148;
const NAME_DELETE_FROND_GEOMETRY: u32 = 0x010a_537c;
const NAME_GET_GEOMETRY: u32 = 0x010a_53a0;

/// A word read as a signed integer (the same bits).
#[inline]
fn signed(value: u32) -> i32 {
    i32::from_ne_bytes(value.to_ne_bytes())
}

/// A signed integer as its word (the same bits).
#[inline]
fn unsigned(value: i32) -> u32 {
    u32::from_ne_bytes(value.to_ne_bytes())
}

/// The low word of an integer, as the exe stores a `WORD`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low16(value: u32) -> u16 {
    value as u16
}

/// A word's low word read as a signed short (the same bits).
#[inline]
fn signed16(value: u16) -> i16 {
    i16::from_ne_bytes(value.to_ne_bytes())
}

/// A short as its word (the same bits).
#[inline]
fn unsigned16(value: i16) -> u16 {
    u16::from_ne_bytes(value.to_ne_bytes())
}

/// `FLD dword`: a float in memory as the x87 value.
#[inline]
fn ld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// A float in memory as the memory operand of an x87 arithmetic instruction.
#[inline]
fn m32(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at))
}

/// `FLD dword; FSTP dword`: a float copied through the x87 stack (a signalling NaN quieted).
#[inline]
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// The bits an argument push of the float at `addr` (`FLD`, `FSTP [ESP]`) leaves.
#[inline]
fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// `SetError`'s formatted message: the format and its words formatted into a string in a local,
/// its text stored as the error and the string tidied.
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1C, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let characters = if e.mem.u32(text.addr().wrapping_add(0x18)) >= 0x10 {
            e.mem.u32(text.addr().wrapping_add(4))
        } else {
            text.addr().wrapping_add(4)
        };
        e.call(SET_ERROR, &args![characters]);
        e.call(STRING_TIDY, &args![text, 1u32, 0u32]);
    });
}

/// The catch blocks of a tree function: a `std::exception` reported with its `what()` (virtual
/// `+4`), anything else as an unknown exception.
#[cold]
fn report_caught(e: &mut Engine, thrown: Thrown, name: u32) {
    match caught_as(e, thrown, STD_EXCEPTION_NAME) {
        Some(object) => {
            let what = e.vcall(object, 4, &args![]).u32();
            set_error_formatted(e, &[CAUGHT_FAILED_FORMAT, name, what]);
        }
        None => set_error_formatted(e, &[CAUGHT_UNKNOWN_FORMAT, name]),
    }
}

/// The exe's try states around `body`, reporting a caught exception through `SetError` and going
/// on to the continuation.
#[inline]
fn speedtree_try(e: &mut Engine, name: u32, body: impl FnOnce(&mut Engine)) {
    try_catch(e, body, |e, thrown| report_caught(e, thrown, name));
}

// Typed from 00b08c80
/// `CSpeedTreeRT::GetBoundingBox` (Xbox PDB): copies the 0x18 bytes of the tree sizes (`+0x40`)
/// to `box_out`; a null address reports through `SetError`.
pub fn get_bounding_box(e: &mut Engine, this: Ptr, box_out: u32) {
    if box_out != 0 {
        let sizes = e.mem.u32(this.addr().wrapping_add(TREE_SIZES));
        e.call(MEMCPY, &args![box_out, sizes, 0x18u32]);
    } else {
        e.call(SET_ERROR, &args![BOUNDING_BOX_ERROR]);
    }
}

// Typed from 00b08cc0
/// The static lighting of the leaves: the bounding box's centre (`(max + min) * [01011588]` per
/// axis, the double) handed to the lighting engine's `ComputeLeafStaticLighting` (`00b2a210`) with
/// the engine's word at `+0xEC` and the leaf level count (`00b08710`).
pub fn compute_leaf_static_lighting(e: &mut Engine, this: Ptr) {
    speedtree_try(e, NAME_COMPUTE_LEAF_STATIC_LIGHTING, |e| {
        e.with_stack(0x24, |e, frame| {
            let bounds = frame.addr();
            let centre = frame.addr() + 0x18;
            typed_call!(FAMILY, 0x00b0_8c80, get_bounding_box(e, this, bounds));
            let half: f64 = e.global(HALF);
            let mut sums = [0u32; 3];
            for (axis, slot) in sums.iter_mut().enumerate() {
                let axis = 4 * u32::try_from(axis).unwrap();
                let sum = x87_add(
                    ld(e, bounds.wrapping_add(0xC).wrapping_add(axis)),
                    m32(e, bounds.wrapping_add(axis)),
                );
                *slot = x87_store32(x87_mul(sum, half));
            }
            for (axis, bits) in sums.into_iter().enumerate() {
                let axis = 4 * u32::try_from(axis).unwrap();
                e.mem
                    .set_u32(centre.wrapping_add(axis), x87_quiet_bits(bits));
            }
            let engine = e.mem.u32(this.addr());
            let large_percent = e.mem.u32(engine.wrapping_add(0xEC));
            let levels = e.call(LEAF_LEVEL_COUNT, &args![this]).u16();
            let lighting = e.mem.u32(this.addr().wrapping_add(LIGHTING_ENGINE));
            e.call(
                COMPUTE_LEAF_STATIC_LIGHTING,
                &args![lighting, centre, large_percent, levels],
            );
        });
    });
}

// Typed from 00b096a0
/// Builds the parse-error base and copies its message. As in the translation, the
/// constructor's exception frame is not modeled.
pub fn construct_parse_error(e: &mut Engine, this: Ptr, message: Ptr) -> Ptr {
    e.call(0x00ec_78e0, &args![this]);
    e.mem.set_u32(this.addr(), PARSE_ERROR_VTABLE);
    let text = this.addr().wrapping_add(0xc);
    typed_call!(
        forms::FAMILY,
        0x0044_a730,
        forms::debug_string::tidy(e, text, false, 0)
    );
    let npos = e.mem.u32(0x0101_73f0);
    e.call(0x0044_a580, &args![text, message.addr(), 0u32, npos]);
    this
}

// Typed from 00b09780
/// The destructor of the parse-error base without the delete: the vtable, the message string
/// tidied and the `std::exception` destructor.
pub fn parse_error_destruct(e: &mut Engine, this: Ptr) {
    e.mem.set_u32(this.addr(), PARSE_ERROR_VTABLE);
    e.call(STRING_TIDY, &args![this.addr() + 0xC, 1u32, 0u32]);
    e.call(EXCEPTION_DESTRUCT, &args![this]);
}

// Typed from 00b097b0
/// The copy constructor of the parse-error exception: the base's copy constructor and the
/// vtable. Returns `this`.
pub fn parse_error_copy_construct(e: &mut Engine, this: Ptr, other: Ptr) -> Ptr {
    e.call(EXCEPTION_COPY_CONSTRUCT, &args![this, other]);
    e.mem.set_u32(this.addr(), PARSE_ERROR_COPY_VTABLE);
    this
}

// Typed from 00b09f70
/// A `std::string` destructor: `this` tidied away (free the buffer, size 0).
pub fn string_destruct(e: &mut Engine, this: Ptr) {
    e.call(STRING_TIDY, &args![this, 1u32, 0u32]);
}

// Typed from 00b0a260
/// The number of collision objects of the tree: the element count (0x1C bytes each) of the vector
/// at `+0x58`, or 0 without collision objects.
pub fn collision_object_count(e: &mut Engine, this: Ptr) -> i32 {
    let objects = e.mem.u32(this.addr().wrapping_add(COLLISION_OBJECTS));
    if objects == 0 {
        0
    } else {
        let bytes = e
            .mem
            .u32(objects.wrapping_add(LAST))
            .wrapping_sub(e.mem.u32(objects.wrapping_add(FIRST)));
        signed(bytes) / 0x1C
    }
}

// Typed from 00b0a2a0
/// Reads one collision shape into the caller's type, position, and dimensions. Each output
/// store precedes the next checked lookup, so an output can alias the shape vector. As in the
/// translation, the formatted message lacks unwind cleanup if `SetError` throws.
pub fn get_collision_object(
    e: &mut Engine,
    this: Ptr,
    index: u32,
    type_out: u32,
    position_out: u32,
    dimensions_out: u32,
) {
    let objects = e.mem.u32(this.addr().wrapping_add(COLLISION_OBJECTS));
    if objects == 0 {
        typed_call!(
            FAMILY,
            0x00b0_9270,
            super::speedtreert_g::set_error(e, 0x010a_5298u32)
        );
        return;
    }
    if index >= vector_len(e, objects, 0x1c) {
        let count = vector_len(e, objects, 0x1c);
        set_error_formatted(e, &[0x010a_52c8, index, count]);
        return;
    }
    let shape = vector_at(e, objects, index, 0x1c);
    let kind = e.mem.u32(shape);
    e.mem.set_u32(type_out, kind);
    for (out, offset) in [(position_out, 4), (dimensions_out, 0x10)] {
        let shape = vector_at(e, objects, index, 0x1c);
        let _: u32 = typed_call!(
            crt::FAMILY,
            0x00ec_44d0,
            crt::mem::memcpy(e, out, shape.wrapping_add(offset), 12u32)
        );
    }
}

// Typed from 00b0a7a0
/// Deletes the frond geometry of a computed tree that has one, has no instance data and is the
/// only user of its shared count: the geometry's destructor, its block freed and the tree's
/// pointer (`+0x60`) cleared.
pub fn delete_frond_geometry(e: &mut Engine, this: Ptr) {
    speedtree_try(e, NAME_DELETE_FROND_GEOMETRY, |e| {
        let base = this.addr();
        if e.mem.u8(base.wrapping_add(0x45)) != 0
            && e.mem.u32(base.wrapping_add(FROND_GEOMETRY)) != 0
            && e.mem.u32(base.wrapping_add(INSTANCE_DATA)) == 0
            && e.mem.u32(base.wrapping_add(INSTANCE_REF_COUNT)) != 0
        {
            let count = e.mem.u32(base.wrapping_add(INSTANCE_REF_COUNT));
            if e.mem.u32(count) == 1 {
                let geometry = e.mem.u32(base.wrapping_add(FROND_GEOMETRY));
                if geometry != 0 {
                    e.call(FROND_GEOMETRY_DESTRUCT, &args![geometry]);
                    e.call(DEALLOCATE, &args![MEMORY_MANAGER, geometry]);
                }
                e.mem.set_u32(base.wrapping_add(FROND_GEOMETRY), 0);
            }
        }
    });
}

// Typed from 00b0a9a0
/// The number of strips of a detail level of an indexed geometry: 0 for a negative level, else the
/// pointer count of the level's entry of the strip vector (`+0x58`, 0x18-byte entries; the checked
/// index), the entry's byte size shifted right by 2.
pub fn strip_count(e: &mut Engine, this: Ptr, level: i16) -> u16 {
    if i32::from(level) > -1 {
        let strips = this.addr() + 0x58;
        let entry = vector_at(e, strips, unsigned(i32::from(level)), 0x18);
        let bytes = signed(
            e.mem
                .u32(entry + LAST)
                .wrapping_sub(e.mem.u32(entry + FIRST)),
        );
        low16(unsigned(bytes >> 2))
    } else {
        0
    }
}

// Typed from 00b0aa20
/// The first strip length of a detail level of an indexed geometry: null unless the level is below
/// the geometry's level count (`+0x20`) and its entry of the strip-length vector (`+0x40`,
/// 0x18-byte entries) has elements; then the address of the entry's first element.
pub fn first_strip_length(e: &mut Engine, this: Ptr, level: i16) -> u32 {
    if i32::from(level) >= 0
        && i32::from(level) < i32::from(e.mem.u16(this.addr().wrapping_add(0x20)))
    {
        let lengths = this.addr() + 0x40;
        let index = unsigned(i32::from(level));
        let entry = vector_at(e, lengths, index, 0x18);
        let count = signed(
            e.mem
                .u32(entry + LAST)
                .wrapping_sub(e.mem.u32(entry + FIRST)),
        ) >> 1;
        if count == 0 {
            return 0;
        }
        let entry = vector_at(e, lengths, index, 0x18);
        let count = signed(
            e.mem
                .u32(entry + LAST)
                .wrapping_sub(e.mem.u32(entry + FIRST)),
        ) >> 1;
        if count == 0 {
            e.call(INVALID_PARAMETER, &args![]);
        }
        e.mem.u32(entry + FIRST)
    } else {
        0
    }
}

// Typed from 00b0b1d0
/// `CSpeedTreeRT::GetBranchGeometry` (Xbox PDB): fills the branch part of the geometry record
/// `out` for the level `lod` (`-1`: the discrete branch level of the current level of detail);
/// without a branch geometry reports through `SetError`.
pub fn get_branch_geometry(e: &mut Engine, this: Ptr, out: u32, lod: i16) {
    if e.mem.u32(this.addr().wrapping_add(BRANCH_GEOMETRY)) != 0 {
        fill_branch_geometry_record(e, this, out, lod);
    } else {
        e.call(SET_ERROR, &args![BRANCH_GEOMETRY_ERROR]);
    }
}

/// The shared geometry-record fill of `GetBranchGeometry`: the vertex count, the nine
/// front-of-vector getters, the level, the strip count, the strip lengths, the first strip and the
/// blend alpha.
fn fill_branch_geometry_record(e: &mut Engine, this: Ptr, base: u32, lod: i16) {
    let tree = this.addr();
    let geometry = |e: &Engine| e.mem.u32(tree.wrapping_add(BRANCH_GEOMETRY));
    let coords = geometry(e).wrapping_add(0x88);
    let floats = signed(
        e.mem
            .u32(coords.wrapping_add(LAST))
            .wrapping_sub(e.mem.u32(coords.wrapping_add(FIRST))),
    ) >> 2;
    e.mem
        .set_u16(base.wrapping_add(0x10), low16(unsigned(floats) / 3));
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b4b0, first_color(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x14), value);
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b530, first_coord(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x24), value);
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b5b0, first_normal(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x18), value);
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b630, first_binormal(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x1C), value);
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b6b0, first_tangent(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x20), value);
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b730, first_tex_coord(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x28), value);
    let pointer = geometry(e);
    let value = typed_call!(FAMILY, 0x00b0_b7b0, first_tex_coord1(e, Ptr::new(pointer)));
    e.mem.set_u32(base.wrapping_add(0x2C), value);
    let pointer = geometry(e);
    let value = e.call(0x00b0_b830, &args![pointer]).u32();
    e.mem.set_u32(base.wrapping_add(0x30), value);
    let pointer = geometry(e);
    let value = e.call(0x00b0_b8b0, &args![pointer]).u32();
    e.mem.set_u32(base.wrapping_add(0x34), value);
    let level = if lod == -1 {
        let sentinel = f32::from_bits(pushed_float(e, SENTINEL));
        signed16(e.call(DISCRETE_BRANCH_LOD, &args![this, sentinel]).u16())
    } else {
        lod
    };
    e.mem.set_i32(base, i32::from(level));
    let pointer = geometry(e);
    let strips = typed_call!(
        FAMILY,
        0x00b0_a9a0,
        strip_count(e, Ptr::new(pointer), level)
    );
    e.mem.set_u16(base.wrapping_add(4), strips);
    let pointer = geometry(e);
    let lengths = typed_call!(
        FAMILY,
        0x00b0_aa20,
        first_strip_length(e, Ptr::new(pointer), level)
    );
    e.mem.set_u32(base.wrapping_add(8), lengths);
    let pointer = geometry(e);
    let first = e
        .call(FIRST_STRIP, &args![pointer, unsigned16(level)])
        .u32();
    e.mem.set_u32(base.wrapping_add(0xC), first);
    let alpha = e.mem.u8(tree.wrapping_add(TARGET_ALPHA));
    if e.mem.u8(DISCRETE_LEAF_LOD_FLAG) != 0 {
        let count = low16(u32::from(e.call(LEAF_LEVEL_COUNT, &args![this]).u16()).wrapping_add(1));
        e.with_stack(0x10, |e, slots| {
            let first_value = slots.addr();
            let second_value = slots.addr() + 4;
            let first_level = slots.addr() + 8;
            let second_level = slots.addr() + 10;
            e.mem.set_u32(first_value, pushed_float(e, SENTINEL));
            e.mem.set_u32(second_value, pushed_float(e, SENTINEL));
            e.mem.set_u16(first_level, 0xFFFF);
            e.mem.set_u16(second_level, 0xFFFF);
            let current = e.call(LOD_LEVEL, &args![this]).f32();
            let radius = f32::from_bits(pushed_float(
                e,
                tree.wrapping_add(LEAF_LOD_TRANSITION_RADIUS),
            ));
            transition_values(
                e,
                this,
                current,
                count,
                radius,
                [first_value, second_value, first_level, second_level],
            );
            let transition_level = i32::from(e.mem.i16(first_level));
            if transition_level == i32::from(count) - 2 {
                copy_float(e, base.wrapping_add(0x38), first_value);
            } else if transition_level == i32::from(count) - 1 {
                e.mem
                    .set_u32(base.wrapping_add(0x38), pushed_float(e, TRANSITION_ONE));
                e.mem.set_i32(base, -1);
            } else {
                e.mem
                    .set_u32(base.wrapping_add(0x38), x87_store32(f64::from(alpha)));
            }
        });
    } else {
        e.mem
            .set_u32(base.wrapping_add(0x38), x87_store32(f64::from(alpha)));
    }
}

/// `GetTransitionValues` (`00b0c8d0`) with the tree's factor, exponent and target alpha.
fn transition_values(
    e: &mut Engine,
    this: Ptr,
    lod: f32,
    count: u16,
    radius: f32,
    outputs: [u32; 4],
) {
    let base = this.addr();
    let factor = f32::from_bits(pushed_float(e, base.wrapping_add(0x28)));
    let exponent = f32::from_bits(pushed_float(e, base.wrapping_add(0x20)));
    let alpha = f32::from(e.mem.u8(base.wrapping_add(TARGET_ALPHA)));
    e.call(
        TRANSITION_VALUES,
        &args![
            lod,
            u32::from(count),
            radius,
            factor,
            exponent,
            alpha,
            outputs[0],
            outputs[1],
            outputs[2],
            outputs[3]
        ],
    );
}

// Typed from 00b0ab20
/// `CSpeedTreeRT::GetGeometry`: fills the geometry record `out` for what `flags` ask: bit 0 the
/// branches, bit 1 the fronds, bit 2 the leaves, bit 3 the billboards (the 360-degree one when the
/// flag at `+0x6C` is set and bit 4 of `flags` is clear).
#[allow(clippy::too_many_arguments)]
pub fn get_geometry(
    e: &mut Engine,
    this: Ptr,
    out: u32,
    flags: u32,
    branch_lod: u16,
    frond_lod: u16,
    leaf_lod: u16,
) {
    speedtree_try(e, NAME_GET_GEOMETRY, |e| {
        if flags & 1 != 0 {
            typed_call!(
                FAMILY,
                0x00b0_b1d0,
                get_branch_geometry(e, this, out, signed16(branch_lod))
            );
        }
        if flags & 2 != 0 {
            e.call(0x00b0_b920, &args![this, out, signed16(frond_lod)]);
        }
        if flags & 4 != 0 {
            e.call(0x00b0_bc00, &args![this, out, signed16(leaf_lod)]);
        }
        if flags & 8 != 0 {
            if e.mem.u8(this.addr().wrapping_add(0x6C)) != 0 && flags & 0x10 == 0 {
                e.call(0x00b0_c050, &args![this, out, flags]);
            } else {
                e.call(0x00b0_c4f0, &args![this, out]);
            }
        }
    });
}

// Typed from 00b0b4b0
/// The first colour of an indexed geometry: the first element of its vector at `+0x70`, or null
/// when it is empty.
pub fn first_color(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x70, 2)
}

// Typed from 00b0b530
/// The first coordinate of an indexed geometry: the first element of its vector at `+0x88`, or
/// null when it is empty.
pub fn first_coord(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x88, 2)
}

// Typed from 00b0b5b0
/// The first normal of an indexed geometry: the first element of its vector at `+0xB8`, or null
/// when it is empty.
pub fn first_normal(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0xB8, 2)
}

// Typed from 00b0b630
/// The first binormal of an indexed geometry: the first element of its vector at `+0xD0`, or null
/// when it is empty.
pub fn first_binormal(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0xD0, 2)
}

// Typed from 00b0b6b0
/// The first tangent of an indexed geometry: the first element of its vector at `+0xE8`, or null
/// when it is empty.
pub fn first_tangent(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0xE8, 2)
}

// Typed from 00b0b730
/// The first texture coordinate of an indexed geometry: the first element of its vector at
/// `+0x100`, or null when it is empty.
pub fn first_tex_coord(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x100, 2)
}

// Typed from 00b0b7b0
/// The first second-set texture coordinate of an indexed geometry: the first element of its vector
/// at `+0x148`, or null when it is empty.
pub fn first_tex_coord1(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr() + 0x148, 2)
}

/// `vector.empty() ? 0 : &vector[0]` for the vector of `1 << shift`-byte elements at `vector`: the
/// element count is the byte size shifted right arithmetically; the exe tests it for zero, then
/// again through the checked `operator[](0)`.
fn vector_front_or_null(e: &mut Engine, vector: u32, shift: u32) -> u32 {
    let count = |e: &Engine| {
        signed(
            e.mem
                .u32(vector.wrapping_add(LAST))
                .wrapping_sub(e.mem.u32(vector.wrapping_add(FIRST))),
        ) >> shift
    };
    if count(e) == 0 {
        return 0;
    }
    if count(e) == 0 {
        e.call(INVALID_PARAMETER, &args![]);
    }
    e.mem.u32(vector.wrapping_add(FIRST))
}
