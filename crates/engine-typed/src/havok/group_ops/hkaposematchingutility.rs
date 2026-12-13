use super::{load_bits, load_vec, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn cross(x: Vec4, a: Vec4) -> Vec4 {
    sub4(mul4(c9(x), d2(a)), mul4(d2(x), c9(a)))
}
fn cross_swapped(x: Vec4, a: Vec4) -> Vec4 {
    sub4(mul4(d2(x), c9(a)), mul4(c9(x), d2(a)))
}
fn normalised(e: &Engine, v: Vec4) -> Vec4 {
    mul4(splat(inverse_length(e, sum3(mul4(v, v)))), v)
}
fn point(e: &Engine, utility: u32, base: u32, offset: u32) -> Vec4 {
    let index = i32::from(e.mem.i16(utility + offset));
    load_vec(e, base.wrapping_add((index as u32).wrapping_mul(0x30)))
}
fn c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}
fn mul4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(x: f32) -> Vec4 {
    [x; 4]
}
fn sub4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn inverse_length(e: &Engine, sum: f32) -> f32 {
    let zero: f32 = e.global(ZERO_F32);
    let three: f32 = e.global(THREE_F32);
    let half: f32 = e.global(HALF_F32);
    let estimate = rsqrt_estimate(sum);
    let step = three - (sum * estimate) * estimate;
    let value = (half * estimate) * step;
    if sum == zero {
        0.0
    } else {
        value
    }
}
const HALF_F32: u32 = 0x0101_6248;
const THREE_F32: u32 = 0x0101_7718;
const ZERO_F32: u32 = 0x0101_1d78;

type Vec4 = [f32; 4];
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}

const ABS_MASK: u32 = 0x0101_7d10;
const SIGN_BITS_XYZ: u32 = 0x010c_4c00;
fn not_greater(a: f32, b: f32) -> bool {
    a <= b || a.is_nan() || b.is_nan()
}
fn xor_bits(v: Vec4, mask: [u32; 4]) -> Vec4 {
    std::array::from_fn(|lane| f32::from_bits(v[lane].to_bits() ^ mask[lane]))
}
fn add4(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn rotate_half(e: &Engine, q: Vec4, v: Vec4) -> Vec4 {
    let dot = dot3(q, v);
    let cross = sub4(
        mul4(rotate_lanes_c9(q), rotate_lanes_d2(v)),
        mul4(rotate_lanes_d2(q), rotate_lanes_c9(v)),
    );
    let w = splat(q[3]);
    let scaled = mul4(cross, w);
    let half = mul4(add4(mul4(w, w), load_vec(e, NEG_HALF_LANES)), v);
    let along = mul4(splat(dot), q);
    add4(scaled, add4(half, along))
}
const NEG_HALF_LANES: u32 = 0x010c_71e0;
fn rotate_lanes_c9(v: Vec4) -> Vec4 {
    shufps(v, v, 0xc9)
}
fn rotate_lanes_d2(v: Vec4) -> Vec4 {
    shufps(v, v, 0xd2)
}

fn dot3(a: Vec4, b: Vec4) -> f32 {
    sum3(zip_with(a, b, |x, y| x * y))
}
const WORST_DISTANCE: u32 = 0x0104_da48;
const DECOMPOSE_REST_AXIS: u32 = 0x00cb_2ca0;
const IDENTITY_QUATERNION: u32 = 0x010c_71b0;
const QUATERNION_PRODUCT: u32 = 0x00c7_4ac0;
const SCALE_FILL: u32 = 0x0101_2068;
fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
// Typed from 00ce0d30
pub fn hka_pose_matching_utility_compute_orientation(
    e: &mut Engine,
    this: Ptr,
    base: Ptr,
    out: Ptr,
) {
    let utility = this.addr();
    let base = base.addr();
    let origin = point(e, utility, base, 0x20);
    let axis_a = normalised(e, sub4(point(e, utility, base, 0x22), origin));
    let axis_b = normalised(e, sub4(point(e, utility, base, 0x24), origin));
    let axis_c = normalised(e, cross(axis_b, axis_a));
    let axis_e = normalised(e, cross(axis_c, axis_a));
    let axis_f = cross_swapped(axis_e, axis_a);
    e.with_stack(0x40, |e, frame| {
        let f = frame.addr();
        store_vec(e, f + 0x10, axis_e);
        store_vec(e, f + 0x20, axis_f);
        store_vec(e, f + 0x30, axis_a);
        typed_call!(
            FAMILY,
            0x00cb_26e0,
            crate::havok::link_ops::hkquaternion::hk_quaternion_set(
                e,
                Ptr::new(f),
                Ptr::new(f + 0x10)
            )
        );
        copy_vec(e, f, out.addr());
    });
}

// Typed from 00ce0ff0
pub fn hk_remove_twist(e: &mut Engine, reference: Ptr, quaternion: Ptr) {
    let reference_at = reference.addr();
    let quaternion_at = quaternion.addr();
    let r = load_vec(e, reference_at);
    let mask = load_bits(e, ABS_MASK);
    let abs: Vec4 = std::array::from_fn(|lane| f32::from_bits(r[lane].to_bits() & mask[lane]));
    let largest: usize = if not_greater(abs[1], abs[0]) {
        if not_greater(abs[2], abs[0]) {
            0
        } else {
            2
        }
    } else if not_greater(abs[2], abs[1]) {
        1
    } else {
        2
    };
    let mut axis = [0.0f32; 4];
    axis[(largest + 1) % 3] = 1.0;
    let q = load_vec(e, quaternion_at);
    let half = rotate_half(e, q, axis);
    let turned = add4(half, half);
    let third = normalised(e, cross(turned, r));
    let matrix_third = cross_swapped(third, r);
    e.with_stack(0x60, |e, frame| {
        let f = frame.addr();
        store_vec(e, f + 0x30, matrix_third);
        store_vec(e, f + 0x40, r);
        store_vec(e, f + 0x50, third);
        typed_call!(
            FAMILY,
            0x00cb_26e0,
            crate::havok::link_ops::hkquaternion::hk_quaternion_set(
                e,
                Ptr::new(f + 0x10),
                Ptr::new(f + 0x30)
            )
        );
        let twist = xor_bits(load_vec(e, f + 0x10), load_bits(e, SIGN_BITS_XYZ));
        store_vec(e, f, twist);
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(f + 0x20),
                Ptr::new(f),
                Ptr::new(quaternion_at)
            )
        );
        copy_vec(e, f + 0x20, quaternion_at);
    });
}

