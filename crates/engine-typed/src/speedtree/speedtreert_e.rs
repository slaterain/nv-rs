//! SpeedTreeRT's `CSpeedTreeRT` (the Xbox PDB unit `SpeedTree/speedtreert`), native, fifth group:
//! the parse-error base's deleting destructor, the transform of the collision shapes, and the
//! wind-strength, camera and frond-geometry entry points.
//!
//! The family runs on both thread kinds, so every float step goes through engine-core's x87
//! helpers in the exe's order, rounded at the running thread's precision, and a float copied
//! through the x87 stack is quieted.

use engine_core::cxx_exception::{caught_as, try_catch, Thrown, STD_EXCEPTION_NAME};
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, Engine};

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree).
const BRANCH_GEOMETRY: u32 = 0x04;
const LEAF_GEOMETRY: u32 = 0x08;
const WIND_ENGINE: u32 = 0x10;
const FROND_GEOMETRY: u32 = 0x60;

/// The statics: the camera position and direction, the camera's blend limits and blend, the
/// double zero and one, the angle scale, the blend's spread and base, and the double a
/// wind-strength argument equal to it means "the engine's own".
const CAMERA_POSITION: u32 = 0x011f_8e9c;
const CAMERA_DIRECTION: u32 = 0x011f_8eac;
const BLEND_LOW: u32 = 0x011a_d11c;
const BLEND_HIGH: u32 = 0x011a_d120;
const BLEND: u32 = 0x011a_d124;
const ZERO_DOUBLE: u32 = 0x0101_2060;
const ONE_DOUBLE: u32 = 0x0101_2070;
const ANGLE_SCALE: u32 = 0x010a_4d90;
const BLEND_SPREAD: u32 = 0x0102_3cd8;
const BLEND_BASE: u32 = 0x010a_4d88;
const WIND_SENTINEL: u32 = 0x0101_a6b0;

/// The addresses called: the string tidy, the exception destructor, the memory manager and its
/// deallocation, the collision iterator's constructor and comparison, the element iterator and
/// its step, the vector-times-matrix, the wind engine's strength setter, the tree's wind-method
/// getters, the leaf geometry's wind update, the tree notifier, the camera-direction setter, the
/// camera angle maths, the frond geometry's discrete level, the transition values and `SetError`.
const STRING_TIDY: u32 = 0x0044_a730;
const EXCEPTION_DESTRUCT: u32 = 0x00ec_79a1;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const DEALLOCATE: u32 = 0x00aa_4060;
const ITERATOR_CONSTRUCT: u32 = 0x00b1_0430;
const ITERATOR_EQUAL: u32 = 0x00b0_eca0;
const ELEMENT: u32 = 0x00b0_ebb0;
const ITERATOR_NEXT: u32 = 0x00b0_eb30;
const VECTOR_TIMES_MATRIX: u32 = 0x00b0_5000;
const SET_WIND_STRENGTH: u32 = 0x00b3_7470;
const BRANCH_WIND_METHOD: u32 = 0x00b0_76c0;
const FROND_WIND_METHOD: u32 = 0x00b0_78e0;
const LEAF_WIND_METHOD: u32 = 0x00b0_74f0;
const LEAF_WIND_UPDATE: u32 = 0x00b2_7820;
const NOTIFY_TREES: u32 = 0x00b0_8ec0;
const SET_CAMERA_DIRECTION: u32 = 0x00b2_7080;
const CAMERA_ANGLE_MATH: u32 = 0x00ec_9610;
const DISCRETE_FROND_LOD: u32 = 0x00b0_85a0;
const TRANSITION_VALUES: u32 = 0x00b0_c8d0;
const SET_ERROR: u32 = 0x00b0_9270;

/// The function names the try blocks report under (the exe's C strings) and the catch formats.
const NAME_SET_WIND_STRENGTH: u32 = 0x010a_4f54;
const NAME_SET_CAMERA: u32 = 0x010a_4d34;
const CAUGHT_FAILED_FORMAT: u32 = 0x010a_4920;
const CAUGHT_UNKNOWN_FORMAT: u32 = 0x010a_48f8;
/// `IdvFormatString` (`cdecl`, variadic: the string to fill, the format, the arguments).
const FORMAT_STRING: u32 = 0x00b1_8860;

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

/// `FLD dword`: the float at `at` as the x87 value.
#[inline]
fn ld(e: &Engine, at: u32) -> f64 {
    x87_load32(e.mem.u32(at))
}

/// A float in memory as the memory operand of an x87 arithmetic instruction.
#[inline]
fn m32(e: &Engine, at: u32) -> f64 {
    x87_m32(e.mem.u32(at))
}

