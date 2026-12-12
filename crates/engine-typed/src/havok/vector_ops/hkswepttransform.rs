use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const VECTOR_ONES: u32 = 0x010e_c7f0;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn load_vec(e: &Engine, address: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        f32::from_bits(
            e.mem
                .u32(address + 4 * u32::try_from(lane).expect("index fits in a game word")),
        )
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn refined_rsqrt(e: &Engine, x: f32) -> f32 {
    let zero = e.mem.f32(FLOAT_ZERO);
    let three = e.mem.f32(FLOAT_THREE);
    let half = e.mem.f32(FLOAT_HALF);
    let r = rsqrt_estimate(x);
    let value = (half * r) * (three - (x * r) * r);
    if x == zero {
        0.0
    } else {
        value
    }
}
const FLOAT_HALF: u32 = 0x0101_6248;
const FLOAT_THREE: u32 = 0x0101_7718;
const FLOAT_ZERO: u32 = 0x0101_1d78;
fn rsqrt_estimate(x: f32) -> f32 {
    engine_core::estimate::rsqrt(x)
}
fn shufps(a: Vec4, b: Vec4, imm: u8) -> Vec4 {
    [
        a[usize::from(imm & 3)],
        a[usize::from((imm >> 2) & 3)],
        b[usize::from((imm >> 4) & 3)],
        b[usize::from((imm >> 6) & 3)],
    ]
}
fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
    for (lane, part) in value.into_iter().enumerate() {
        e.mem.set_u32(
            address + 4 * u32::try_from(lane).expect("index fits in a game word"),
            part.to_bits(),
        );
    }
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_four(x: Vec4) -> f32 {
    (x[3] + x[1]) + (x[2] + x[0])
}
// Typed from 00cf22d0
pub fn hk_swept_transform_approx_transform_at(e: &mut Engine, this: Ptr, time: f32, out: Ptr) {
    let start = e.mem.u32(this.addr() + 0xc);
    let inverse = e.mem.u32(this.addr() + 0x1c);
    let alpha = store_float(rounded(
        rounded(x87_load32(time.to_bits()) - x87_m32(start)) * x87_m32(inverse),
    ));
    let a = [f32::from_bits(alpha); 4];
    let ones = load_vec(e, VECTOR_ONES);
    let rotation = add_ps(
        mul_ps(sub_ps(ones, a), load_vec(e, this.addr() + 0x20)),
        mul_ps(load_vec(e, this.addr() + 0x30), a),
    );
    let scale = refined_rsqrt(e, sum_four(mul_ps(rotation, rotation)));
    let rotation = mul_ps([scale; 4], rotation);
    e.with_stack(0x10, |e, quaternion| {
        store_vec(e, quaternion.addr(), rotation);
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(e, out, quaternion)
        );
    });
    let ones = load_vec(e, VECTOR_ONES);
    let centre = add_ps(
        mul_ps(sub_ps(ones, a), load_vec(e, this.addr())),
        mul_ps(load_vec(e, this.addr() + 0x10), a),
    );
    store_vec(e, out.addr() + 0x30, centre);
    let offset = load_vec(e, this.addr() + 0x40);
    let column0 = load_vec(e, out.addr());
    let column1 = load_vec(e, out.addr() + 0x10);
    let by_y = mul_ps(shufps(offset, offset, 0x55), column1);
    let by_x = mul_ps(shufps(offset, offset, 0), column0);
    let sum = add_ps(by_y, by_x);
    let by_z = mul_ps(shufps(offset, offset, 0xaa), load_vec(e, out.addr() + 0x20));
    let rotated = add_ps(sum, by_z);
    let translation = sub_ps(load_vec(e, out.addr() + 0x30), rotated);
    store_vec(e, out.addr() + 0x30, translation);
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