// Typed from 00ce11f0
pub fn hka_pose_matching_utility_find_best_candidate_pose_index(
    e: &mut Engine,
    this: Ptr,
    base: Ptr,
    best: Ptr,
) -> i32 {
    let utility = this.addr();
    let best = best.addr();
    let orientation = e.with_stack(0x10, |e, q| {
        typed_call!(FAMILY,0x00ce_0d30, crate::havok::group_ops::hkaposematchingutility::hka_pose_matching_utility_compute_orientation(e, Ptr::new(utility), base, q));
        typed_call!(FAMILY,0x00ce_0ff0, crate::havok::group_ops::hkaposematchingutility::hk_remove_twist(e, Ptr::new(utility + 0x10), q));
        load_vec(e, q.addr())
    });
    let start = x87_quiet_bits(e.mem.u32(WORST_DISTANCE));
    e.mem.set_u32(best, start);
    let mut found = -1;
    let mut index = 0i32;
    if (e.mem.u32(utility + 4) as i32) > 0 {
        loop {
            let candidate = load_vec(e, e.mem.u32(utility).wrapping_add(0x20 * index as u32));
            let m = mul4(candidate, orientation);
            let dot = (m[3] + m[1]) + (m[2] + m[0]);
            let distance = crate::native::to_float(1.0 - f64::from(dot.abs()));
            if x87_quiet(e.mem.f32(best)) > distance {
                e.mem.set_f32(best, distance);
                found = index;
            }
            index += 1;
            if index >= e.mem.u32(utility + 4) as i32 {
                break;
            }
        }
    }
    found
}