/// `FSTP dword`: the x87 value rounded to the float at `at`.
#[inline]
fn fstp(e: &mut Engine, at: u32, value: f64) {
    e.mem.set_u32(at, x87_store32(value));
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

/// `FLD [dimension]; FMUL [factor]; FSTP [dimension]`.
fn scale_dimension(e: &mut Engine, dimension: u32, factor: u32) {
    let scaled = x87_mul(ld(e, dimension), m32(e, factor));
    fstp(e, dimension, scaled);
}

/// `SetError` by its address.
#[inline]
fn set_error(e: &mut Engine, message: u32) {
    e.call(SET_ERROR, &args![message]);
}

/// What every catch block of the exe's public functions ends with: the words formatted into a
/// local `std::string` (`IdvFormatString`), the text given to `SetError` and the string destroyed.
fn set_error_formatted(e: &mut Engine, format: &[u32]) {
    e.with_stack(0x1c, |e, text| {
        let mut words = vec![text.addr()];
        words.extend_from_slice(format);
        e.call(FORMAT_STRING, &words);
        let characters = if e.mem.u32(text.addr() + 0x18) >= 0x10 {
            e.mem.u32(text.addr() + 4)
        } else {
            text.addr() + 4
        };
        set_error(e, characters);
        e.call(STRING_TIDY, &args![text.addr(), 1u32, 0u32]);
    });
}

/// The two catch blocks of a public `CSpeedTreeRT` function, whose name is the C string `name`:
/// a `std::exception` reported with its `what()` (virtual `+4`), anything else as an unknown one.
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

// Typed from 00b09730
/// The scalar deleting destructor of the parse-error base (unnamed in the engine map): the vtable
/// `010a307c`, the message string destroyed, `std::exception`'s destructor, and the block freed
/// when bit 0 of `flags` is set. Returns `this`.
pub fn parse_error_deleting_destruct(e: &mut Engine, this: Ptr, flags: u32) -> Ptr {
    e.mem.set_u32(this.addr(), 0x010a_307c);
    e.call(
        STRING_TIDY,
        &args![this.addr().wrapping_add(0xC), 1u32, 0u32],
    );
    e.call(EXCEPTION_DESTRUCT, &args![this]);
    if flags & 1 != 0 {
        e.call(DEALLOCATE, &args![MEMORY_MANAGER, this]);
    }
    this
}

// Typed from 00b04db0
/// The transform of the tree's collision shapes by `matrix` (unnamed in the engine map): `this`
/// is the `SCollisionObjects` (a vector of `SShape` at `+0`). Each shape's position goes through
/// the vector-times-matrix `00b05000`; the dimensions are scaled by the matrix diagonal: type 0
/// scales the first by `m[0]`, type 1 the first two by `m[0]`, type 2 the three by `m[0]`,
/// `m[5]` and `m[10]`.
pub fn transform_collision_shapes(e: &mut Engine, this: Ptr, matrix: Ptr) {
    let vector = this.addr();
    let m = matrix.addr();
    // The two iterators (8 bytes each), the position (12) and the vector-times-matrix result slot
    // (12) are locals of the exe.
    e.with_stack(0x28, |e, frame| {
        let begin = Ptr::<()>::new(frame.addr());
        let end = frame.addr() + 8;
        let position = frame.addr() + 0x10;
        let slot = frame.addr() + 0x1C;
        let start = e.mem.u32(vector.wrapping_add(0x0C));
        e.call(ITERATOR_CONSTRUCT, &args![begin, start, this]);
        loop {
            let last = e.mem.u32(vector.wrapping_add(0x10));
            e.call(ITERATOR_CONSTRUCT, &args![end, last, this]);
            if e.call(ITERATOR_EQUAL, &args![begin, end]).bool() {
                break;
            }
            let for_z = e.call(ELEMENT, &args![begin]).u32();
            let for_y = e.call(ELEMENT, &args![begin]).u32();
            let for_x = e.call(ELEMENT, &args![begin]).u32();
            copy_float(e, position, for_x.wrapping_add(4));
            copy_float(e, position.wrapping_add(4), for_y.wrapping_add(8));
            copy_float(e, position.wrapping_add(8), for_z.wrapping_add(0xC));
            let moved = e
                .call(
                    VECTOR_TIMES_MATRIX,
                    &args![Ptr::<()>::new(position), Ptr::<()>::new(slot), matrix],
                )
                .u32();
            copy_words(e, position, moved, 3);
            for axis in 0..3u32 {
                let shape = e.call(ELEMENT, &args![begin]).u32();
                copy_float(
                    e,
                    shape.wrapping_add(4).wrapping_add(4 * axis),
                    position.wrapping_add(4 * axis),
                );
            }
            let shape = e.call(ELEMENT, &args![begin]).u32();
            if e.mem.u32(shape) == 0 {
                let shape = e.call(ELEMENT, &args![begin]).u32();
                scale_dimension(e, shape.wrapping_add(0x10), m);
            } else {
                let shape = e.call(ELEMENT, &args![begin]).u32();
                if e.mem.u32(shape) == 1 {
                    let shape = e.call(ELEMENT, &args![begin]).u32();
                    scale_dimension(e, shape.wrapping_add(0x10), m);
                    let shape = e.call(ELEMENT, &args![begin]).u32();
                    scale_dimension(e, shape.wrapping_add(0x14), m);
                } else {
                    let shape = e.call(ELEMENT, &args![begin]).u32();
                    if e.mem.u32(shape) == 2 {
                        let shape = e.call(ELEMENT, &args![begin]).u32();
                        scale_dimension(e, shape.wrapping_add(0x10), m);
                        let shape = e.call(ELEMENT, &args![begin]).u32();
                        scale_dimension(e, shape.wrapping_add(0x14), m.wrapping_add(0x14));
                        let shape = e.call(ELEMENT, &args![begin]).u32();
                        scale_dimension(e, shape.wrapping_add(0x18), m.wrapping_add(0x28));
                    }
                }
            }
            e.call(ITERATOR_NEXT, &args![begin]);
        }
    });
}

// Typed from 00b07b00
/// `CSpeedTreeRT::SetWindStrength` (Xbox PDB): with a strength of zero or more (a NaN is
/// rejected through `SetError`), a second and a third value equal to the double at `0101a6b0`
/// are replaced by the wind engine's `+4` and `+0` floats, the three go to the wind engine's
/// `00b37470` (the strength is the first), whose float result is kept; a branch or frond wind
/// method of 1 invalidates that geometry (`+0x12`), and the leaf geometry's `00b27820` runs
/// unless the leaf wind method is not 1 and the wind engine's rocking-leaves flag (`+0x14`)
/// is clear. Returns the engine's result (0 after an error).
pub fn set_wind_strength(e: &mut Engine, this: Ptr, strength: f32, second: f32, third: f32) -> f32 {
    let mut result = 0.0f32.to_bits();
    speedtree_try(e, NAME_SET_WIND_STRENGTH, |e| {
        let zero: f64 = e.global(ZERO_DOUBLE);
        if x87_load32(strength.to_bits()) >= zero {
            let sentinel: f64 = e.global(WIND_SENTINEL);
            let mut second = second.to_bits();
            let mut third = third.to_bits();
            if x87_load32(second) == sentinel {
                let wind = e.mem.u32(this.addr().wrapping_add(WIND_ENGINE));
                second = pushed_float(e, wind.wrapping_add(4));
            }
            if x87_load32(third) == sentinel {
                let wind = e.mem.u32(this.addr().wrapping_add(WIND_ENGINE));
                third = pushed_float(e, wind);
            }
            let wind = e.mem.u32(this.addr().wrapping_add(WIND_ENGINE));
            let value = e
                .call(
                    SET_WIND_STRENGTH,
                    &args![
                        wind,
                        x87_quiet_bits(strength.to_bits()),
                        x87_quiet_bits(second),
                        x87_quiet_bits(third)
                    ],
                )
                .f32();
            result = x87_quiet_bits(value.to_bits());
            if e.call(BRANCH_WIND_METHOD, &args![this]).u32() == 1 {
                let geometry = e.mem.u32(this.addr().wrapping_add(BRANCH_GEOMETRY));
                if geometry != 0 {
                    e.mem.set_u8(geometry.wrapping_add(0x12), 0);
                }
            }
            if e.call(FROND_WIND_METHOD, &args![this]).u32() == 1 {
                let geometry = e.mem.u32(this.addr().wrapping_add(FROND_GEOMETRY));
                if geometry != 0 {
                    e.mem.set_u8(geometry.wrapping_add(0x12), 0);
                }
            }
            let rocking = {
                let wind = e.mem.u32(this.addr().wrapping_add(WIND_ENGINE));
                e.mem.u8(wind.wrapping_add(0x14)) != 0
            };
            if e.call(LEAF_WIND_METHOD, &args![this]).u32() == 1 || rocking {
                let leaf_geometry = e.mem.u32(this.addr().wrapping_add(LEAF_GEOMETRY));
                e.call(LEAF_WIND_UPDATE, &args![leaf_geometry]);
            }
        } else {
            set_error(e, 0x010a_4f74);
        }
    });
    f32::from_bits(result)
}

// Typed from 00b06c10
/// `CSpeedTreeRT::SetCamera` (Xbox PDB), a static function (`cdecl`): `position` and `direction`
/// are each three floats (either null reports through `SetError`). When either differs from the
/// stored camera (`011f8e9c`, `011f8eac`; a NaN never equals) the new values are stored, the
/// camera-dependent state is refreshed (`00b08ec0(1)`, the direction handed to `00b27080`,
/// `00b08ec0(1)` again) and the blend `011ad124` is recomputed: the direction's z through the
/// math function `00ec9610` times the double at `010a4d90` is a pitch angle,
/// `t = 1 - (angle - [011ad11c]) / ([011ad120] - [011ad11c])` is clamped to 0..1 (a NaN is kept),
/// and the blend is `t * ([01023cd8] - [010a4d88]) + [010a4d88]`.
pub fn set_camera(e: &mut Engine, position: u32, direction: u32) {
    speedtree_try(e, NAME_SET_CAMERA, |e| {
        if position != 0 && direction != 0 {
            // The locals of the exe: the stored position and direction (12 bytes each), the new
            // position and direction, and a scratch copy of the direction.
            e.with_stack(0x3C, |e, frame| {
                let base = frame.addr();
                let (old_position, old_direction) = (base, base + 0xC);
                let (new_position, new_direction) = (base + 0x18, base + 0x24);
                let scratch = base + 0x30;
                copy_words(e, old_position, CAMERA_POSITION, 3);
                copy_words(e, old_direction, CAMERA_DIRECTION, 3);
                for axis in 0..3u32 {
                    copy_float(
                        e,
                        new_position.wrapping_add(4 * axis),
                        position.wrapping_add(4 * axis),
                    );
                    copy_float(
                        e,
                        new_direction.wrapping_add(4 * axis),
                        direction.wrapping_add(4 * axis),
                    );
                }
                let differs = |e: &Engine, new: u32, old: u32| {
                    (0..3u32).any(|axis| ld(e, new + 4 * axis) != ld(e, old + 4 * axis))
                };
                if differs(e, new_position, old_position)
                    || differs(e, new_direction, old_direction)
                {
                    copy_words(e, CAMERA_POSITION, new_position, 3);
                    copy_words(e, CAMERA_DIRECTION, new_direction, 3);
                    e.call(NOTIFY_TREES, &args![1u32]);
                    e.call(SET_CAMERA_DIRECTION, &args![new_direction]);
                    e.call(NOTIFY_TREES, &args![1u32]);
                    copy_float(e, scratch, new_direction);
                    copy_float(e, scratch + 4, new_direction + 4);
                    copy_float(e, scratch + 8, new_direction + 8);
                    // The `[2]` element of the copy: the direction's z through the math function.
                    let z = ld(e, scratch + 8);
                    let result = e.call(CAMERA_ANGLE_MATH, &args![z]).f64();
                    let rounded = f64::from(x87_quiet(f32::from_bits(x87_store32(result))));
                    let divisor: f64 = e.global(ANGLE_SCALE);
                    let angle = x87_store32(x87_mul(rounded, divisor));
                    let low = ld(e, BLEND_LOW);
                    let span = x87_sub(m32(e, BLEND_HIGH), low);
                    let offset = x87_sub(x87_m32(angle), low);
                    let mut blend = f64::from(f32::from_bits(x87_store32(x87_sub(
                        1.0,
                        x87_div(offset, span),
                    ))));
                    let zero: f64 = e.global(ZERO_DOUBLE);
                    // `FCOMP`, then a parity test of C0|C2: only a value below zero is replaced.
                    if blend < zero {
                        blend = 0.0;
                    }
                    let one: f64 = e.global(ONE_DOUBLE);
                    if blend > one {
                        blend = 1.0;
                    }
                    let spread = x87_sub(m32(e, BLEND_SPREAD), ld(e, BLEND_BASE));
                    let scaled = x87_add(x87_mul(blend, spread), m32(e, BLEND_BASE));
                    fstp(e, BLEND, scaled);
                }
            });
        } else {
            set_error(e, 0x010a_4d4c);
        }
    });
}

// Typed from 00b0b920
/// `CSpeedTreeRT::GetFrondGeometry` (Xbox PDB): fills the frond part (`+0x3C` into the record
/// `out`) for the level `lod` (`-1`: the discrete frond level of the current level of detail);
/// without a frond geometry reports through `SetError`.
pub fn get_frond_geometry(e: &mut Engine, this: Ptr, out: u32, lod: i16) {
    if e.mem.u32(this.addr().wrapping_add(FROND_GEOMETRY)) != 0 {
        fill_frond_geometry_record(e, this, out.wrapping_add(0x3C), lod);
    } else {
        set_error(e, 0x010a_5408);
    }
}

/// The shared record fill of `GetFrondGeometry`: the vertex count (the coordinate vector's floats
/// over 3), the nine front-of-vector getters, the level, the strip count, the strip lengths, the
/// first strip and the blend alpha.
fn fill_frond_geometry_record(e: &mut Engine, this: Ptr, base: u32, lod: i16) {
    let tree = this.addr();
    let geometry = |e: &Engine| e.mem.u32(tree.wrapping_add(FROND_GEOMETRY));
    let coords = geometry(e).wrapping_add(0x88);
    let floats = signed(
        e.mem
            .u32(coords.wrapping_add(0x10))
            .wrapping_sub(e.mem.u32(coords.wrapping_add(0x0C))),
    ) >> 2;
    e.mem
        .set_u16(base.wrapping_add(0x10), low16(unsigned(floats) / 3));
    let getters: [(u32, u32); 9] = [
        (0x14, 0x00b0_b4b0),
        (0x24, 0x00b0_b530),
        (0x18, 0x00b0_b5b0),
        (0x1C, 0x00b0_b630),
        (0x20, 0x00b0_b6b0),
        (0x28, 0x00b0_b730),
        (0x2C, 0x00b0_b7b0),
        (0x30, 0x00b0_b830),
        (0x34, 0x00b0_b8b0),
    ];
    for (offset, getter) in getters {
        let pointer = geometry(e);
        let value = e.call(getter, &args![pointer]).u32();
        e.mem.set_u32(base.wrapping_add(offset), value);
    }
    let level = if lod == -1 {
        let sentinel = f32::from_bits(pushed_float(e, 0x0101_2054));
        signed16(e.call(DISCRETE_FROND_LOD, &args![this, sentinel]).u16())
    } else {
        lod
    };
    e.mem.set_i32(base, i32::from(level));
    let pointer = geometry(e);
    let strips = e.call(0x00b0_a9a0, &args![pointer, level]).u16();
    e.mem.set_u16(base.wrapping_add(4), strips);
    let pointer = geometry(e);
    let lengths = e.call(0x00b0_aa20, &args![pointer, level]).u32();
    e.mem.set_u32(base.wrapping_add(8), lengths);
    let pointer = geometry(e);
    let first = e
        .call(0x00b3_0730, &args![pointer, unsigned16(level)])
        .u32();
    e.mem.set_u32(base.wrapping_add(0xC), first);
    let alpha = e.mem.u8(tree.wrapping_add(0x44));
    if e.mem.u8(0x011f_8b78) != 0 {
        let count = low16(u32::from(e.call(0x00b0_8710, &args![this]).u16()).wrapping_add(1));
        e.with_stack(0x10, |e, slots| {
            let first_value = slots.addr();
            let second_value = slots.addr() + 4;
            let first_level = slots.addr() + 8;
            let second_level = slots.addr() + 10;
            e.mem.set_u32(first_value, pushed_float(e, 0x0101_2054));
            e.mem.set_u32(second_value, pushed_float(e, 0x0101_2054));
            e.mem.set_u16(first_level, 0xFFFF);
            e.mem.set_u16(second_level, 0xFFFF);
            let current = e.call(0x00b0_8440, &args![this]).f32();
            let radius = f32::from_bits(pushed_float(e, tree.wrapping_add(0x1C)));
            let factor = f32::from_bits(pushed_float(e, tree.wrapping_add(0x28)));
            let exponent = f32::from_bits(pushed_float(e, tree.wrapping_add(0x20)));
            let target_alpha = f32::from(e.mem.u8(tree.wrapping_add(0x44)));
            e.call(
                TRANSITION_VALUES,
                &args![
                    current,
                    u32::from(count),
                    radius,
                    factor,
                    exponent,
                    target_alpha,
                    first_value,
                    second_value,
                    first_level,
                    second_level
                ],
            );
            let transition_level = i32::from(e.mem.i16(first_level));
            if transition_level == i32::from(count) - 2 {
                copy_float(e, base.wrapping_add(0x38), first_value);
            } else if transition_level == i32::from(count) - 1 {
                e.mem
                    .set_u32(base.wrapping_add(0x38), pushed_float(e, 0x0102_3cd8));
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
