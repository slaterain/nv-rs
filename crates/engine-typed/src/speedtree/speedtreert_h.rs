//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`), native, eighth group:
//! the instance constructor and the leaf geometry record.
//!
//! The family runs on both thread kinds, so every float step goes through engine-core's x87
//! helpers in the exe's order, rounded at the running thread's precision, and a float copied
//! through the x87 stack is quieted.

use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::Ptr;
use engine_core::x87::{x87_mul, x87_quiet, x87_quiet_bits, x87_store32};
use engine_core::{args, Engine};

/// `MemoryManager::Allocate` (`this` = the manager, a size) and the manager singleton.
const ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER: u32 = 0x011f_6238;
/// `memcpy`, `CSpeedTreeRT::SetError` and the string tidy.
const MEMCPY: u32 = 0x00ec_44d0;
const SET_ERROR: u32 = 0x00b0_9270;
const STRING_TIDY: u32 = 0x0044_a730;
/// `IdvFormatString` (`cdecl`, variadic: the string to fill, the format, the arguments).
const FORMAT_STRING: u32 = 0x00b1_8860;
/// The instance list's insert (`00b0ddc0`) and the current level of detail (`00b08440`).
const INSTANCE_LIST_INSERT: u32 = 0x00b0_ddc0;
const LOD_LEVEL: u32 = 0x00b0_8440;
/// `[011f8b7c]`: the count of every `CSpeedTreeRT` ever made or copied.
const ALL_REF_COUNT: u32 = 0x011f_8b7c;
/// `CSpeedTreeRT`'s fields these functions read (Xbox PDB; the PC offsets agree).
const LEAF_GEOMETRY: u32 = 0x08;
const LEAF_LOD_METHOD: u32 = 0x18;
const LEAF_LOD_TRANSITION_RADIUS: u32 = 0x1c;
const LEAF_LOD_CURVE_EXPONENT: u32 = 0x20;
const LEAF_SIZE_INCREASE_FACTOR: u32 = 0x24;
const LEAF_TRANSITION_FACTOR: u32 = 0x28;
const INSTANCE_REF_COUNT: u32 = 0x30;
const INSTANCE_DATA: u32 = 0x34;
const INSTANCE_LIST: u32 = 0x38;
const TARGET_ALPHA: u32 = 0x44;

/// The leaf geometry's callees: the level count, the record set-up and level, the discrete
/// level and the transition values.
const LEAF_LEVEL_COUNT: u32 = 0x00b0_8710;
const LEAF_GEOMETRY_SETUP: u32 = 0x00b2_88f0;
const LEAF_GEOMETRY_LEVEL: u32 = 0x00b2_8e40;
const DISCRETE_LEAF_LOD: u32 = 0x00b0_8610;
const TRANSITION_VALUES: u32 = 0x00b0_c8d0;
/// `atan2` (`00ec9760`, `cdecl`, y then x), the unconfirmed math function `00ec9610` (one
/// `double`) and the double the angles are scaled by (`010a4d90`).
const ATAN2: u32 = 0x00ec_9760;
const ANGLE_MATH_FUNCTION: u32 = 0x00ec_9610;
const ANGLE_SCALE: u32 = 0x010a_4d90;
/// The static camera's direction (`011f8eac`) and the discrete leaf level flag (`011f8b78`).
const CAMERA_DIRECTION: u32 = 0x011f_8eac;
const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;
/// The sentinel float (`0101_2054`).
const SENTINEL: u32 = 0x0101_2054;

/// The function names the try block reports under and the catch formats (the exe's C strings).
const NAME_INSTANCE_CONSTRUCTOR: u32 = 0x010a_4954;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;

/// The low word of an integer, as the exe stores a `WORD`.
#[allow(clippy::cast_possible_truncation)]
#[inline]
fn low16(value: u32) -> u16 {
    value as u16
}

/// A short as its word (the same bits).
#[inline]
fn unsigned16(value: i16) -> u16 {
    u16::from_ne_bytes(value.to_ne_bytes())
}

/// `FLD dword; FSTP dword`: a float copied through the x87 stack (a signalling NaN quieted).
#[inline]
fn copy_float(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}

