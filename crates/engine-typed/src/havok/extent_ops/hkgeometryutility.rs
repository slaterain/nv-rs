use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ONE_AS_DOUBLE: u32 = 0x0101_2070;
fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(bits >> 63 != 0) << 31;
        f32::from_bits(
            sign | 0x7f80_0000
                | 0x0040_0000
                | (u32::from_le_bytes((bits >> 29).to_le_bytes()[..4].try_into().unwrap())
                    & 0x007f_ffff),
        )
    } else {
        crate::native::to_float(value)
    }
}
const HALF_FLOAT: u32 = 0x0101_6248;
const THREE_FLOAT: u32 = 0x0101_7718;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn normalised(v: Vec4, zero: f32, half: f32, three: f32) -> Vec4 {
    let inverse = refined_inverse_length(sum3(mul4(v, v)), zero, half, three);
    mul4([inverse; 4], v)
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
type Vec4 = [f32; 4];
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn refined_inverse_length(squared: f32, zero: f32, half: f32, three: f32) -> f32 {
    let estimate = rsqrt_estimate(squared);
    let step = three - (squared * estimate) * estimate;
    let value = (half * estimate) * step;
    if squared == zero {
        0.0
    } else {
        value
    }
}
fn rotate_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn rotate_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
const MINUS_ONE_FLOAT: u32 = 0x0101_2054;
fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    let v = load_vec4(e, from);
    store_vec4(e, to, v);
}
const X87_SQRT: u32 = 0x00ec_6040;
const HALF_AS_DOUBLE: u32 = 0x0101_1588;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
// Typed from 00d5ad90
pub fn near_unit_coordinate(e: &mut Engine, vector: u32, epsilon: f32) -> bool {
    let absolute = |offset: u32| float_to_x87(e.mem.f32(vector + offset)).abs();
    let z = absolute(8);
    let y = absolute(4);
    let x = absolute(0);
    // An unordered comparison keeps the left operand, as does a tie.
    let xy = if y < x { x } else { y };
    let largest = if xy < z { z } else { xy };
    let difference = x87_to_float(largest - e.mem.f64(ONE_AS_DOUBLE));
    float_to_x87(epsilon) > float_to_x87(difference).abs()
}

