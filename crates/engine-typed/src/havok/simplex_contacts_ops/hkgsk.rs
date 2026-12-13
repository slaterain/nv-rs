use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn below_zero_mask(v: Vec4) -> u32 {
    (0..3).fold(0, |mask, i| mask | (u32::from(v[i] < 0.0) << i))
}
fn copy_vec4(e: &mut Engine, from: u32, to: u32) {
    let v = load_vec4(e, from);
    store_vec4(e, to, v);
}
fn crossing_point(e: &Engine, a0: Vec4, a1: Vec4, s0: f32, s1: f32) -> Vec4 {
    let t = [s0 / (s0 - s1); 4];
    let ones = load_vec4(e, ONES);
    add4(mul4(sub4(ones, t), a0), mul4(a1, t))
}
fn swap_vec4(e: &mut Engine, first: u32, second: u32) {
    let a = load_vec4(e, first);
    let b = load_vec4(e, second);
    store_vec4(e, first, b);
    store_vec4(e, second, a);
}
fn triangle_numerators(p: Vec4, a: Vec4, b: Vec4, c: Vec4) -> (Vec4, Vec4) {
    let ab = sub4(c, b);
    let ca = sub4(a, c);
    let ba = sub4(b, a);
    let normal = cross(ab, ca);
    let first = mul4(cross(sub4(p, b), ab), normal);
    let second = mul4(cross(sub4(p, c), ca), normal);
    let third = mul4(cross(sub4(p, a), ba), normal);
    (lane_sums(first, second, third), normal)
}
const ONES: u32 = 0x010e_c7f0;
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    sub4(
        mul4(rotate_c9(a), rotate_d2(b)),
        mul4(rotate_d2(a), rotate_c9(b)),
    )
}
fn lane_sums(u: Vec4, v: Vec4, w: Vec4) -> Vec4 {
    let low = unpcklps(u, v);
    let high = unpckhps(u, v);
    let first = movlhps(low, w);
    let second = shufps(movhlps(first, low), w, 0xd4);
    let third = shufps(high, w, 0xe4);
    add4(third, add4(second, first))
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
type Vec4 = [f32; 4];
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
fn float_to_x87(value: f32) -> f64 {
    let bits = crate::havok::quiet_bits(value.to_bits());
    if f32::from_bits(bits).is_nan() {
        let sign = u64::from(bits >> 31) << 63;
        f64::from_bits(sign | 0x7ff0_0000_0000_0000 | (u64::from(bits & 0x007f_ffff) << 29))
    } else {
        f64::from(value)
    }
}
fn load_vec4(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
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
fn test_parity_even(ah: u8, mask: u8) -> bool {
    (ah & mask).count_ones() % 2 == 0
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
const PENETRATION_FLOAT: u32 = 0x010d_bb58;
const SMALL_EPSILON: u32 = 0x0101_41cc;
const TAG_MASK: u32 = 0xc0ff_ffff;
const SOLVE_PENETRATION: u32 = 0x00e6_3770;
// Typed from 00e4bbe0
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_gsk_process_edge_triangle(
    e: &mut Engine,
    this: u32,
    a: u32,
    b: u32,
    out_a: u32,
    out_b: u32,
    use_triangle: u8,
    extra: u32,
) -> u32 {
    if use_triangle != 0 {
        let b0 = load_vec4(e, b);
        let b2 = load_vec4(e, b + 0x20);
        let b1 = load_vec4(e, b + 0x10);
        let a0 = load_vec4(e, a);
        let a1 = load_vec4(e, a + 0x10);
        let e12 = sub4(b1, b2);
        let e02 = sub4(b0, b2);
        let normal = sub4(
            mul4(rotate_d2(e02), rotate_c9(e12)),
            mul4(rotate_c9(e02), rotate_d2(e12)),
        );
        let s0 = sum3(mul4(sub4(a0, b0), normal));
        let s1 = sum3(mul4(sub4(a1, b0), normal));
        if (s0 * s1).to_bits() >> 31 != 0 {
            let crossing = crossing_point(e, a0, a1, s0, s1);
            let (numerators, _) = triangle_numerators(crossing, b0, b1, b2);
            if below_zero_mask(numerators) == 7 {
                return 1;
            }
        } else {
            let first = crate::havok::quiet(s0 * s0);
            let second = crate::havok::quiet(s1 * s1);
            if !test_parity_even(compare_flags(float_to_x87(second), float_to_x87(first)), 5) {
                swap_vec4(e, a, a + 0x10);
                swap_vec4(e, a + 0x40, a + 0x50);
            }
            let result = typed_call!(
                FAMILY,
                0x00e4_da90,
                crate::havok::dispatch_ops::hkgsk::hk_gsk_check_triangle_boundaries_1(
                    e,
                    this,
                    a,
                    b,
                    this + 0x120
                )
            );
            if result == 7 {
                e.mem.set_u32(out_a, 1);
                return 0;
            }
        }
        // Each closest-points result of 00d22e40 is 0x30 bytes (its distance at +0x20): the
        // exe keeps them at ESP+0x64 and ESP+0x94 of its `SUB ESP,0xc4` frame (direction at
        // +0x14, edges at +0x34 and +0x44), so the second result runs to +0x90 here.
        return e.with_stack(0x90, |e, frame| {
            let base = frame.addr();
            let direction = base;
            let edge_12 = base + 0x10;
            let edge_02 = base + 0x20;
            let first_result = base + 0x30;
            let second_result = base + 0x60;
            let a0 = load_vec4(e, a);
            let a1 = load_vec4(e, a + 0x10);
            store_vec4(e, direction, sub4(a1, a0));
            store_vec4(e, edge_12, e12);
            store_vec4(e, edge_02, e02);
            typed_call!(
                FAMILY,
                0x00d2_2e40,
                crate::havok::gsk::closest_segments(
                    e,
                    Ptr::new(a),
                    Ptr::new(direction),
                    Ptr::new(b + 0x20),
                    Ptr::new(edge_12),
                    Ptr::new(first_result)
                )
            );
            typed_call!(
                FAMILY,
                0x00d2_2e40,
                crate::havok::gsk::closest_segments(
                    e,
                    Ptr::new(a),
                    Ptr::new(direction),
                    Ptr::new(b + 0x20),
                    Ptr::new(edge_02),
                    Ptr::new(second_result)
                )
            );
            let first_distance = e.mem.f32(first_result + 0x20);
            let second_distance = e.mem.f32(second_result + 0x20);
            let index = if test_parity_even(
                compare_flags(float_to_x87(second_distance), float_to_x87(first_distance)),
                5,
            ) {
                0
            } else {
                1
            };
            copy_vec4(e, b + 0x20, b + 0x10 * index);
            copy_vec4(e, b + 0x60, b + 0x10 * (index + 4));
            e.mem.set_u32(out_b, 2);
            2
        });
    }
    let old = load_vec4(e, this);
    let a0 = load_vec4(e, a);
    let b0 = load_vec4(e, b);
    let normal = load_vec4(e, this + 0x120);
    let s0 = sum3(mul4(sub4(a0, b0), normal));
    let a1 = load_vec4(e, a + 0x10);
    let s1 = sum3(mul4(sub4(a1, b0), normal));
    if (s0 * s1).to_bits() >> 31 != 0 {
        let b1 = load_vec4(e, b + 0x10);
        let b2 = load_vec4(e, b + 0x20);
        let crossing = crossing_point(e, a0, a1, s0, s1);
        let (numerators, _) = triangle_numerators(crossing, b0, b1, b2);
        if below_zero_mask(numerators) == 7 {
            return 1;
        }
    }
    let result = typed_call!(
        FAMILY,
        0x00e4_dc70,
        crate::havok::dispatch_ops::hkgsk::hk_gsk_check_triangle_boundaries_0(
            e,
            this,
            a + 0x10,
            b,
            this + 0x120
        )
    );
    if result == 7 {
        e.mem.set_u32(out_a, 1);
        copy_vec4(e, a + 0x10, a);
        copy_vec4(e, a + 0x50, a + 0x40);
        e.mem.set_u32(this + 0x14, extra);
        return 0;
    }
    e.mem.set_u32(out_b, 2);
    let new = load_vec4(e, this);
    let replace_b0 = |e: &mut Engine| {
        copy_vec4(e, b + 0x20, b);
        copy_vec4(e, b + 0x60, b + 0x40);
    };
    let replace_b1 = |e: &mut Engine| {
        copy_vec4(e, b + 0x20, b + 0x10);
        copy_vec4(e, b + 0x60, b + 0x50);
    };
    // The products compared (as `float`s through the x87 stack): `left` is pushed first and
    // `right` last, and `FCOMPP` compares `right` with `left`.
    let compare = |left: f32, right: f32| {
        let left = crate::havok::quiet(left);
        let right = crate::havok::quiet(right);
        compare_flags(float_to_x87(right), float_to_x87(left))
    };
    match result {
        6 => replace_b0(e),
        5 => replace_b1(e),
        3 => {}
        1 => {
            let flags = compare(old[2] * (new[1] - old[1]), old[1] * (new[2] - old[2]));
            if test_parity_even(flags, 5) {
                replace_b1(e);
            }
        }
        2 => {
            let flags = compare(old[0] * (new[2] - old[2]), old[2] * (new[0] - old[0]));
            if !test_parity_even(flags, 5) {
                replace_b0(e);
            }
        }
        4 => {
            let flags = compare(old[1] * (new[0] - old[0]), old[0] * (new[1] - old[1]));
            if test_parity_even(flags, 5) {
                replace_b0(e);
            } else {
                replace_b1(e);
            }
        }
        _ => replace_b0(e),
    }
    2
}

// Typed from 00e4c230
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_gsk_handle_penetration(
    e: &mut Engine,
    this: u32,
    first: u32,
    second: u32,
    matrix: u32,
    count_a: u32,
    count_b: u32,
    direction: u32,
) -> u32 {
    let na = e.mem.i32(count_a);
    let nb = e.mem.i32(count_b);
    let slot = |k: u32| this + 0x10 * k;
    let mut kind = 4u32;
    if nb >= 3 {
        if nb > 3 {
            copy_vec4(e, slot(2), slot(5));
            copy_vec4(e, slot(2), slot(3));
            copy_vec4(e, slot(2), slot(4));
        } else if na > 1 {
            copy_vec4(e, slot(3), slot(5));
            copy_vec4(e, slot(0xe), slot(0x11));
            copy_vec4(e, slot(0xa), slot(0xd));
            copy_vec4(e, slot(2), slot(3));
            copy_vec4(e, slot(2), slot(4));
        } else {
            copy_vec4(e, slot(2), slot(3));
            kind = 3;
            copy_vec4(e, slot(2), slot(4));
        }
    } else {
        let mut tail = false;
        if na >= 3 {
            if na > 3 {
                copy_vec4(e, slot(0xe), slot(0x11));
                copy_vec4(e, slot(0xa), slot(0xd));
            } else if nb > 1 {
                copy_vec4(e, slot(2), slot(5));
                copy_vec4(e, slot(0xf), slot(0x11));
                copy_vec4(e, slot(0xb), slot(0xd));
            } else {
                kind = 3;
            }
            tail = true;
        }
        if tail {
            let low = load_vec4(e, slot(0xe));
            let high = load_vec4(e, slot(0xa));
            store_vec4(e, slot(0xf), low);
            store_vec4(e, slot(0xb), high);
            store_vec4(e, slot(0x10), low);
            store_vec4(e, slot(0xc), high);
        } else {
            let na_u = na as u32;
            let nb_u = nb as u32;
            let temp = load_vec4(e, slot(2));
            store_vec4(e, slot(na_u.wrapping_add(2)), temp);
            store_vec4(e, slot(na_u.wrapping_add(3)), temp);
            let temp = load_vec4(e, slot(0xe));
            store_vec4(e, slot(nb_u.wrapping_add(0xe)), temp);
            store_vec4(e, slot(nb_u.wrapping_add(0xf)), temp);
            let temp = load_vec4(e, slot(0xa));
            store_vec4(e, slot(nb_u.wrapping_add(0xa)), temp);
            store_vec4(e, slot(nb_u.wrapping_add(0xb)), temp);
            kind = 1;
        }
    }
    let epsilon = crate::havok::quiet(e.mem.f32(SMALL_EPSILON));
    let extra_float = crate::havok::quiet(e.mem.f32(PENETRATION_FLOAT));
    let diffs = [
        sub4(load_vec4(e, slot(2)), load_vec4(e, slot(0xa))),
        sub4(load_vec4(e, slot(3)), load_vec4(e, slot(0xb))),
        sub4(load_vec4(e, slot(4)), load_vec4(e, slot(0xc))),
        sub4(load_vec4(e, slot(5)), load_vec4(e, slot(0xd))),
    ];
    let count = e.with_stack(0xb0, |e, block| {
        let at = block.addr();
        for k in 0..4u32 {
            copy_vec4(e, matrix + 0x10 * k, at + 0x10 * k);
        }
        store_vec4(e, at + 0x40, [epsilon; 4]);
        e.mem.set_f32(at + 0x50, extra_float);
        e.mem.set_u32(at + 0x54, first);
        e.mem.set_u32(at + 0x58, second);
        e.mem.set_u32(at + 0x5c, 0);
        e.mem.set_u32(at + 0x60, this + 0x20);
        e.mem.set_u32(at + 0x64, this + 0xe0);
        e.mem.set_u32(at + 0x68, at + 0x70);
        e.mem.set_u32(at + 0x6c, kind);
        for (k, diff) in diffs.into_iter().enumerate() {
            store_vec4(
                e,
                at + 0x70 + 0x10 * u32::try_from(k).expect("index fits in a game word"),
                diff,
            );
        }
        e.call(SOLVE_PENETRATION, &args![block, direction]).u32()
    });
    if count == 5 {
        typed_call!(FAMILY,0x00e6_2740, crate::havok::link_ops::support_116_builds_the_matrix_and_the_normal::searches_the_penetration_direction_by_halving_steps(e, Ptr::new(first), Ptr::new(second), Ptr::new(matrix), Ptr::new(this + 0x20), Ptr::new(this + 0xe0), Ptr::new(direction)));
        e.mem.set_u32(count_a, 1);
        e.mem.set_u32(count_b, 1);
        copy_vec4(e, direction, this + 0x120);
        return count_a;
    }
    e.mem.set_u32(count_a, 3);
    e.mem.set_u32(count_b, 3);
    let tag = |e: &Engine, at: u32| e.mem.u32(this + at) & TAG_MASK;
    if tag(e, 0x3c) == tag(e, 0x4c) || tag(e, 0x2c) == tag(e, 0x4c) {
        let value = e.mem.i32(count_a).wrapping_sub(1);
        e.mem.set_i32(count_a, value);
    }
    let remaining = e.mem.i32(count_a);
    if remaining >= 2 && (e.mem.u32(this + 0x2c) ^ e.mem.u32(this + 0x3c)) & TAG_MASK == 0 {
        let lowered = remaining - 1;
        e.mem.set_i32(count_a, lowered);
        copy_vec4(e, slot((lowered as u32).wrapping_add(2)), slot(2));
    }
    if tag(e, 0xfc) == tag(e, 0x10c) || tag(e, 0xec) == tag(e, 0x10c) {
        let value = e.mem.i32(count_b).wrapping_sub(1);
        e.mem.set_i32(count_b, value);
    }
    let remaining = e.mem.i32(count_b);
    if remaining >= 2 && (e.mem.u32(this + 0xec) ^ e.mem.u32(this + 0xfc)) & TAG_MASK == 0 {
        let lowered = remaining - 1;
        e.mem.set_i32(count_b, lowered);
        copy_vec4(e, slot((lowered as u32).wrapping_add(0xe)), slot(0xe));
    }
    let rows = [0, 1, 2, 3].map(|k| load_vec4(e, matrix + 0x10 * k));
    let mut k = e.mem.i32(count_b) - 1;
    while k >= 0 {
        let v = load_vec4(e, slot(k as u32 + 0xe));
        let transformed = add4(
            add4(mul4([v[1]; 4], rows[1]), mul4([v[0]; 4], rows[0])),
            add4(mul4([v[2]; 4], rows[2]), rows[3]),
        );
        store_vec4(e, slot(k as u32 + 0xa), transformed);
        k -= 1;
    }
    let na = e.mem.i32(count_a);
    let nb = e.mem.i32(count_b);
    if na.wrapping_add(nb) <= 4 {
        copy_vec4(e, direction, this + 0x120);
        return na as u32;
    }
    if na <= nb {
        e.mem.set_i32(count_b, 3);
        e.mem.set_i32(count_a, 1);
        copy_vec4(e, direction, this + 0x120);
        return direction;
    }
    e.mem.set_i32(count_a, 3);
    e.mem.set_i32(count_b, 1);
    copy_vec4(e, direction, this + 0x120);
    na as u32
}