/// `MOV` word copies.
#[inline]
fn copy_words(e: &mut Engine, to: u32, from: u32, count: u32) {
    for i in 0..count {
        let word = e.mem.u32(from.wrapping_add(4 * i));
        e.mem.set_u32(to.wrapping_add(4 * i), word);
    }
}

/// The bits an argument push of the float at `addr` (`FLD`, `FSTP [ESP]`) leaves.
#[inline]
fn pushed_float(e: &Engine, addr: u32) -> u32 {
    x87_quiet_bits(e.mem.u32(addr))
}

/// `SetError`'s formatted message: the format and its words formatted into a string in a local,
/// its text stored as the error and the string tidied.
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1c, |e, text| {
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

// Typed from 00b036d0
/// The `CSpeedTreeRT` instance constructor (a copy of `source`, unnamed in the engine map): copies
/// every member except the instance-data pointer (`+0x34`), registers `this` in the instance list
/// (`00b0ddc0`), copies the horizontal-billboard coordinates (0x30 bytes), counts one more
/// instance in the shared count, allocates a fresh `STreeInstanceData` (0x14 bytes: the parent
/// `source`, the source engine's position, the source's level of detail) and counts one more tree
/// in the all-trees static.
pub fn instance_constructor(e: &mut Engine, this: Ptr, source: Ptr) -> Ptr {
    let (to, from) = (this.addr(), source.addr());
    for offset in [0x00u32, 0x04, 0x08, 0x0c, 0x10, 0x14, 0x18] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
    // The four floats are copied through the x87 stack.
    for offset in [0x1cu32, 0x20, 0x24, 0x28] {
        copy_float(e, to.wrapping_add(offset), from.wrapping_add(offset));
    }
    for offset in [0x2cu32, 0x30, 0x38, 0x3c, 0x40] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
    for offset in [0x44u32, 0x45] {
        let byte = e.mem.u8(from.wrapping_add(offset));
        e.mem.set_u8(to.wrapping_add(offset), byte);
    }
    for offset in [0x48u32, 0x4c, 0x50] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
    let word = e.mem.u16(from.wrapping_add(0x54));
    e.mem.set_u16(to.wrapping_add(0x54), word);
    for offset in [0x58u32, 0x5c, 0x60] {
        let word = e.mem.u32(from.wrapping_add(offset));
        e.mem.set_u32(to.wrapping_add(offset), word);
    }
    let word = e.mem.u16(from.wrapping_add(0x64));
    e.mem.set_u16(to.wrapping_add(0x64), word);
    let word = e.mem.u32(from.wrapping_add(0x68));
    e.mem.set_u32(to.wrapping_add(0x68), word);
    for offset in [0x6cu32, 0x6d] {
        let byte = e.mem.u8(from.wrapping_add(offset));
        e.mem.set_u8(to.wrapping_add(offset), byte);
    }
    speedtree_try(e, NAME_INSTANCE_CONSTRUCTOR, |e| {
        let list = e.mem.u32(to.wrapping_add(INSTANCE_LIST));
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), to);
            e.call(INSTANCE_LIST_INSERT, &args![list, slot]);
        });
        e.call(
            MEMCPY,
            &args![to.wrapping_add(0x70), from.wrapping_add(0x70), 0x30u32],
        );
        let count = e.mem.u32(to.wrapping_add(INSTANCE_REF_COUNT));
        let total = e.mem.u32(count).wrapping_add(1);
        e.mem.set_u32(count, total);
        let block: Ptr = e.call(ALLOCATE, &args![MEMORY_MANAGER, 0x14u32]).ptr();
        if !block.is_null() {
            e.mem.set_u32(block.addr(), 0);
            e.mem.set_f32(block.addr().wrapping_add(0x0c), 0.0);
            e.mem.set_f32(block.addr().wrapping_add(8), 0.0);
            e.mem.set_f32(block.addr().wrapping_add(4), 0.0);
            e.mem.set_f32(block.addr().wrapping_add(0x10), 1.0);
        }
        e.mem.set_u32(to.wrapping_add(INSTANCE_DATA), block.addr());
        let data = e.mem.u32(to.wrapping_add(INSTANCE_DATA));
        e.mem.set_u32(data, source.addr());
        // The position is copied word by word from the source engine's `CIdvCamera` position.
        let engine = e.mem.u32(from);
        copy_words(e, data.wrapping_add(4), engine.wrapping_add(4), 3);
        let level = e.call(LOD_LEVEL, &args![source]).f32();
        let data = e.mem.u32(to.wrapping_add(INSTANCE_DATA));
        e.mem
            .set_u32(data.wrapping_add(0x10), x87_quiet_bits(level.to_bits()));
        let all = e.global::<u32>(ALL_REF_COUNT).wrapping_add(1);
        e.set_global(ALL_REF_COUNT, all);
    });
    this
}

