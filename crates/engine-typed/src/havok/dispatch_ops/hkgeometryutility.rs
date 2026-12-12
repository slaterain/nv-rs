use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const CONVEX_HULL_BUILD: u32 = 0x00d7_7200;
const CONVEX_HULL_CONSTRUCTOR: u32 = 0x00d7_6ca0;
const CONVEX_HULL_DESTRUCTOR: u32 = 0x00d7_6940;
const CONVEX_HULL_GENERATE_GEOMETRY: u32 = 0x00d7_6410;

fn float_to_x87(value: f32) -> f64 {
    let bits = x87_quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
const HALF_FLOAT: u32 = 0x0101_6248;
const START_MAXIMUM: u32 = 0x010d_1010;
const START_MINIMUM: u32 = 0x010d_1014;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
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
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
fn x87_to_float(value: f64) -> f32 {
    if value.is_nan() {
        let bits = value.to_bits();
        let sign = u32::from(value.is_sign_negative()) << 31;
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
const THREE_FLOAT: u32 = 0x0101_7718;
fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    let v = load_vec4(e, from);
    store_vec4(e, to, v);
}
fn normalised(v: Vec4, zero: f32, half: f32, three: f32) -> Vec4 {
    let inverse = refined_inverse_length(sum3(mul4(v, v)), zero, half, three);
    mul4([inverse; 4], v)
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
const HALF_AS_DOUBLE: u32 = 0x0101_1588;
// Typed from 00d5a5e0
pub fn hk_geometry_utility_create_convex_geometry(e: &mut Engine, vertices: u32, geometry: u32) {
    e.with_stack(0x14, |e, hull| {
        e.with_stack(0x10, |e, config| {
            e.call(CONVEX_HULL_CONSTRUCTOR, &args![hull]);
            typed_call!(FAMILY,0x00d7_4d40, crate::havok::dispatch_ops::hkgpconvexhull::hkgp_convex_hull_build_config_build_config(e, config));
            e.mem.set_u8(config.addr(), 1);
            let built = e
                .call(CONVEX_HULL_BUILD, &args![hull, vertices, config])
                .i32();
            if built != -1 {
                e.call(CONVEX_HULL_GENERATE_GEOMETRY, &args![hull, 0u32, geometry]);
            }
            e.call(CONVEX_HULL_DESTRUCTOR, &args![hull]);
        });
    });
}

// Typed from 00d5ad60
pub fn the_float_comparisons_are_strict_and_nan_fails(
    e: &mut Engine,
    a: u32,
    b: u32,
    epsilon: f32,
) -> bool {
    let delta = crate::native::to_float(rounded(
        float_to_x87(e.mem.f32(a)) - float_to_x87(e.mem.f32(b)),
    ));
    compare_flags(float_to_x87(epsilon), float_to_x87(delta.abs())) & 0x41 == 0
}

// Typed from 00d5ae60
pub fn the_box_in_the_basis_takes_three_points_per_run(
    e: &mut Engine,
    vertices: u32,
    basis: u32,
    count: u32,
    stride: u32,
    half_extents: u32,
    centre: u32,
) {
    let product = i64::from(count as i32) * 0x5555_5556i64;
    let high = (product >> 32) as i32;
    let runs = high.wrapping_add(((high as u32) >> 31) as i32);
    let mut minimum = [e.mem.f32(START_MINIMUM); 4];
    let mut maximum = [e.mem.f32(START_MAXIMUM); 4];
    let zero = e.mem.f32(ZERO_FLOAT);
    if runs > 0 {
        let mut point_at = vertices;
        for _ in 0..runs {
            for point_index in 0..3 {
                let p = [
                    e.mem.f32(point_at),
                    e.mem.f32(point_at + 4),
                    e.mem.f32(point_at + 8),
                    zero,
                ];
                point_at = point_at.wrapping_add(stride);
                for axis in 0..3usize {
                    let row = load_vec4(
                        e,
                        basis + 0x10 * u32::try_from(axis).expect("index fits in a game word"),
                    );
                    let products = if point_index == 2 {
                        mul4(p, row)
                    } else {
                        mul4(row, p)
                    };
                    let dot = float_to_x87(sum3(products));
                    if compare_flags(float_to_x87(minimum[axis]), dot) & 0x41 == 0 {
                        minimum[axis] = x87_to_float(dot);
                    }
                    if !test_parity_even(compare_flags(float_to_x87(maximum[axis]), dot), 5) {
                        maximum[axis] = x87_to_float(dot);
                    }
                }
            }
        }
    }
    let half = [e.mem.f32(HALF_FLOAT); 4];
    let extent = sub4(maximum, minimum);
    let centre_local = mul4(half, add4(maximum, minimum));
    store_vec4(e, half_extents, mul4(half, extent));
    let row0 = load_vec4(e, basis);
    let row1 = load_vec4(e, basis + 0x10);
    let row2 = load_vec4(e, basis + 0x20);
    let first = mul4([centre_local[0]; 4], row0);
    let second = add4(mul4([centre_local[1]; 4], row1), first);
    let third = add4(mul4([centre_local[2]; 4], row2), second);
    store_vec4(e, centre, third);
}

// Typed from 00d5b440
pub fn the_moved_rows_are_made_orthonormal_again(
    e: &mut Engine,
    work: u32,
    source: u32,
    delta: u32,
    t: f32,
) {
    for row in 0..2u32 {
        let at = work + 0x10 * row;
        copy_vec4(e, source + 0x10 * row, at);
        let moved = mul4([t; 4], load_vec4(e, delta + 0x10 * row));
        let sum = add4(moved, load_vec4(e, at));
        store_vec4(e, at, sum);
    }
    let zero = e.mem.f32(ZERO_FLOAT);
    let half = e.mem.f32(HALF_FLOAT);
    let three = e.mem.f32(THREE_FLOAT);
    let w0 = load_vec4(e, work);
    let n0 = normalised(w0, zero, half, three);
    let w1 = load_vec4(e, work + 0x10);
    store_vec4(e, work, n0);
    let dot = x87_quiet(sum3(mul4(n0, w1)));
    let reduced = sub4(load_vec4(e, work + 0x10), mul4([dot; 4], n0));
    store_vec4(e, work + 0x10, reduced);
    let n1 = normalised(load_vec4(e, work + 0x10), zero, half, three);
    store_vec4(e, work + 0x10, n1);
    let cross = sub4(
        mul4(rotate_d2(n1), rotate_c9(n0)),
        mul4(rotate_c9(n1), rotate_d2(n0)),
    );
    store_vec4(e, work + 0x20, cross);
    let n2 = normalised(load_vec4(e, work + 0x20), zero, half, three);
    store_vec4(e, work + 0x20, n2);
}

// Typed from 00d5bb10
pub fn the_two_point_sphere_adds_the_margin_to_half_the_distance(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
    margin: f32,
) {
    let va = load_vec4(e, a);
    let vb = load_vec4(e, b);
    let half = [e.mem.f32(HALF_FLOAT); 4];
    let h = mul4(half, sub4(vb, va));
    let length = sum3(mul4(h, h)).sqrt();
    store_vec4(e, out, add4(va, h));
    let radius = crate::native::to_float(rounded(float_to_x87(length) + float_to_x87(margin)));
    e.mem.set_f32(out + 0xc, radius);
}

// Typed from 00d5bb80
pub fn the_circumscribed_sphere_of_a_right_triangle(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
    c: u32,
    margin: f32,
) {
    let va = load_vec4(e, a);
    let u = sub4(load_vec4(e, b), va);
    let v = sub4(load_vec4(e, c), va);
    let n = sub4(
        mul4(rotate_c9(u), rotate_d2(v)),
        mul4(rotate_d2(u), rotate_c9(v)),
    );
    let squared = sum3(mul4(n, n));
    let k = crate::native::to_float(rounded(e.mem.f64(HALF_AS_DOUBLE) / float_to_x87(squared)));
    let vv = sum3(mul4(v, v));
    let uu = sum3(mul4(u, u));
    let first = mul4(
        sub4(
            mul4(rotate_c9(n), rotate_d2(u)),
            mul4(rotate_d2(n), rotate_c9(u)),
        ),
        [vv; 4],
    );
    let second = mul4(
        sub4(
            mul4(rotate_d2(n), rotate_c9(v)),
            mul4(rotate_c9(n), rotate_d2(v)),
        ),
        [uu; 4],
    );
    let numerator = add4(add4(first, [0.0; 4]), second);
    let offset = mul4(numerator, [k; 4]);
    let radius = sum3(mul4(offset, offset)).sqrt();
    store_vec4(e, out, add4(va, offset));
    let result = crate::native::to_float(rounded(float_to_x87(radius) + float_to_x87(margin)));
    e.mem.set_f32(out + 0xc, result);
}
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}
