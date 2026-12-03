//! The Xbox PDB source unit `SpeedTree/speedtreert`, subsystem `SpeedTree`, second group: the
//! indexed geometry's first wind matrix index, the leaf and billboard parts of the geometry record,
//! the 360-degree billboard, the leaf geometry for a level of detail and `GetTransitionValues`.
//!
//! The family runs on both thread kinds, so every float step goes through engine-core's x87
//! helpers in the exe's order, rounded at the running thread's precision, and a float copied
//! through the x87 stack is quieted.

use super::FAMILY;
use engine_core::ptr::Ptr;
use engine_core::x87::{
    x87_add, x87_div, x87_load32, x87_m32, x87_mul, x87_quiet, x87_quiet_bits, x87_store32, x87_sub,
};
use engine_core::{args, typed_call, Engine};

/// The C runtime's `_ftl2` (`cdecl`, one double), `fabs` (one double) and `pow` (base, exponent).
const FTOL: u32 = 0x00ec_62c0;
const ABSOLUTE_VALUE: u32 = 0x00ec_6cde;
const POW: u32 = 0x00ec_9ac0;
/// `atan2` (`cdecl`, y then x) and the unconfirmed math function of one double, and the double the
/// angles are scaled by.
const ATAN2: u32 = 0x00ec_9760;
const ANGLE_MATH_FUNCTION: u32 = 0x00ec_9610;
const ANGLE_SCALE: u32 = 0x010a_4d90;

/// The leaf level count (`00b08710`), the current level of detail (`00b08440`) and the discrete
/// leaf level (`00b08610`).
const LEAF_LEVELS: u32 = 0x00b0_8710;
const LOD_LEVEL: u32 = 0x00b0_8440;
const DISCRETE_LEAF_LEVEL: u32 = 0x00b0_8610;
const LEAF_GEOMETRY_LEVEL: u32 = 0x00b2_8e40;
/// `_invalid_parameter_noinfo`.
const INVALID_PARAMETER: u32 = 0x00ec_7c56;

/// The statics and constants: the discrete leaf level flag, the camera direction, the sentinel
/// float, zero, half, the transition denominators, the full turn, the 255 floats and the
/// horizontal billboard alpha.
const DISCRETE_LEAF_LOD_FLAG: u32 = 0x011f_8b78;
const CAMERA_DIRECTION: u32 = 0x011f_8eac;
const SENTINEL: u32 = 0x0101_2054;
const ZERO: u32 = 0x0101_2060;
const HALF: u32 = 0x0101_1588;
const TRANSITION_SPAN: u32 = 0x0101_1590;
const FULL_TURN: u32 = 0x0103_c348;
const NEGATIVE_ONE: u32 = 0x0101_a6b0;
const ALPHA_MAX: u32 = 0x0101_e568;
const ONE_255_FLOAT: u32 = 0x0102_3cd8;
const HORIZONTAL_ALPHA: u32 = 0x011a_d124;

/// `CSpeedTreeRT`'s fields read here (Xbox PDB; the PC offsets agree).
const LEAF_GEOMETRY: u32 = 0x08;
const SIMPLE_BILLBOARD: u32 = 0x14;
const LEAF_LOD_METHOD: u32 = 0x18;
const LEAF_LOD_TRANSITION_RADIUS: u32 = 0x1c;
const LEAF_LOD_CURVE_EXPONENT: u32 = 0x20;
const LEAF_SIZE_INCREASE_FACTOR: u32 = 0x24;
const LEAF_TRANSITION_FACTOR: u32 = 0x28;
const TREE_SIZES: u32 = 0x40;
const TARGET_ALPHA: u32 = 0x44;
const EMBEDDED_TEX_COORDS: u32 = 0x4c;
const NUM_360_BILLBOARDS: u32 = 0x54;
const HORIZONTAL_BILLBOARD: u32 = 0x6d;
const HORIZONTAL_COORDS: u32 = 0x70;

/// `std::vector` fields.
const FIRST: u32 = 0x0c;
const LAST: u32 = 0x10;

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

/// `FLD dword`: the x87 value after loading the float at `addr`.
#[inline]
fn ld(e: &Engine, addr: u32) -> f64 {
    x87_load32(e.mem.u32(addr))
}

