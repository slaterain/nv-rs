use engine_core::prelude::*;
use engine_core::sse::{mulps, subps};
use engine_core::x87::rsqrt_estimate;
fn load(e: &Engine, at: Ptr) -> Vec4 {
    let at = at.addr();
    [
        e.mem.f32(at),
        e.mem.f32(at + 4),
        e.mem.f32(at + 8),
        e.mem.f32(at + 12),
    ]
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    subps(a, b)
}
fn sum_of_three(v: Vec4) -> f32 {
    engine_core::sse::add(v[2], engine_core::sse::add(v[1], v[0]))
}
fn through_memory(value: f64) -> f64 {
    x87_load32(store_float(value))
}
type Vec4 = [f32; 4];
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum_of_three(mulps(a, b))
}
fn copy_through_x87(e: &mut Engine, from: u32, to: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
fn cross_with(x: Vec4, normal: Vec4) -> Vec4 {
    subps(
        mulps(shufps(x, x, 0xc9), shufps(normal, normal, 0xd2)),
        mulps(shufps(x, x, 0xd2), shufps(normal, normal, 0xc9)),
    )
}
fn store(e: &mut Engine, at: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value.to_bits(),
        );
    }
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
// Typed from 00cd7160
pub fn right_angle_triangle_factors(e: &mut Engine, triangle: Ptr, out: Ptr) {
    let a = load(e, triangle);
    let b = load(e, Ptr::new(triangle.addr() + 0x10));
    let c = load(e, Ptr::new(triangle.addr() + 0x20));
    let u = sub(a, b);
    let v = sub(c, b);
    let n1 = sum_of_three(mulps(u, u));
    let n2 = sum_of_three(mulps(v, v));
    let d = sum_of_three(mulps(v, u));
    // The x87 loads of the three sums.
    let n1_loaded = x87_load32(n1.to_bits());
    let n2_loaded = x87_load32(n2.to_bits());
    let d_loaded = x87_load32(d.to_bits());
    let product = through_memory(rounded(n1_loaded * n2_loaded));
    // The cross product `v x u` in SSE.
    let first = mulps(shufps(v, v, 0xd2), shufps(u, u, 0xc9));
    let second = mulps(shufps(v, v, 0xc9), shufps(u, u, 0xd2));
    let cross = subps(first, second);
    let square = through_memory(rounded(d_loaded * d_loaded));
    let det = through_memory(rounded(product - square));
    let inverse = through_memory(rounded(1.0 / det));
    let out = out.addr();
    e.mem
        .set_u32(out, store_float(rounded(n1_loaded * inverse)));
    e.mem
        .set_u32(out + 4, store_float(rounded(n2_loaded * inverse)));
    e.mem
        .set_u32(out + 8, store_float(rounded(d_loaded * inverse)));
    let length = engine_core::sse::sqrt(sum_of_three(mulps(cross, cross)));
    let reciprocal = rounded(1.0 / x87_m32(length.to_bits()));
    e.mem.set_u32(out + 0xc, store_float(reciprocal));
}

// Typed from 00cd72a0
pub fn edge_lengths_and_normal_length_are_inverted(e: &mut Engine, triangle: Ptr, out: Ptr) {
    let a = load(e, triangle);
    let b = load(e, Ptr::new(triangle.addr() + 0x10));
    let c = load(e, Ptr::new(triangle.addr() + 0x20));
    let to_a = sub(a, c);
    let from_b = sub(c, b);
    let to_b = sub(b, a);
    // `(a - c).zxyw * (c - b).yzxw - (a - c).yzxw * (c - b).zxyw` (`MULPS`, `SUBPS`, the
    // destination first; the fourth lane is not summed).
    let normal = subps(
        mulps(shufps(to_a, to_a, 0xd2), shufps(from_b, from_b, 0xc9)),
        mulps(shufps(to_a, to_a, 0xc9), shufps(from_b, from_b, 0xd2)),
    );
    // The four sums go through the x87 stack into a scratch vector (quieted), which
    // `RSQRTPS` and the Newton step (SSE NaN rules) take.
    let squares = [
        dot3(from_b, from_b),
        dot3(to_a, to_a),
        dot3(to_b, to_b),
        dot3(normal, normal),
    ]
    .map(x87_quiet);
    let refined = squares.map(|x| {
        use engine_core::sse::{mul, sub};
        let estimate = rsqrt_estimate(x);
        mul(
            sub(3.0, mul(mul(estimate, x), estimate)),
            mul(0.5, estimate),
        )
    });
    for (lane, value) in refined.into_iter().enumerate() {
        e.mem.set_f32(
            out.addr() + 4 * u32::try_from(lane).expect("index fits in a game word"),
            x87_quiet(value),
        );
    }
    let length = rounded(x87_load32(squares[3].to_bits()) * x87_load32(refined[3].to_bits()));
    e.mem.set_u32(out.addr() + 0x10, store_float(length));
}

// Typed from 00cd73e0
pub fn frame_matrix_and_normal_follow_the_formulas(
    e: &mut Engine,
    triangle: Ptr,
    factors: Ptr,
    matrix: Ptr,
    normal: Ptr,
) {
    let a = load(e, triangle);
    let b = load(e, Ptr::new(triangle.addr() + 0x10));
    let c = load(e, Ptr::new(triangle.addr() + 0x20));
    let u = sub(c, b);
    let v = sub(a, c);
    let w = sub(b, a);
    let q: [f32; 5] = std::array::from_fn(|i| {
        e.mem
            .f32(factors.addr() + 4 * u32::try_from(i).expect("index fits in a game word"))
    });
    let scale = splat(q[3]);
    let first = mulps(shufps(v, v, 0xd2), shufps(u, u, 0xc9));
    let second = mulps(shufps(v, v, 0xc9), shufps(u, u, 0xd2));
    let n = mulps(subps(first, second), scale);
    store(e, normal.addr(), n);
    let x0 = mulps(splat(q[0]), u);
    let x1 = mulps(splat(q[1]), v);
    let x2 = mulps(splat(q[2]), w);
    let matrix = matrix.addr();
    store(e, matrix, cross_with(x0, n));
    store(e, matrix + 0x10, cross_with(x1, n));
    store(e, matrix + 0x20, cross_with(x2, n));
    // Transpose of the 3x3 part, each word moved through the x87 stack.
    let scratch = x87_quiet_bits(e.mem.u32(matrix + 0x10));
    copy_through_x87(e, matrix + 4, matrix + 0x10);
    e.mem.set_u32(matrix + 4, x87_quiet_bits(scratch));
    let scratch = x87_quiet_bits(e.mem.u32(matrix + 0x20));
    copy_through_x87(e, matrix + 8, matrix + 0x20);
    e.mem.set_u32(matrix + 8, x87_quiet_bits(scratch));
    let scratch = x87_quiet_bits(e.mem.u32(matrix + 0x24));
    copy_through_x87(e, matrix + 0x18, matrix + 0x24);
    e.mem.set_u32(matrix + 0x18, x87_quiet_bits(scratch));
    copy_through_x87(e, normal.addr(), matrix + 0xc);
    copy_through_x87(e, normal.addr() + 4, matrix + 0x1c);
    copy_through_x87(e, normal.addr() + 8, matrix + 0x2c);
    store(e, matrix + 0x30, [0.0; 4]);
    let last = x87_load32(e.mem.u32(factors.addr() + 0x10));
    let first = x87_load32(e.mem.u32(factors.addr()));
    e.mem
        .set_u32(matrix + 0x30, store_float(rounded(last * -first)));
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
