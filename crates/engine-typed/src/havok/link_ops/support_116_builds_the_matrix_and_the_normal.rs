use engine_core::prelude::*;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
fn mul4_sse(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::mulps(a, b)
}
fn sub4_sse(a: Vec4, b: Vec4) -> Vec4 {
    engine_core::sse::subps(a, b)
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn shufps(dst: Vec4, src: Vec4, imm: u32) -> Vec4 {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn store_vec4(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane.to_bits(),
        );
    }
}
const HALF_DOUBLE: u32 = 0x0101_1588;
const HALF_FLOAT: u32 = 0x0101_6248;
const MINIMUM_STEP: u32 = 0x0101_7d00;
const SIGN_MASK: u32 = 0x010c_44d0;
const START_DIRECTIONS: u32 = 0x0126_8370;
const STEP_SCALE_DOUBLE: u32 = 0x0106_d508;
const THREE_FLOAT: u32 = 0x0101_7718;
const WORST_DISTANCE: u32 = 0x0104_e148;
const ZERO_FLOAT: u32 = 0x0101_1d78;
fn refined_inverse(length: f32, zero: f32, three: f32, half: f32) -> f32 {
    let estimate = rsqrt_estimate(length);
    let refined = (half * estimate) * (three - (length * estimate) * estimate);
    if length == zero {
        0.0
    } else {
        refined
    }
}
fn xor_mask(e: &Engine, v: Vec4, mask: u32) -> Vec4 {
    let mut result = v;
    for (lane, value) in result.iter_mut().enumerate() {
        *value = f32::from_bits(
            value.to_bits()
                ^ e.mem
                    .u32(mask + 4 * u32::try_from(lane).expect("index fits in a game word")),
        );
    }
    result
}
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
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn sum3(v: Vec4) -> f32 {
    let low = v[1] + v[0];
    v[2] + low
}
// Typed from 00e61fb0
pub fn builds_the_matrix_and_the_normal(
    e: &mut Engine,
    triangle: Ptr,
    factors: Ptr,
    matrix: Ptr,
    normal: Ptr,
) {
    let t = triangle.addr();
    let f = factors.addr();
    let m = matrix.addr();
    let n = normal.addr();
    let p2 = load_vec4(e, t + 0x20);
    let p1 = load_vec4(e, t + 0x10);
    let p0 = load_vec4(e, t);
    let b = sub4_sse(p2, p1);
    let c = sub4_sse(p1, p0);
    let a = sub4_sse(p0, p2);
    let yzx = |v: Vec4| shufps(v, v, 0xc9);
    let zxy = |v: Vec4| shufps(v, v, 0xd2);
    let cross_of = |u: Vec4, v: Vec4| sub4_sse(mul4_sse(zxy(u), yzx(v)), mul4_sse(yzx(u), zxy(v)));
    let normal_vec = mul4_sse(cross_of(a, b), [e.mem.f32(f + 0xc); 4]);
    store_vec4(e, n, normal_vec);
    let scaled_b = mul4_sse([e.mem.f32(f); 4], b);
    let scaled_a = mul4_sse([e.mem.f32(f + 4); 4], a);
    let scaled_c = mul4_sse([e.mem.f32(f + 8); 4], c);
    let row = |u: Vec4| {
        sub4_sse(
            mul4_sse(yzx(u), zxy(normal_vec)),
            mul4_sse(zxy(u), yzx(normal_vec)),
        )
    };
    store_vec4(e, m, row(scaled_b));
    store_vec4(e, m + 0x10, row(scaled_a));
    store_vec4(e, m + 0x20, row(scaled_c));
    for (first, second) in [(0x10u32, 4u32), (0x20, 8), (0x24, 0x18)] {
        let held = x87_quiet_bits(e.mem.u32(m + first));
        let other = x87_quiet_bits(e.mem.u32(m + second));
        e.mem.set_u32(m + first, other);
        e.mem.set_u32(m + second, x87_quiet_bits(held));
    }
    for (column, source) in [(0xcu32, 0u32), (0x1c, 4), (0x2c, 8)] {
        let bits = x87_quiet_bits(e.mem.u32(n + source));
        e.mem.set_u32(m + column, bits);
    }
    store_vec4(e, m + 0x30, [0.0; 4]);
    let scale4 = x87_load32(e.mem.u32(f + 0x10));
    let negated_first = -x87_load32(e.mem.u32(f));
    e.mem
        .set_u32(m + 0x30, store_float(rounded(scale4 * negated_first)));
}

