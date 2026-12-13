use super::{load_vec_wrapping as load_vec, store_vec_wrapping as store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DEFAULT_VECTOR: u32 = 0x0126_8370;
const SAME_POINT_DISTANCE: u32 = 0x0104_da4c;
fn addss(dest: Vec4, source: Vec4) -> Vec4 {
    [
        sse_lane(dest[0], source[0], |a, b| a + b),
        dest[1],
        dest[2],
        dest[3],
    ]
}
fn fcom_status(st0: f64, operand: f64) -> u8 {
    match st0.partial_cmp(&operand) {
        Some(std::cmp::Ordering::Greater) => 0x00,
        Some(std::cmp::Ordering::Less) => 0x01,
        Some(std::cmp::Ordering::Equal) => 0x40,
        None => 0x45,
    }
}

fn mulps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a * b))
}
fn shufps(dest: Vec4, source: Vec4, selector: u8) -> Vec4 {
    [
        dest[usize::from(selector & 3)],
        dest[usize::from((selector >> 2) & 3)],
        source[usize::from((selector >> 4) & 3)],
        source[usize::from((selector >> 6) & 3)],
    ]
}
fn sse_quiet(value: f32) -> f32 {
    f32::from_bits(value.to_bits() | 0x0040_0000)
}

fn subps(dest: Vec4, source: Vec4) -> Vec4 {
    std::array::from_fn(|lane| sse_lane(dest[lane], source[lane], |a, b| a - b))
}
type Vec4 = [f32; 4];
fn sse_lane(dest: f32, source: f32, op: fn(f32, f32) -> f32) -> f32 {
    if dest.is_nan() {
        sse_quiet(dest)
    } else if source.is_nan() {
        sse_quiet(source)
    } else {
        op(dest, source)
    }
}
// Typed from 00d6bf60
pub fn linear_info_normalises_the_difference_of_the_points(
    e: &mut Engine,
    eax: u32,
    ecx: u32,
    first: u32,
    second: u32,
    third: u32,
) {
    let a = load_vec(e, eax.wrapping_add(0x30));
    let b = load_vec(e, ecx.wrapping_add(0x30));
    let difference = subps(a, b);
    let squares = mulps(difference, difference);
    let y_squared = shufps(squares, squares, 0x55);
    let z_squared = shufps(squares, squares, 0xaa);
    let partial = addss(y_squared, squares);
    let total = addss(z_squared, partial);
    // SQRTSS of lane 0: a NaN keeps its payload (quieted), anything else is the square root.
    let root = if total[0].is_nan() {
        sse_quiet(total[0])
    } else {
        total[0].sqrt()
    };
    // FLD / FST: a signalling NaN is quieted on the way through the x87 stack.
    let distance = x87_quiet(root);
    let epsilon = x87_load32(e.mem.u32(SAME_POINT_DISTANCE));
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        store_vec(e, frame + 0x10, a);
        store_vec(e, frame + 0x20, b);
        // FCOMP: `C0` is set when the epsilon is below the distance, or the two are unordered.
        let distance_bits = if fcom_status(epsilon, f64::from(distance)) & 0x01 != 0 {
            store_vec(e, frame + 0x30, difference);
            let inverse = store_float(rounded(1.0 /  f64::from(distance)));
            e.mem.set_u32(frame + 0xc, inverse);
            let scale = [f32::from_bits(e.mem.u32(frame + 0xc)), 0.0, 0.0, 0.0];
            let normal = mulps(shufps(scale, scale, 0x00), difference);
            store_vec(e, frame + 0x30, normal);
            distance.to_bits()
        } else {
            let fallback = load_vec(e, DEFAULT_VECTOR);
            store_vec(e, frame + 0x30, fallback);
            0.0f32.to_bits()
        };
        e.mem.set_u32(frame + 8, distance_bits);
        let rest_length = x87_load32(e.mem.u32(first.wrapping_add(4)));
        let remaining = rounded(rest_length -  x87_m32(distance_bits));
        e.mem.set_u32(frame + 0xc, store_float(remaining));
        let argument = x87_quiet_bits(e.mem.u32(frame + 0xc));
        typed_call!(FAMILY,0x00dc_f5b0, crate::havok::state_ops::hkp1dbilateralconstraintbuildjacobian::scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(e, frame + 0x10, second, third, f32::from_bits(argument)));
    });
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