// Typed from 00ce12a0
pub fn hka_pose_matching_utility_compute_reference_frame(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
    out1: Ptr,
    out2: Ptr,
) {
    let utility = this.addr();
    let (first, second) = (first.addr(), second.addr());
    let (out1, out2) = (out1.addr(), out2.addr());
    e.with_stack(0x50, |e, frame| {
        let f = frame.addr();
        let (orientation1, orientation2) = (f, f + 0x10);
        let (zero, fill, angle) = (f + 0x20, f + 0x30, f + 0x40);
        typed_call!(FAMILY,0x00ce_0d30, crate::havok::group_ops::hkaposematchingutility::hka_pose_matching_utility_compute_orientation(e, Ptr::new(utility), Ptr::new(first), Ptr::new(orientation1)));
        typed_call!(FAMILY,0x00ce_0d30, crate::havok::group_ops::hkaposematchingutility::hka_pose_matching_utility_compute_orientation(e, Ptr::new(utility), Ptr::new(second), Ptr::new(orientation2)));
        store_vec(e, out2, [0.0; 4]);
        store_vec(e, zero, [0.0; 4]);
        copy_vec(e, IDENTITY_QUATERNION, out2 + 0x10);
        let filler = e.mem.u32(SCALE_FILL);
        store_bits(e, out2 + 0x20, [filler; 4]);
        store_bits(e, fill, [filler; 4]);
        let offset = (i32::from(e.mem.i16(utility + 0x20)) as u32).wrapping_mul(0x30);
        let second_point = load_vec(e, second.wrapping_add(offset));
        store_vec(e, out2, second_point);
        e.call(
            QUATERNION_PRODUCT,
            &args![out2 + 0x10, orientation2, orientation1],
        );
        let rotation = load_vec(e, out2 + 0x10);
        let first_point = load_vec(e, first.wrapping_add(offset));
        let half = rotate_half(e, rotation, first_point);
        let moved = sub4(load_vec(e, out2), add4(half, half));
        store_vec(e, out2, moved);
        copy_vec(e, zero, out1);
        copy_vec(e, IDENTITY_QUATERNION, out1 + 0x10);
        copy_vec(e, fill, out1 + 0x20);
        for part in [0, 0x10, 0x20] {
            copy_vec(e, out2 + part, out1 + part);
        }
        e.call(
            DECOMPOSE_REST_AXIS,
            &args![out1 + 0x10, utility + 0x10, fill, angle],
        );
        let turn = x87_quiet(e.mem.f32(angle));
        typed_call!(FAMILY,0x00cb_2450, crate::havok::world::set_axis_angle(e, Ptr::new(out1 + 0x10), Ptr::new(utility + 0x10), turn));
    });
}

// Typed from 00ce1420
pub fn hka_pose_matching_utility_add_candidate_pose(
    e: &mut Engine,
    this: Ptr,
    base: Ptr,
    extra_word: u32,
    extra_float: f32,
) -> i32 {
    let list = this.addr();
    let extra_float = x87_quiet(extra_float);
    e.with_stack(0x20, |e, entry| {
        let q = entry.addr();
        e.mem.set_f32(q + 0x14, extra_float);
        e.mem.set_u32(q + 0x10, extra_word);
        typed_call!(FAMILY,0x00ce_0d30, crate::havok::group_ops::hkaposematchingutility::hka_pose_matching_utility_compute_orientation(e, Ptr::new(list), base, Ptr::new(q)));
        typed_call!(FAMILY,0x00ce_0ff0, crate::havok::group_ops::hkaposematchingutility::hk_remove_twist(e, Ptr::new(list + 0x10), Ptr::new(q)));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let capacity = e.mem.u32(list + 8) & 0x3fff_ffff;
        if e.mem.u32(list + 4) == capacity {
            let allocator = e.mem.u32(router + 0x10);
            typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(list), 0x20u32 as i32));
        }
        let slot = e
            .mem
            .u32(list + 4)
            .wrapping_mul(0x20)
            .wrapping_add(e.mem.u32(list));
        if slot != 0 {
            for k in 0..8 {
                let word = e.mem.u32(q + 4 * k);
                e.mem.set_u32(slot + 4 * k, word);
            }
        }
    });
    let size = e.mem.u32(list + 4).wrapping_add(1);
    e.mem.set_u32(list + 4, size);
    size.wrapping_sub(1) as i32
}