/// The two angles of the stored camera direction (`011f8eac`, copied through the x87 stack) the
/// leaf geometry calls take: `atan2(y, x)` and the unconfirmed function of the z component, each
/// rounded to a float, times the scale double and rounded to a float; the second is negated.
/// Returns the bits of both floats.
fn camera_angles(e: &mut Engine) -> (u32, u32) {
    let scale: f64 = e.global(ANGLE_SCALE);
    let direction: [f32; 3] = std::array::from_fn(|i| {
        let offset = 4 * u32::try_from(i).unwrap();
        f32::from_bits(pushed_float(e, CAMERA_DIRECTION.wrapping_add(offset)))
    });
    let first = e
        .call(
            ATAN2,
            &args![f64::from(direction[1]), f64::from(direction[0])],
        )
        .f64();
    let first = x87_quiet(f32::from_bits(x87_store32(first)));
    let azimuth = x87_store32(x87_mul(f64::from(first), scale));
    let second = e
        .call(ANGLE_MATH_FUNCTION, &args![f64::from(direction[2])])
        .f64();
    let second = x87_quiet(f32::from_bits(x87_store32(second)));
    let scaled = f32::from_bits(x87_store32(x87_mul(f64::from(second), scale)));
    let elevation = x87_store32(-f64::from(scaled));
    (azimuth, elevation)
}

/// A call of the leaf geometry's `00b288f0` or `00b28e40` (`this` = the leaf geometry at `+8`):
/// the record `target`, a level, the two camera angles and the tree's `+0x24` float.
fn call_leaf_geometry(
    e: &mut Engine,
    tree: u32,
    function: u32,
    target: u32,
    level: u32,
    angles: (u32, u32),
) {
    let leaf_geometry = e.mem.u32(tree.wrapping_add(LEAF_GEOMETRY));
    let extra = pushed_float(e, tree.wrapping_add(LEAF_SIZE_INCREASE_FACTOR));
    e.call(
        function,
        &args![
            leaf_geometry,
            target,
            level,
            x87_quiet_bits(angles.0),
            x87_quiet_bits(angles.1),
            extra
        ],
    );
}