/// A `float` memory operand of an x87 arithmetic instruction.
#[inline]
fn operand(e: &Engine, addr: u32) -> f64 {
    x87_m32(e.mem.u32(addr))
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

/// `_ftol2` of an x87 value (the crt family's), the translation's call.
#[inline]
fn ftol(e: &mut Engine, value: f64) -> i32 {
    e.call(FTOL, &args![value]).i32()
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

// Typed from 00b0b8b0
/// The first wind matrix index of an indexed geometry (`this`; unnamed in the engine map): the
/// first element of its byte vector at `+0x178` (`m_vWindMatrixIndices`), or null when it is
/// empty.
pub fn wind_matrix_indices(e: &mut Engine, this: Ptr) -> u32 {
    vector_front_or_null(e, this.addr().wrapping_add(0x178), 0)
}

/// `pow(1 - t, exponent) * (255 - alpha) + alpha` as `GetTransitionValues` forms a blend alpha
/// (`t` the float's bits); returns the float's bits.
fn blend_alpha(e: &mut Engine, t: u32, exponent: f32, alpha: f32) -> u32 {
    let base = x87_store32(x87_sub(1.0, x87_load32(t)));
    let power = e
        .call(
            POW,
            &args![
                f64::from(f32::from_bits(base)),
                x87_load32(exponent.to_bits())
            ],
        )
        .f64();
    let power = x87_store32(power);
    let full = x87_sub(operand(e, ONE_255_FLOAT), x87_load32(alpha.to_bits()));
    x87_store32(x87_add(
        x87_mul(x87_load32(power), full),
        x87_m32(alpha.to_bits()),
    ))
}

// Typed from 00b0c8d0
/// `CSpeedTreeRT::GetTransitionValues` (Xbox PDB), a static function (`cdecl`): from the
/// level-of-detail float `lod` (0 to 1, `1 - lod` counting up through the levels), the number of
/// levels `count`, the transition `radius`, `factor` and `exponent` and the tree's `alpha`
/// it finds the two levels to show and their blend alphas. `h = 1 / count`; `r = (1 - lod) / h`
/// is rounded to the nearest level `k`; `d = (1 - lod) - k * h` is its offset. At either end of
/// the range (`k` of 0 or `count`) or beyond the radius (`|d|` above it) the nearest level
/// alone is shown (`first_level` the level, capped at `count - 1`, `first_value` the alpha,
/// `second_value` 255 and `second_level` `-1`); otherwise two levels blend: `u = 1 - (radius -
/// d) / (radius * [01011590])`, `w = 1 - (u - factor) / (1 - factor)` and `x = u / (1 - factor)`
/// (both capped at 1 from above, a NaN becoming 1) give the levels `k - 1` and `k` the alphas
/// `pow(1 - w, exponent) * (255 - alpha) + alpha` and `pow(1 - x, exponent) * (255 - alpha) +
/// alpha`.
#[allow(clippy::too_many_arguments)]
pub fn get_transition_values(
    e: &mut Engine,
    lod: f32,
    count: u32,
    radius: f32,
    factor: f32,
    exponent: f32,
    alpha: f32,
    first_value: u32,
    second_value: u32,
    first_level: u32,
    second_level: u32,
) {
    let levels = u32::from(low16(count));
    let lod_value = x87_load32(lod.to_bits());
    let step = x87_store32(x87_div(1.0, f64::from(levels)));
    let ratio = x87_store32(x87_div(x87_sub(1.0, lod_value), x87_load32(step)));
    let mut nearest = ftol(e, x87_load32(ratio));
    let fraction = x87_store32(x87_sub(x87_m32(ratio), f64::from(nearest)));
    let half: f64 = e.global(HALF);
    if x87_load32(fraction) >= half {
        nearest = nearest.wrapping_add(1);
    }
    let level = low16(unsigned(nearest));
    let offset = x87_store32(x87_sub(
        x87_sub(1.0, lod_value),
        x87_mul(f64::from(level), x87_m32(step)),
    ));
    if level != 0 && u32::from(level) != levels {
        let distance = e
            .call(ABSOLUTE_VALUE, &args![f64::from(f32::from_bits(offset))])
            .f64();
        let distance = x87_store32(distance);
        // `FCOMPP`: the single-level path is taken when the radius is below the distance.
        let beyond_radius = x87_load32(radius.to_bits()) < x87_load32(distance);
        if !beyond_radius {
            // Two levels blend.
            let numerator = x87_sub(x87_load32(radius.to_bits()), x87_m32(offset));
            let denominator = x87_mul(
                x87_load32(radius.to_bits()),
                e.global::<f64>(TRANSITION_SPAN),
            );
            let u = x87_store32(x87_sub(1.0, x87_div(numerator, denominator)));
            let one_minus_factor = x87_sub(1.0, x87_load32(factor.to_bits()));
            let w = x87_store32(x87_sub(
                1.0,
                x87_div(
                    x87_sub(x87_load32(u), x87_m32(factor.to_bits())),
                    one_minus_factor,
                ),
            ));
            let w = if x87_load32(w) < 1.0 {
                w
            } else {
                1.0f32.to_bits()
            };
            e.mem
                .set_u16(first_level, low16(u32::from(level).wrapping_sub(1)));
            let blend_first = blend_alpha(e, w, exponent, alpha);
            e.mem.set_u32(first_value, blend_first);
            let x = x87_store32(x87_div(
                x87_load32(u),
                x87_sub(1.0, x87_load32(factor.to_bits())),
            ));
            let x = if x87_load32(x) < 1.0 {
                x
            } else {
                1.0f32.to_bits()
            };
            e.mem.set_u16(second_level, level);
            let blend_second = blend_alpha(e, x, exponent, alpha);
            e.mem.set_u32(second_value, blend_second);
            return;
        }
    }
    // One level alone.
    e.mem.set_u32(first_value, x87_quiet_bits(alpha.to_bits()));
    let scaled = x87_mul(x87_sub(1.0, lod_value), f64::from(levels as i32));
    let chosen = low16(unsigned(ftol(e, scaled)));
    let last = low16(levels.wrapping_sub(1));
    let capped = if i32::from(signed16(chosen)) < i32::from(signed16(last)) {
        chosen
    } else {
        last
    };
    e.mem.set_u16(first_level, capped);
    e.mem.set_u32(second_value, pushed_float(e, ONE_255_FLOAT));
    e.mem.set_u16(second_level, 0xffff);
}

/// `GetTransitionValues` with the tree's factor, exponent and target alpha.
fn tree_transition_values(
    e: &mut Engine,
    this: Ptr,
    lod: f32,
    count: u16,
    radius: f32,
    outputs: [u32; 4],
) {
    let base = this.addr();
    let factor = f32::from_bits(pushed_float(e, base.wrapping_add(LEAF_TRANSITION_FACTOR)));
    let exponent = f32::from_bits(pushed_float(e, base.wrapping_add(LEAF_LOD_CURVE_EXPONENT)));
    let alpha = f32::from(e.mem.u8(base.wrapping_add(TARGET_ALPHA)));
    typed_call!(
        FAMILY,
        0x00b0_c8d0,
        get_transition_values(
            e,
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
        )
    );
}

/// The two angles of the stored camera direction the leaf geometry calls take: `atan2(y, x)` and
/// the unconfirmed function of the z component, each rounded to a float, times the scale double
/// and rounded to a float; the second is negated. Returns the bits of both floats.
fn camera_angles(e: &mut Engine) -> (u32, u32) {
    let scale: f64 = e.global(ANGLE_SCALE);
    let direction: [f32; 3] = std::array::from_fn(|i| {
        f32::from_bits(pushed_float(
            e,
            CAMERA_DIRECTION + 4 * u32::try_from(i).unwrap(),
        ))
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

/// A call of the leaf geometry's setup or per-level function (`this` = the leaf geometry at `+8`):
/// the record `target`, a level, the two camera angles and the tree's `+0x24` float.
fn call_leaf_geometry(
    e: &mut Engine,
    this: Ptr,
    function: u32,
    target: u32,
    level: u32,
    angles: (u32, u32),
) {
    let leaf_geometry = e.mem.u32(this.addr().wrapping_add(LEAF_GEOMETRY));
    let extra = pushed_float(e, this.addr().wrapping_add(LEAF_SIZE_INCREASE_FACTOR));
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

/// `level != -1 && level < count` for a level word and the leaf level count.
fn level_in_range(level: i16, count: u16) -> bool {
    i32::from(level) != -1 && i32::from(level) < i32::from(count)
}

// Typed from 00b0ad00
/// The leaf geometry of the tree for a level-of-detail float (unnamed in the engine map; `lod`
/// below zero ends the function after the first part). `GetTransitionValues` picks the two
/// neighbouring leaf levels and their blend alphas; with the discrete flag (`011f8b78`) the
/// record's `+0xFC` alpha is the blend of the top level and `+0xF0` says whether it is not
/// `-1`; `+0x38` is the tree's target alpha or the top levels' blend. Then, by the leaf lod
/// method (`+0x18`): 1 asks the leaf geometry (`00b28e40`) for both levels (records at `+0x78`
/// and `+0xB4`, their alphas at `+0x7C` and `+0xB8`, their valid bytes), 3 for level 0 only,
/// anything else for the discrete level of `00b08610`.
pub fn leaf_geometry_for_lod(e: &mut Engine, this: Ptr, out: u32, lod: f32) {
    let levels = e.call(LEAF_LEVELS, &args![this]).u16();
    let flag = e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) != 0;
    let total = low16(u32::from(levels) + u32::from(flag));
    e.with_stack(0x10, |e, slots| {
        let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
        let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
        e.mem.set_u32(first_value, pushed_float(e, SENTINEL));
        e.mem.set_u32(second_value, pushed_float(e, SENTINEL));
        e.mem.set_u16(first_level, 0xffff);
        e.mem.set_u16(second_level, 0xffff);
        let radius = f32::from_bits(pushed_float(
            e,
            this.addr().wrapping_add(LEAF_LOD_TRANSITION_RADIUS),
        ));
        tree_transition_values(
            e,
            this,
            f32::from_bits(x87_quiet_bits(lod.to_bits())),
            total,
            radius,
            [first_value, second_value, first_level, second_level],
        );
        let top = i32::from(total) - 1;
        if flag {
            e.mem.set_u32(out + 0xFC, pushed_float(e, SENTINEL));
            if i32::from(e.mem.i16(first_level)) == top {
                copy_float(e, out + 0xFC, first_value);
            } else if i32::from(e.mem.i16(second_level)) == top {
                copy_float(e, out + 0xFC, second_value);
            }
            let sentinel: f64 = e.global(NEGATIVE_ONE);
            let different = ld(e, out + 0xFC) != sentinel;
            e.mem.set_u8(out + 0xF0, u8::from(different));
        } else {
            e.mem.set_u8(out + 0xF0, 0);
        }
        let zero: f64 = e.global(ZERO);
        let below_zero = x87_load32(lod.to_bits()) < zero;
        if below_zero {
            return;
        }
        let alpha = f64::from(e.mem.u8(this.addr().wrapping_add(TARGET_ALPHA)));
        if flag {
            if i32::from(e.mem.i16(first_level)) == top - 1 {
                copy_float(e, out + 0x38, first_value);
            } else if i32::from(e.mem.i16(first_level)) == top {
                e.mem.set_u32(out + 0x38, pushed_float(e, ONE_255_FLOAT));
            } else {
                e.mem.set_u32(out + 0x38, x87_store32(alpha));
            }
        } else {
            e.mem.set_u32(out + 0x38, x87_store32(alpha));
        }
        let angles = camera_angles(e);
        let method = e.mem.u32(this.addr().wrapping_add(LEAF_LOD_METHOD));
        let alpha_bits = x87_store32(alpha);
        if method == 1 {
            call_leaf_geometry(e, this, LEAF_GEOMETRY_LEVEL, out + 0x78, 0, angles);
            let in_range = level_in_range(e.mem.i16(first_level), levels);
            e.mem.set_u8(out + 0x78, u8::from(in_range));
            if e.mem.u8(out + 0x78) != 0 {
                let level = u32::from(e.mem.u16(first_level));
                call_leaf_geometry(e, this, LEAF_GEOMETRY_LEVEL, out + 0x78, level, angles);
                copy_float(e, out + 0x7C, first_value);
            }
            let in_range = level_in_range(e.mem.i16(second_level), levels);
            e.mem.set_u8(out + 0xB4, u8::from(in_range));
            if e.mem.u8(out + 0xB4) != 0 {
                let level = u32::from(e.mem.u16(second_level));
                call_leaf_geometry(e, this, LEAF_GEOMETRY_LEVEL, out + 0xB4, level, angles);
                copy_float(e, out + 0xB8, second_value);
            }
        } else if method == 3 {
            call_leaf_geometry(e, this, LEAF_GEOMETRY_LEVEL, out + 0x78, 0, angles);
            e.mem.set_u8(out + 0x78, 1);
            e.mem.set_u32(out + 0x7C, alpha_bits);
            e.mem.set_u8(out + 0xB4, 0);
        } else {
            let sentinel = f32::from_bits(pushed_float(e, SENTINEL));
            let level = e.call(DISCRETE_LEAF_LEVEL, &args![this, sentinel]).u16();
            if u32::from(level) < u32::from(e.call(LEAF_LEVELS, &args![this]).u16()) {
                call_leaf_geometry(
                    e,
                    this,
                    LEAF_GEOMETRY_LEVEL,
                    out + 0x78,
                    u32::from(level),
                    angles,
                );
                e.mem.set_u8(out + 0x78, 1);
                e.mem.set_u32(out + 0x7C, alpha_bits);
            }
            e.mem.set_u8(out + 0xB4, 0);
        }
    });
}

// Typed from 00b0c4f0
/// The billboard part of the geometry record `out` (unnamed in the engine map). Without the
/// discrete flag (`011f8b78`) the record's valid bytes (`+0xF0`, `+0x104`, `+0x118`) are cleared.
/// With it, `GetTransitionValues` gives the blend of the top level (`+0xFC`; `+0xF0` says it is
/// not `-1`), `+0xF8` the simple billboard's vertices (`00b0c780` with the tree sizes' `+0x18`
/// and `+0x14` floats) and `+0xF4` the embedded billboard texture coordinates; `+0x118` and
/// `+0x11C` to `+0x124` describe the horizontal billboard when the tree has one (`+0x6D`).
pub fn billboard_geometry(e: &mut Engine, this: Ptr, out: u32) {
    if e.global::<u8>(DISCRETE_LEAF_LOD_FLAG) == 0 {
        e.mem.set_u8(out + 0xF0, 0);
        e.mem.set_u8(out + 0x104, 0);
        e.mem.set_u8(out + 0x118, 0);
        return;
    }
    let total = low16(u32::from(e.call(LEAF_LEVELS, &args![this]).u16()) + 1);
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
            this.addr().wrapping_add(LEAF_LOD_TRANSITION_RADIUS),
        ));
        tree_transition_values(
            e,
            this,
            current,
            total,
            radius,
            [first_value, second_value, first_level, second_level],
        );
        let top = i32::from(total) - 1;
        e.mem.set_u32(out + 0xFC, pushed_float(e, SENTINEL));
        if i32::from(e.mem.i16(first_level)) == top {
            copy_float(e, out + 0xFC, first_value);
        } else if i32::from(e.mem.i16(second_level)) == top {
            copy_float(e, out + 0xFC, second_value);
        }
        let sentinel: f64 = e.global(NEGATIVE_ONE);
        let different = ld(e, out + 0xFC) != sentinel;
        e.mem.set_u8(out + 0xF0, u8::from(different));
        e.mem.set_u16(out + 0x100, 0);
        if e.mem.u8(out + 0xF0) != 0 {
            let sizes = e.mem.u32(this.addr().wrapping_add(TREE_SIZES));
            let (width, length) = (
                f32::from_bits(pushed_float(e, sizes.wrapping_add(0x14))),
                f32::from_bits(pushed_float(e, sizes.wrapping_add(0x18))),
            );
            let billboard = e.mem.u32(this.addr().wrapping_add(SIMPLE_BILLBOARD));
            let vertices = e.call(0x00b0_c780, &args![billboard, length, width]).u32();
            e.mem.set_u32(out + 0xF8, vertices);
            let embedded = e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS));
            if embedded != 0 {
                let coords = e.mem.u32(embedded.wrapping_add(0xC));
                e.mem.set_u32(out + 0xF4, coords);
            } else {
                e.mem.set_u32(out + 0xF4, 0);
            }
        }
        e.mem.set_u8(out + 0x104, 0);
        e.mem.set_u16(out + 0x114, 0);
        if e.mem.u8(this.addr().wrapping_add(HORIZONTAL_BILLBOARD)) != 0 {
            e.mem
                .set_u32(out + 0x120, this.addr().wrapping_add(HORIZONTAL_COORDS));
            let embedded = e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS));
            if embedded != 0 {
                let coords = e.mem.u32(embedded.wrapping_add(0xC));
                let billboards = e.mem.u32(embedded.wrapping_add(8));
                let last = billboards
                    .wrapping_mul(8)
                    .wrapping_sub(8)
                    .wrapping_mul(4)
                    .wrapping_add(coords);
                e.mem.set_u32(out + 0x11C, last);
            } else {
                e.mem.set_u32(out + 0x11C, 0);
            }
            copy_float(e, out + 0x124, out + 0xFC);
            let zero: f64 = e.global(ZERO);
            let valid = ld(e, out + 0x124) >= zero;
            e.mem.set_u8(out + 0x118, u8::from(valid));
            copy_float(e, out + 0x124, HORIZONTAL_ALPHA);
        } else {
            e.mem.set_u8(out + 0x118, 0);
        }
        e.mem.set_u16(out + 0x128, 0);
    });
}