// Typed from 00e62740
pub fn searches_the_penetration_direction_by_halving_steps(
    e: &mut Engine,
    first: Ptr,
    second: Ptr,
    transform: Ptr,
    out0: Ptr,
    out1: Ptr,
    out2: Ptr,
) {
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        let record = Ptr::<()>::new(f + 0x40);
        let worst = x87_quiet_bits(e.mem.u32(WORST_DISTANCE));
        e.mem.set_u32(f + 0x7c, worst);
        for step in 0..3u32 {
            let source = START_DIRECTIONS + 0x10 * step;
            for word in 0..4 {
                let bits = e.mem.u32(source + 4 * word);
                e.mem.set_u32(f + 0x20 + 4 * word, bits);
            }
            let direction = load_vec4(e, f + 0x20);
            let negated = xor_mask(e, direction, SIGN_MASK);
            store_vec4(e, f + 0x20, negated);
            for _ in 0..2 {
                e.call(
                    0x00e6_25c0,
                    &args![first, transform, Ptr::<()>::new(f + 0x20), second, record],
                );
            }
        }
        let zero = e.mem.f32(ZERO_FLOAT);
        let three = e.mem.f32(THREE_FLOAT);
        let half = e.mem.f32(HALF_FLOAT);
        store_vec4(e, f + 0xf0, [0.0; 4]);
        store_vec4(e, f + 0xe0, [zero, 0.0, 0.0, 0.0]);
        store_vec4(e, f + 0x90, [three, 0.0, 0.0, 0.0]);
        store_vec4(e, f + 0x80, [half, 0.0, 0.0, 0.0]);
        let mut carried = 1.0f64;
        loop {
            let step_bits = store_float(rounded(carried * e.mem.f64(STEP_SCALE_DOUBLE)));
            e.mem.set_u32(f + 0x18, step_bits);
            // The two axes the perpendicular is made from: the smaller absolute component of
            // the best direction is left out.
            let component = |e: &Engine, lane: u32| {
                store_float(x87_load32(e.mem.u32(f + 0x70 + 4 * lane)).abs())
            };
            let abs_x = component(e, 0);
            let abs_y = component(e, 1);
            let abs_z = component(e, 2);
            let (mut ecx, mut edi, mut edx) = (1usize, 0usize, 2usize);
            let mut smallest = abs_x;
            if compare_flags(x87_load32(abs_x), x87_load32(abs_y)) & 0x41 == 0 {
                smallest = abs_y;
                ecx = 0;
                edi = edx - 1;
            }
            if compare_flags(x87_load32(smallest), x87_load32(abs_z)) & 0x41 == 0 {
                edx = edi;
            }
            store_vec4(e, f + 0x20, [0.0; 4]);
            let kept = x87_quiet_bits(
                e.mem
                    .u32(f + 0x70 + 4 * u32::try_from(edx).expect("index fits in a game word")),
            );
            e.mem.set_u32(
                f + 0x20 + 4 * u32::try_from(ecx).expect("index fits in a game word"),
                kept,
            );
            let swapped = -x87_load32(
                e.mem
                    .u32(f + 0x70 + 4 * u32::try_from(ecx).expect("index fits in a game word")),
            );
            e.mem.set_u32(
                f + 0x20 + 4 * u32::try_from(edx).expect("index fits in a game word"),
                store_float(swapped),
            );
            let perpendicular = load_vec4(e, f + 0x20);
            let length = sum3(mul4(perpendicular, perpendicular));
            let zero_vector = load_vec4(e, f + 0xe0);
            let three_vector = load_vec4(e, f + 0x90);
            let half_vector = load_vec4(e, f + 0x80);
            let inverse = refined_inverse(length, zero_vector[0], three_vector[0], half_vector[0]);
            let unit = mul4([inverse; 4], perpendicular);
            let step = e.mem.f32(f + 0x18);
            let q = mul4([step; 4], unit);
            let unit_zxy = shufps(unit, unit, 0xd2);
            let unit_yzx = shufps(unit, unit, 0xc9);
            let d = load_vec4(e, f + 0x70);
            let across = mul4(shufps(d, d, 0xd2), unit_yzx);
            let along = mul4(shufps(d, d, 0xc9), unit_zxy);
            let c = mul4(sub4(along, across), [step; 4]);
            let d_plus_q = add4(d, q);
            let long_inverse = refined_inverse(
                sum3(mul4(d_plus_q, d_plus_q)),
                zero_vector[0],
                load_vec4(e, f + 0x90)[0],
                load_vec4(e, f + 0x80)[0],
            );
            let factor = [long_inverse; 4];
            store_vec4(e, f + 0xc0, mul4(factor, d_plus_q));
            store_vec4(e, f + 0xa0, mul4(sub4(d, q), factor));
            store_vec4(e, f + 0xb0, mul4(add4(c, d), factor));
            store_vec4(e, f + 0xd0, mul4(sub4(d, c), factor));
            for offset in [0xc0u32, 0xa0, 0xb0, 0xd0] {
                e.call(
                    0x00e6_25c0,
                    &args![first, transform, Ptr::<()>::new(f + offset), second, record],
                );
            }
            let halved = store_float(rounded(
                x87_load32(e.mem.u32(f + 0x18)) * e.mem.f64(HALF_DOUBLE),
            ));
            e.mem.set_u32(f + 0x18, halved);
            let limit = x87_load32(e.mem.u32(MINIMUM_STEP));
            let flags = compare_flags(x87_load32(halved), limit);
            carried = x87_load32(halved);
            if flags & 0x41 != 0 {
                break;
            }
        }
        let point = load_vec4(e, f + 0x40);
        let second_point = load_vec4(e, f + 0x60);
        store_vec4(e, out0.addr(), point);
        store_vec4(e, out1.addr(), second_point);
        let best = load_vec4(e, f + 0x70);
        store_vec4(e, out2.addr(), best);
        store_vec4(e, out2.addr() + 0x10, point);
    });
}

// Typed from 00e63ba0
pub fn copies_the_three_blocks_and_starts_the_machine(
    e: &mut Engine,
    this: Ptr,
    a: Ptr,
    b: Ptr,
    c: Ptr,
) {
    let t = this.addr();
    e.mem.set_u32(t + 8, 4);
    for row in 0..4u32 {
        let base = 0x40 * row;
        let vector = load_vec4(e, a.addr() + 0x10 * row);
        store_vec4(e, t + 0x30 + base, vector);
        let vector = load_vec4(e, b.addr() + 0x10 * row);
        store_vec4(e, t + 0x40 + base, vector);
        let vector = load_vec4(e, c.addr() + 0x10 * row);
        store_vec4(e, t + 0x20 + base, vector);
        e.mem.set_u32(t + 0x50 + base, 0);
    }
    e.call(0x00e6_79d0, &args![this]);
    e.mem.set_u32(t + 0xc, 0);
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