/// `GetTransitionValues` (`00b0c8d0`) with the tree's factor, exponent and target alpha.
fn transition_values(
    e: &mut Engine,
    tree: u32,
    lod: f32,
    count: u16,
    radius: f32,
    outputs: [u32; 4],
) {
    let factor = f32::from_bits(pushed_float(e, tree.wrapping_add(LEAF_TRANSITION_FACTOR)));
    let exponent = f32::from_bits(pushed_float(e, tree.wrapping_add(LEAF_LOD_CURVE_EXPONENT)));
    let alpha = f32::from(e.mem.u8(tree.wrapping_add(TARGET_ALPHA)));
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

/// `level != -1 && level < count` for a level word and the leaf level count.
fn level_in_range(level: i16, count: u16) -> bool {
    i32::from(level) != -1 && i32::from(level) < i32::from(count)
}

// Typed from 00b0bc00
/// The leaf geometry of the tree for a leaf level (unnamed in the engine map): asks the leaf
/// geometry (`00b288f0`, the record `out + 0x78`, the camera angles) for every leaf level in
/// turn, then, for a level of 0 or more, `00b28e40` for that level (the record valid, its alpha
/// at `+0x7C` the tree's target alpha, the second record `+0xB4` invalid); for a level of `-1`
/// by the leaf lod method (`+0x18`): 1 the two blended levels `GetTransitionValues` picks
/// (records `+0x78` and `+0xB4`, alphas `+0x7C` and `+0xB8`), 3 level 0 only, anything else
/// the discrete level of `00b08610`.
pub fn leaf_geometry(e: &mut Engine, this: Ptr, out: u32, level: i16) {
    let tree = this.addr();
    let levels = e.call(LEAF_LEVEL_COUNT, &args![this]).u16();
    let flag = e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) != 0;
    let total = low16(u32::from(levels).wrapping_add(u32::from(flag)));
    let angles = camera_angles(e);
    let mut index = 0u16;
    while u32::from(index) < u32::from(e.call(LEAF_LEVEL_COUNT, &args![this]).u16()) {
        call_leaf_geometry(
            e,
            tree,
            LEAF_GEOMETRY_SETUP,
            out.wrapping_add(0x78),
            u32::from(index),
            angles,
        );
        index = index.wrapping_add(1);
    }
    let alpha = f64::from(e.mem.u8(tree.wrapping_add(TARGET_ALPHA)));
    if i32::from(level) > -1 {
        call_leaf_geometry(
            e,
            tree,
            LEAF_GEOMETRY_LEVEL,
            out.wrapping_add(0x78),
            u32::from(unsigned16(level)),
            angles,
        );
        e.mem.set_u8(out.wrapping_add(0x78), 1);
        e.mem.set_u32(out.wrapping_add(0x7c), x87_store32(alpha));
        e.mem.set_u8(out.wrapping_add(0xb4), 0);
        return;
    }
    let method = e.mem.u32(tree.wrapping_add(LEAF_LOD_METHOD));
    if method == 1 {
        e.with_stack(0x10, |e, slots| {
            let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
            let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
            e.mem.set_u32(first_value, pushed_float(e, SENTINEL));
            e.mem.set_u32(second_value, pushed_float(e, SENTINEL));
            e.mem.set_u16(first_level, 0xffff);
            e.mem.set_u16(second_level, 0xffff);
            let current = e.call(LOD_LEVEL, &args![this]).f32();
            let radius = f32::from_bits(pushed_float(
                e,
                tree.wrapping_add(LEAF_LOD_TRANSITION_RADIUS),
            ));
            transition_values(
                e,
                tree,
                current,
                total,
                radius,
                [first_value, second_value, first_level, second_level],
            );
            let in_range = level_in_range(e.mem.i16(first_level), levels);
            e.mem.set_u8(out.wrapping_add(0x78), u8::from(in_range));
            if e.mem.u8(out.wrapping_add(0x78)) != 0 {
                let target = u32::from(e.mem.u16(first_level));
                call_leaf_geometry(
                    e,
                    tree,
                    LEAF_GEOMETRY_LEVEL,
                    out.wrapping_add(0x78),
                    target,
                    angles,
                );
                copy_float(e, out.wrapping_add(0x7c), first_value);
            }
            let in_range = level_in_range(e.mem.i16(second_level), levels);
            e.mem.set_u8(out.wrapping_add(0xb4), u8::from(in_range));
            if e.mem.u8(out.wrapping_add(0xb4)) != 0 {
                let target = u32::from(e.mem.u16(second_level));
                call_leaf_geometry(
                    e,
                    tree,
                    LEAF_GEOMETRY_LEVEL,
                    out.wrapping_add(0xb4),
                    target,
                    angles,
                );
                copy_float(e, out.wrapping_add(0xb8), second_value);
            }
        });
    } else if method == 3 {
        call_leaf_geometry(
            e,
            tree,
            LEAF_GEOMETRY_LEVEL,
            out.wrapping_add(0x78),
            0,
            angles,
        );
        e.mem.set_u8(out.wrapping_add(0x78), 1);
        e.mem.set_u32(out.wrapping_add(0x7c), x87_store32(alpha));
        e.mem.set_u8(out.wrapping_add(0xb4), 0);
    } else {
        let sentinel = f32::from_bits(pushed_float(e, SENTINEL));
        let discrete = e.call(DISCRETE_LEAF_LOD, &args![this, sentinel]).u16();
        if u32::from(discrete) < u32::from(e.call(LEAF_LEVEL_COUNT, &args![this]).u16()) {
            call_leaf_geometry(
                e,
                tree,
                LEAF_GEOMETRY_LEVEL,
                out.wrapping_add(0x78),
                u32::from(discrete),
                angles,
            );
            e.mem.set_u8(out.wrapping_add(0x78), 1);
            e.mem.set_u32(out.wrapping_add(0x7c), x87_store32(alpha));
        }
        e.mem.set_u8(out.wrapping_add(0xb4), 0);
    }
}