// Typed from 00b0c050
/// The 360-degree billboard part of the geometry record `out` (unnamed in the engine map): the
/// plain billboard part first (`00b0c4f0`); when that is valid and the tree has 360-degree
/// billboards (`+0x54`), the camera's azimuth (`00b0c470` of the negated direction, wrapped by
/// adding `[0103c348]` when below zero) picks the two neighbouring billboard images
/// (`GetTransitionValues` with the blend `a * (1 - 2h) + h`, `h = [01011588] / count`), the
/// levels are reversed and wrapped, and the record gets their texture coordinates (`+0xF4`,
/// `+0x108` from `+0xC` of the embedded coordinates), blend alphas (`+0xFC`, `+0x110`),
/// levels (`+0x100`, `+0x114`) and valid bytes (`+0x104`); with bit 5 of `flags` only the
/// nearer image is kept.
pub fn billboard_geometry_360(e: &mut Engine, this: Ptr, out: u32, flags: u32) {
    typed_call!(FAMILY, 0x00b0_c4f0, billboard_geometry(e, this, out));
    if e.mem.u8(out + 0xF0) == 0 {
        return;
    }
    let count = e.mem.u16(this.addr().wrapping_add(NUM_360_BILLBOARDS));
    if count == 0 {
        return;
    }
    let alpha = f64::from(e.mem.u8(this.addr().wrapping_add(TARGET_ALPHA)));
    let numerator = x87_sub(operand(e, out + 0xFC), alpha);
    let denominator = x87_sub(e.global::<f64>(ALPHA_MAX), alpha);
    let blend = x87_store32(x87_div(numerator, denominator));
    // The camera direction, negated, as a vector (the position copy beside it is unused).
    let negated: [u32; 3] = std::array::from_fn(|i| {
        x87_store32(-x87_load32(
            e.global::<u32>(CAMERA_DIRECTION + 4 * u32::try_from(i).unwrap()),
        ))
    });
    let mut azimuth = e.with_stack(0xC, |e, vector| {
        for (axis, bits) in negated.into_iter().enumerate() {
            e.mem.set_u32(
                vector.addr() + 4 * u32::try_from(axis).unwrap(),
                x87_quiet_bits(bits),
            );
        }
        e.call(0x00b0_c470, &args![vector]).f32()
    });
    let zero: f64 = e.global(ZERO);
    if f64::from(azimuth) < zero {
        let full_turn: f64 = e.global(FULL_TURN);
        azimuth = f32::from_bits(x87_store32(x87_add(f64::from(azimuth), full_turn)));
    }
    let half: f64 = e.global(HALF);
    let full_turn: f64 = e.global(FULL_TURN);
    let step = x87_store32(x87_div(half, f64::from(count)));
    let fraction = x87_store32(x87_div(f64::from(azimuth), full_turn));
    let complement = x87_store32(x87_sub(1.0, x87_load32(step)));
    let blended = x87_store32(x87_add(
        x87_mul(
            x87_load32(fraction),
            x87_sub(x87_m32(complement), x87_load32(step)),
        ),
        x87_m32(step),
    ));
    e.with_stack(0x10, |e, slots| {
        let (first_value, second_value) = (slots.addr(), slots.addr() + 4);
        let (first_level, second_level) = (slots.addr() + 8, slots.addr() + 10);
        e.mem.set_u32(first_value, pushed_float(e, SENTINEL));
        e.mem.set_u32(second_value, pushed_float(e, SENTINEL));
        e.mem.set_u16(first_level, 0xffff);
        e.mem.set_u16(second_level, 0xffff);
        let radius = f32::from_bits(x87_quiet_bits(step));
        tree_transition_values(
            e,
            this,
            f32::from_bits(blended),
            count,
            radius,
            [first_value, second_value, first_level, second_level],
        );
        // The levels count down from the other end and wrap into 0..count.
        let wrap = |e: &mut Engine, slot: u32| {
            let reversed = low16(unsigned(i32::from(count) - 1 - i32::from(e.mem.i16(slot))));
            e.mem.set_u16(slot, reversed);
            while i32::from(e.mem.i16(slot)) >= i32::from(count) {
                let reduced = low16(unsigned(i32::from(e.mem.i16(slot)) - i32::from(count)));
                e.mem.set_u16(slot, reduced);
            }
        };
        wrap(e, first_level);
        wrap(e, second_level);
        let alpha_float = f64::from(e.mem.u8(this.addr().wrapping_add(TARGET_ALPHA)));
        let table = |e: &Engine, level: u32| {
            let embedded = e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS));
            let coords = e.mem.u32(embedded.wrapping_add(0xC));
            coords.wrapping_add(unsigned((i32::from(e.mem.i16(level)) << 3).wrapping_mul(4)))
        };
        // `blend * (255 - base) + base` for a float base.
        let mix = |e: &Engine, base: f64| {
            x87_store32(x87_add(
                x87_mul(x87_load32(blend), x87_sub(operand(e, ONE_255_FLOAT), base)),
                base,
            ))
        };
        if flags & 0x20 != 0 {
            e.mem.set_u8(out + 0xF0, 1);
            let (first_alpha, second_alpha) = (ld(e, first_value), ld(e, second_value));
            let level = if second_alpha > first_alpha {
                first_level
            } else {
                second_level
            };
            let address = table(e, level);
            e.mem.set_u32(out + 0xF4, address);
            let base = x87_load32(x87_store32(alpha_float));
            e.mem.set_u32(out + 0xFC, mix(e, base));
            e.mem.set_u8(out + 0x104, 0);
        } else {
            if e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS)) != 0 {
                let address = table(e, first_level);
                e.mem.set_u32(out + 0xF4, address);
            } else {
                e.mem.set_u32(out + 0xF4, 0);
            }
            let base = ld(e, first_value);
            e.mem.set_u32(out + 0xFC, mix(e, base));
            let level = e.mem.u16(first_level);
            e.mem.set_u16(out + 0x100, level);
            let word = e.mem.u32(out + 0xF8);
            e.mem.set_u32(out + 0x10C, word);
            if e.mem.u32(this.addr().wrapping_add(EMBEDDED_TEX_COORDS)) != 0 {
                let address = table(e, second_level);
                e.mem.set_u32(out + 0x108, address);
            } else {
                e.mem.set_u32(out + 0x108, 0);
            }
            let level = e.mem.u16(second_level);
            e.mem.set_u16(out + 0x114, level);
            e.mem.set_u8(out + 0x104, 1);
            let base = ld(e, second_value);
            e.mem.set_u32(out + 0x110, mix(e, base));
        }
    });
}