// Typed from 00d5b0c0
pub fn oriented_half_volume(
    e: &mut Engine,
    rows: u32,
    stride: u32,
    vertices: u32,
    count: u32,
) -> f32 {
    let r0 = load_vec4(e, rows);
    let r1 = load_vec4(e, rows + 0x10);
    let zero = e.mem.f32(ZERO_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let n0 = normalised(r0, zero, half, three);
    let dot = x87_quiet(sum3(mul4(r1, r0)));
    let reduced = sub4(r1, mul4([dot; 4], r0));
    let n1 = normalised(reduced, zero, half, three);
    let r1_again = load_vec4(e, rows + 0x10);
    let cross = sub4(
        mul4(rotate_d2(r1_again), rotate_c9(r0)),
        mul4(rotate_c9(r1_again), rotate_d2(r0)),
    );
    let n2 = normalised(cross, zero, half, three);
    e.with_stack(0x50, |e, frame| {
        let basis = frame.addr();
        let half_extents = basis + 0x30;
        let centre = basis + 0x40;
        store_vec4(e, basis, n0);
        store_vec4(e, basis + 0x10, n1);
        store_vec4(e, basis + 0x20, n2);
        // The three rows are not touched between the stores and the call (in the exe, the
        // half extents and the centre are the words the code left at its locals).
        typed_call!(FAMILY,0x00d5_ae60, crate::havok::dispatch_ops::hkgeometryutility::the_box_in_the_basis_takes_three_points_per_run(e, vertices, basis, count, stride, half_extents, centre));
        let extent=|offset:u32|float_to_x87(e.mem.f32(half_extents+offset));
        x87_quiet(x87_to_float(extent(4)*extent(0)*extent(8)))
    })
}

// Typed from 00d5b2a0
pub fn volume_gradient(
    e: &mut Engine,
    params: u32,
    vertices: u32,
    count: u32,
    stride: u32,
    epsilon: f32,
    gradient: u32,
) {
    e.with_stack(0x20, |e, work| {
        let w = work.addr();
        copy_vec4(e, params, w);
        copy_vec4(e, params + 0x10, w + 0x10);
        let base = x87_quiet(typed_call!(
            FAMILY,
            0x00d5_b0c0,
            crate::havok::extent_ops::hkgeometryutility::oriented_half_volume(
                e, params, stride, vertices, count
            )
        ));
        let inverse = x87_to_float(1.0 / float_to_x87(epsilon));
        for row in 0..2u32 {
            for lane in 0..3u32 {
                let slot = w + 0x10 * row + 4 * lane;
                let bumped = x87_to_float(float_to_x87(epsilon) + float_to_x87(e.mem.f32(slot)));
                e.mem.set_f32(slot, bumped);
                let value = x87_quiet(typed_call!(
                    FAMILY,
                    0x00d5_b0c0,
                    crate::havok::extent_ops::hkgeometryutility::oriented_half_volume(
                        e, w, stride, vertices, count
                    )
                ));
                let slope = x87_to_float(
                    (float_to_x87(value) - float_to_x87(base)) * float_to_x87(inverse),
                );
                e.mem.set_f32(gradient + 0x10 * row + 4 * lane, slope);
                let restored = x87_quiet(e.mem.f32(params + 0x10 * row + 4 * lane));
                e.mem.set_f32(slot, restored);
            }
            let minus_one = e.mem.f32(MINUS_ONE_FLOAT);
            let current = load_vec4(e, gradient + 0x10 * row);
            store_vec4(e, gradient + 0x10 * row, mul4([minus_one; 4], current));
        }
        let row0 = load_vec4(e, gradient);
        let row1 = load_vec4(e, gradient + 0x10);
        let total = sum3(mul4(row0, row0)) + sum3(mul4(row1, row1));
        if total.is_nan() || total <= 1.0 {
            return;
        }
        let length = x87_to_float(e.call(X87_SQRT, &args![float_to_x87(total)]).f64());
        let scale = x87_to_float(1.0 / float_to_x87(length));
        store_vec4(e, gradient, mul4([scale; 4], row0));
        let second = load_vec4(e, gradient + 0x10);
        store_vec4(e, gradient + 0x10, mul4([scale; 4], second));
    });
}

// Typed from 00d5bce0
pub fn four_point_circumsphere(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    margin: f32,
) {
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let vd = load_vec4(e, d);
    let vc = load_vec4(e, c);
    let u2 = sub4(vc, va);
    let u3 = sub4(vd, va);
    let u1 = sub4(vb, va);
    let s3 = sum3(mul4(u3, u3));
    let s2 = sum3(mul4(u2, u2));
    let s1 = sum3(mul4(u1, u1));
    let determinant = x87_to_float(
        (((float_to_x87(u3[1]) * float_to_x87(u2[0]))
            - (float_to_x87(u2[1]) * float_to_x87(u3[0])))
            * float_to_x87(u1[2]))
            + ((((float_to_x87(u3[2]) * float_to_x87(u2[1]))
                - (float_to_x87(u3[1]) * float_to_x87(u2[2])))
                * float_to_x87(u1[0]))
                - (((float_to_x87(u3[2]) * float_to_x87(u2[0]))
                    - (float_to_x87(u2[2]) * float_to_x87(u3[0])))
                    * float_to_x87(u1[1]))),
    );
    let k = x87_to_float(e.mem.f64(HALF_AS_DOUBLE) / float_to_x87(determinant));
    let cross = |left: Vec4, right: Vec4| {
        sub4(
            mul4(rotate_c9(left), rotate_d2(right)),
            mul4(rotate_d2(left), rotate_c9(right)),
        )
    };
    let first = mul4(cross(u1, u2), [s3; 4]);
    let with_zero = add4(first, [0.0; 4]);
    let second = mul4(cross(u3, u1), [s2; 4]);
    let third = mul4(cross(u2, u3), [s1; 4]);
    let offset = mul4(add4(add4(with_zero, second), third), [k; 4]);
    let radius = sum3(mul4(offset, offset)).sqrt();

    store_vec4(e, out, add4(va, offset));
    let result = x87_to_float(float_to_x87(radius) + float_to_x87(margin));
    e.mem.set_f32(out + 0xc, result);
}
