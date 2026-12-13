use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn copy_through_x87(e: &mut Engine, to: u32, from: u32) {
    let bits = x87_quiet_bits(e.mem.u32(from));
    e.mem.set_u32(to, bits);
}
const DETERMINANT_FLOOR_F32: u32 = 0x010c_b414;
const DETERMINANT_FLOOR_F64: u32 = 0x010c_b418;
fn load_columns(e: &Engine, addr: u32) -> [Lanes; 3] {
    [
        load_lanes(e, addr),
        load_lanes(e, addr + 0x10),
        load_lanes(e, addr + 0x20),
    ]
}
fn mulps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::mulps(dst, src)
}
fn shufps(dst: Lanes, src: Lanes, imm: u8) -> Lanes {
    let pick = |v: Lanes, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_lanes(e: &mut Engine, addr: u32, v: Lanes) {
    for (lane, value) in v.iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            *value,
        );
    }
}
fn subps(dst: Lanes, src: Lanes) -> Lanes {
    engine_core::sse::subps(dst, src)
}
fn sum_of_products(p: Lanes) -> f32 {
    engine_core::sse::add(p[2], engine_core::sse::add(p[1], p[0]))
}
type Lanes = [f32; 4];
fn load_lanes(e: &Engine, addr: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
const ONE_F64: u32 = 0x0101_2070;
const X87_SQRT: u32 = 0x00ec_6040;
// Typed from 00cd4b60
pub fn hk_matrix3_transpose(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    for (first, second) in [(0x10, 0x4), (0x20, 0x8), (0x24, 0x18)] {
        let held = x87_quiet_bits(e.mem.u32(base + first));
        copy_through_x87(e, base + first, base + second);
        e.mem.set_u32(base + second, x87_quiet_bits(held));
    }
}

// Typed from 00cd4e90
pub fn symmetry_test_through_the_transpose_and_approximate_equality(
    e: &mut Engine,
    this: Ptr,
    epsilon: f32,
) -> bool {
    e.with_stack(0x30, |e, local| {
        let (to, from) = (local.addr(), this.addr());
        for offset in [0, 0x14, 0x28] {
            copy_through_x87(e, to + offset, from + offset);
        }
        for offset in [0xc, 0x1c, 0x2c] {
            e.mem.set_u32(to + offset, 0);
        }
        for (destination, origin) in [
            (0x4, 0x10),
            (0x10, 0x4),
            (0x8, 0x20),
            (0x20, 0x8),
            (0x18, 0x24),
            (0x24, 0x18),
        ] {
            copy_through_x87(e, to + destination, from + origin);
        }
        e.with_stack(4, |e, result| {
            let answer: Ptr = typed_call!(
                FAMILY,
                0x00cd_4e00,
                crate::havok::maths::matrix_approximately_equal(
                    e,
                    this,
                    result,
                    local,
                    x87_quiet(epsilon)
                )
            );
            e.mem.u8(answer.addr()) != 0
        })
    })
}

// Typed from 00cd5050
pub fn hk_matrix3_invert_symmetric(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let [c0, c1, c2] = load_columns(e, base);
    let c1_d2 = shufps(c1, c1, 0xd2);
    let c1_c9 = shufps(c1, c1, 0xc9);
    let c2_c9 = shufps(c2, c2, 0xc9);
    let c2_d2 = shufps(c2, c2, 0xd2);
    let c0_d2 = shufps(c0, c0, 0xd2);
    let c0_c9 = shufps(c0, c0, 0xc9);
    let cofactor0 = subps(mulps(c1_c9, c2_d2), mulps(c1_d2, c2_c9));
    let cofactor1 = subps(mulps(c2_c9, c0_d2), mulps(c2_d2, c0_c9));
    let cofactor2 = subps(mulps(c1_d2, c0_c9), mulps(c1_c9, c0_d2));
    let sum = sum_of_products(mulps(c0, cofactor0));
    let mut stored = x87_quiet_bits(sum.to_bits());
    if x87_load32(stored) < e.mem.f64(DETERMINANT_FLOOR_F64) {
        stored = x87_quiet_bits(e.mem.u32(DETERMINANT_FLOOR_F32));
    }
    let reciprocal = store_float(rounded(1.0 / x87_load32(stored)));
    let factor = [f32::from_bits(reciprocal); 4];
    store_lanes(e, base, mulps(factor, cofactor0));
    store_lanes(e, base + 0x10, mulps(factor, cofactor1));
    store_lanes(e, base + 0x20, mulps(factor, cofactor2));
}

// Typed from 00cd5270
pub fn jacobi_rotation_of_a_nonzero_element(
    e: &mut Engine,
    col: u32,
    row: u32,
    matrix: Ptr,
    out: Ptr,
) {
    let element = matrix
        .addr()
        .wrapping_add(col.wrapping_mul(16).wrapping_add(row.wrapping_mul(4)));
    e.mem.set_u32(out.addr() + 8, row);
    e.mem.set_u32(out.addr() + 0xc, col);
    let a_bits = e.mem.u32(element);
    // FCOM float [element] against 0.0: equal only when ordered and equal.
    if x87_m32(a_bits) == 0.0 {
        e.mem.set_u32(out.addr(), 1.0f32.to_bits());
        e.mem.set_u32(out.addr() + 4, 0);
        return;
    }
    let diagonal = x87_load32(
        e.mem
            .u32(matrix.addr().wrapping_add(col.wrapping_mul(0x14))),
    );
    let other_diagonal = x87_m32(
        e.mem
            .u32(matrix.addr().wrapping_add(row.wrapping_mul(0x14))),
    );
    let difference = rounded(diagonal - other_diagonal);
    let twice = rounded(x87_load32(a_bits) + x87_load32(a_bits));
    let theta_bits = store_float(rounded(difference / twice));
    let theta = x87_load32(theta_bits);
    let square = rounded(rounded(theta * theta) + e.mem.f64(ONE_F64));
    let root_input = x87_load32(store_float(square));
    let root_bits = x87_quiet_bits(store_float(e.call(X87_SQRT, &args![root_input]).f64()));
    let root = x87_m32(root_bits);
    // FCOM sets bit 0 of the status word for "below" and for unordered.
    let x = if theta.is_nan() || theta < 0.0 {
        rounded(theta - root)
    } else {
        rounded(theta + root)
    };
    let t_bits = store_float(rounded(1.0 / x));
    let t = x87_load32(t_bits);
    let sum = rounded(1.0 + rounded(t * t));
    let sum_root_input = x87_load32(store_float(sum));
    let sum_root_bits = store_float(e.call(X87_SQRT, &args![sum_root_input]).f64());
    let c_bits = store_float(rounded(1.0 / x87_load32(sum_root_bits)));
    let c = x87_load32(c_bits);
    e.mem.set_u32(out.addr(), x87_quiet_bits(c_bits));
    let s_bits = store_float(rounded(c * x87_m32(t_bits)));
    e.mem.set_u32(out.addr() + 4, s_bits);
}

// Typed from 00cd5340
pub fn frobenius_norm(e: &mut Engine, matrix: Ptr) -> f64 {
    let mut accumulator = 0.0f32.to_bits();
    for row in 0..3u32 {
        let base = matrix.addr() + 4 * row;
        let x0 = x87_load32(e.mem.u32(base));
        let x1 = x87_load32(e.mem.u32(base + 0x10));
        let x2 = x87_load32(e.mem.u32(base + 0x20));
        accumulator = store_float(rounded(rounded(x0 * x0) + x87_load32(accumulator)));
        accumulator = store_float(rounded(rounded(x1 * x1) + x87_m32(accumulator)));
        accumulator = store_float(rounded(rounded(x2 * x2) + x87_m32(accumulator)));
    }
    let root = e.call(X87_SQRT, &args![x87_load32(accumulator)]).f64();
    x87_load32(store_float(root))
}

// Typed from 00cd53a0
pub fn off_diagonal_norm_ignores_the_diagonal(e: &mut Engine, matrix: Ptr) -> f64 {
    let mut accumulator = 0.0f32.to_bits();
    for row in 0..3u32 {
        for column in 0..3u32 {
            if column == row {
                continue;
            }
            let value = x87_load32(e.mem.u32(matrix.addr() + 0x10 * column + 4 * row));
            accumulator = store_float(rounded(rounded(value * value) + x87_m32(accumulator)));
        }
    }
    let root = e.call(X87_SQRT, &args![x87_load32(accumulator)]).f64();
    x87_load32(store_float(root))
}

// Typed from 00cd54d0
pub fn rotation_matrix_from_a_record(e: &mut Engine, record: Ptr, out: Ptr) {
    let (base, record) = (out.addr(), record.addr());
    for column in 0..3u32 {
        store_lanes(e, base + 0x10 * column, [0.0; 4]);
    }
    for offset in [0, 0x14, 0x28] {
        e.mem.set_u32(base + offset, 1.0f32.to_bits());
    }
    let p = e.mem.u32(record + 8);
    let c_bits = x87_quiet_bits(e.mem.u32(record));
    let diagonal = p.wrapping_mul(5).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(diagonal), c_bits);
    let p = e.mem.u32(record + 8);
    let q = e.mem.u32(record + 0xc);
    let s_bits = x87_quiet_bits(e.mem.u32(record + 4));
    let above = p.wrapping_add(q.wrapping_mul(4)).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(above), s_bits);
    let q = e.mem.u32(record + 0xc);
    let negated = x87_quiet_bits(e.mem.u32(record + 4)) ^ 0x8000_0000;
    let p = e.mem.u32(record + 8);
    let below = q.wrapping_add(p.wrapping_mul(4)).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(below), negated);
    let q = e.mem.u32(record + 0xc);
    let c_bits = x87_quiet_bits(e.mem.u32(record));
    let diagonal = q.wrapping_mul(5).wrapping_mul(4);
    e.mem.set_u32(base.wrapping_add(diagonal), c_bits);
}

// Typed from 00cd55b0
pub fn hk_matrix3_set_mul_ov2(e: &mut Engine, this: Ptr, a: Ptr, b: Ptr) {
    let columns = [
        load_lanes(e, a.addr()),
        load_lanes(e, a.addr() + 0x10),
        load_lanes(e, a.addr() + 0x20),
    ];
    for column in (0..3u32).rev() {
        let v = load_lanes(e, b.addr() + 0x10 * column);
        let result: Lanes = std::array::from_fn(|lane| {
            (v[0] * columns[0][lane] + v[1] * columns[1][lane]) + v[2] * columns[2][lane]
        });
        store_lanes(e, this.addr() + 0x10 * column, result);
    }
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
