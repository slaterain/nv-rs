use super::sum3;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
fn ld(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn refined_rsqrt(e: &Engine, length_squared: f32) -> f32 {
    let estimate = rsqrt_estimate(length_squared);
    let half = e.mem.f32(HALF);
    let three = e.mem.f32(THREE);
    if length_squared == e.mem.f32(ZERO) {
        0.0
    } else {
        (half * estimate) * (three - (length_squared * estimate) * estimate)
    }
}
fn st(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}

fn triangle_normal(e: &Engine, triangle: u32) -> Vec4 {
    let p2 = ld(e, triangle + 0x20);
    let p1 = ld(e, triangle + 0x10);
    let p0 = ld(e, triangle);
    let side = vsub(p2, p1);
    let back = vsub(p0, p2);
    vsub(
        vmul(shufps(back, back, 0xd2), shufps(side, side, 0xc9)),
        vmul(shufps(back, back, 0xc9), shufps(side, side, 0xd2)),
    )
}
fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn with_sign_of(e: &Engine, v: Vec4, reference: f32) -> Vec4 {
    let sign = andps([reference; 4], mask_at(e, SIGN_MASK));
    xorps(v, sign.map(f32::to_bits))
}
const HALF: u32 = 0x0101_6248;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE: u32 = 0x0101_7718;
type Vec4 = [f32; 4];
const ZERO: u32 = 0x0101_1d78;
fn andps(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() & mask[i]))
}
fn mask_at(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.u32(at + o))
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |v: Vec4, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn xorps(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() ^ mask[i]))
}
fn segment_segment_contact(
    e: &mut Engine,
    segment_a: u32,
    segment_b: u32,
    reference: u32,
    normal_out: u32,
    closest_out: u32,
) {
    e.with_stack(0x50, |e, frame| {
        let x = frame.addr();
        let (direction_b, direction_a, closest) = (x, x + 0x10, x + 0x20);
        let a0 = ld(e, segment_a);
        let direction = vsub(ld(e, segment_a + 0x10), a0);
        st(e, direction_a, direction);
        let b0 = ld(e, segment_b);
        let direction = vsub(ld(e, segment_b + 0x10), b0);
        st(e, direction_b, direction);
        typed_call!(
            FAMILY,
            0x00d2_2e40,
            crate::havok::gsk::closest_segments(
                e,
                Ptr::new(segment_a),
                Ptr::new(direction_a),
                Ptr::new(segment_b),
                Ptr::new(direction_b),
                Ptr::new(closest)
            )
        );
        let dir_b = ld(e, direction_b);
        let dir_a = ld(e, direction_a);
        let squares = vadd(vmul(dir_b, dir_b), vmul(dir_a, dir_a));
        let normal = vsub(
            vmul(shufps(dir_b, dir_b, 0xd2), shufps(dir_a, dir_a, 0xc9)),
            vmul(shufps(dir_b, dir_b, 0xc9), shufps(dir_a, dir_a, 0xd2)),
        );
        let direction_squares = sum3(squares);
        let normal_squares = sum3(vmul(normal, normal));
        st(e, normal_out, normal);
        let limit = f64::from(direction_squares) * f64::from(direction_squares);
        if f64::from(normal_squares) * e.mem.f64(EDGE_TOLERANCE) > limit {
            let dot = sum3(vmul(ld(e, reference), normal));
            let signed = with_sign_of(e, normal, dot);
            let scale = refined_rsqrt(e, sum3(vmul(signed, signed)));
            st(e, normal_out, vmul([scale; 4], signed));
        } else {
            copy16(e, reference, normal_out);
        }
        let distance = sum3(vmul(
            vsub(ld(e, segment_a), ld(e, segment_b)),
            ld(e, normal_out),
        ));
        copy16(e, closest, closest_out);
        let normal = ld(e, normal_out);
        st(e, normal_out, [normal[0], normal[1], normal[2], distance]);
    });
}
const EDGE_TOLERANCE: u32 = 0x0101_6978;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn vadd(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn count(e: &Engine, at: u32) -> i32 {
    e.mem.i32(at)
}
const ONES: u32 = 0x010e_c7f0;
fn decrement(e: &mut Engine, at: u32) {
    let value = e.mem.u32(at).wrapping_sub(1);
    e.mem.set_u32(at, value);
}
fn load_float(e: &Engine, at: u32) -> f32 {
    x87_quiet(e.mem.f32(at))
}
const BIG_FLOAT: u32 = 0x0104_da48;
const EDGE_TABLE_FIRST: u32 = 0x010c_b440;
const EDGE_TABLE_SECOND: u32 = 0x010c_b442;
fn signed_byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at) as i8)
}
const PENETRATION_TOLERANCE: u32 = 0x0101_41cc;
fn masked_id(e: &Engine, at: u32) -> u32 {
    e.mem.u32(at) & 0xc0ff_ffff
}
// Typed from 00da8700
pub fn the_plane_helper_faces_the_normal_toward_the_reference_and_measures_the_point(
    e: &mut Engine,
    triangle: Ptr,
    normal_out: Ptr,
    reference: Ptr,
    distance_out: Ptr,
    point: Ptr,
) {
    let tr = triangle.addr();
    let normal = triangle_normal(e, tr);
    let scale = refined_rsqrt(e, sum3(vmul(normal, normal)));
    st(e, normal_out.addr(), normal);
    let dot = sum3(vmul(normal, ld(e, reference.addr())));
    let facing = vmul(with_sign_of(e, normal, dot), [scale; 4]);
    st(e, normal_out.addr(), facing);
    let offset = vmul(vsub(ld(e, point.addr()), ld(e, tr)), facing);
    st(
        e,
        distance_out.addr(),
        [sum3(offset), offset[2], offset[2], offset[2]],
    );
}

// Typed from 00da8820
pub fn the_segment_helper_uses_the_reference_for_a_small_cross_product(
    e: &mut Engine,
    segment_b: Ptr,
    normal_out: Ptr,
    segment_a: Ptr,
    reference: Ptr,
    closest_out: Ptr,
) {
    segment_segment_contact(
        e,
        segment_a.addr(),
        segment_b.addr(),
        reference.addr(),
        normal_out.addr(),
        closest_out.addr(),
    );
}

// Typed from 00da9210
pub fn segment_reduction_builds_a_perpendicular_when_the_point_is_between_the_ends(
    e: &mut Engine,
    simplex: Ptr,
    counter: Ptr,
    mode: u32,
    out: Ptr,
    point: Ptr,
) {
    let s = simplex.addr();
    let p = ld(e, point.addr());
    let v1 = ld(e, s + 0x10);
    let v0 = ld(e, s);
    let edge = vsub(v1, v0);
    let from_end = vsub(v1, p);
    let from_start = vsub(v0, p);
    let end_dot = sum3(vmul(from_end, edge));
    let start_dot = sum3(vmul(from_start, edge));
    let end_negative = end_dot.to_bits() >> 31;
    let start_negative = start_dot.to_bits() >> 31;
    if end_negative != start_negative {
        let estimate = rsqrt_estimate(sum3(vmul(edge, edge)));
        let unit = vmul([estimate; 4], edge);
        let cross = vsub(
            vmul(
                shufps(from_start, from_start, 0xd2),
                shufps(from_end, from_end, 0xc9),
            ),
            vmul(
                shufps(from_start, from_start, 0xc9),
                shufps(from_end, from_end, 0xd2),
            ),
        );
        let first = vmul(shufps(cross, cross, 0xc9), shufps(unit, unit, 0xd2));
        let second = vmul(shufps(cross, cross, 0xd2), shufps(unit, unit, 0xc9));
        let result = if mode == 1 {
            vsub(second, first)
        } else {
            vsub(first, second)
        };
        st(e, out.addr(), result);
        return;
    }
    if end_negative != 0 {
        copy16(e, s + 0x10, s);
        copy16(e, s + 0x50, s + 0x40);
    }
    let count = e.mem.u32(counter.addr()).wrapping_sub(1);
    e.mem.set_u32(counter.addr(), count);
    let first = ld(e, s);
    let result = if mode == 1 {
        vsub(p, first)
    } else {
        vsub(first, p)
    };
    st(e, out.addr(), result);
}

// Typed from 00da9340
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_gsk_process_edge_triangle(
    e: &mut Engine,
    this: Ptr,
    simplex: Ptr,
    triangle: Ptr,
    counter_a: Ptr,
    counter_b: Ptr,
    edge_mode: u8,
    value: u32,
) -> u32 {
    let t = this.addr();
    let s = simplex.addr();
    let tr = triangle.addr();
    e.with_stack(0xc0, |e, frame| {
        let f = frame.addr();
        if edge_mode != 0 {
            let t0 = ld(e, tr);
            let t2 = ld(e, tr + 0x20);
            let t1 = ld(e, tr + 0x10);
            let s0 = ld(e, s);
            let e12 = vsub(t1, t2);
            st(e, f + 0x40, e12);
            let e02 = vsub(t0, t2);
            let e12_zxy = shufps(e12, e12, 0xd2);
            let e12_yzx = shufps(e12, e12, 0xc9);
            let e02_yzx = shufps(e02, e02, 0xc9);
            let e02_zxy = shufps(e02, e02, 0xd2);
            let normal = vsub(vmul(e02_zxy, e12_yzx), vmul(e02_yzx, e12_zxy));
            let d0 = sum3(vmul(vsub(s0, t0), normal));
            st(e, f + 0x30, e02);
            let s1 = ld(e, s + 0x10);
            let d1 = sum3(vmul(vsub(s1, t0), normal));
            if (d0.to_bits() ^ d1.to_bits()) >> 31 != 0 {
                let fraction = d0 / (d0 - d1);
                let ones = ld(e, ONES);
                let point = vadd(vmul(vsub(ones, [fraction; 4]), s0), vmul(s1, [fraction; 4]));
                st(e, f + 0x10, point);
                let r = typed_call!(
                    FAMILY,
                    0x00da_8500,
                    crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                        e,
                        this,
                        Ptr::<()>::new(f + 0x10),
                        triangle,
                        0i32
                    )
                );
                if r == 7 {
                    return 1;
                }
            } else {
                if x87_quiet(d1.abs()) < x87_quiet(d0.abs()) {
                    for (a, b) in [(s, s + 0x10), (s + 0x40, s + 0x50)] {
                        let first = [0, 1, 2, 3].map(|i| e.mem.u32(a + 4 * i));
                        copy16(e, b, a);
                        for (i, word) in first.into_iter().enumerate() {
                            e.mem.set_u32(
                                b + 4 * u32::try_from(i).expect("index fits in a game word"),
                                word,
                            );
                        }
                    }
                }
                let r = typed_call!(
                    FAMILY,
                    0x00da_8500,
                    crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                        e, this, simplex, triangle, 1i32
                    )
                );
                if r == 7 {
                    decrement(e, counter_a.addr());
                    return 0;
                }
            }
            let s0 = ld(e, s);
            let s1 = ld(e, s + 0x10);
            st(e, f + 0x10, vsub(s1, s0));
            typed_call!(
                FAMILY,
                0x00d2_2e40,
                crate::havok::gsk::closest_segments(
                    e,
                    Ptr::new(s),
                    Ptr::new(f + 0x10),
                    Ptr::new(tr + 0x20),
                    Ptr::new(f + 0x40),
                    Ptr::new(f + 0x50)
                )
            );
            typed_call!(
                FAMILY,
                0x00d2_2e40,
                crate::havok::gsk::closest_segments(
                    e,
                    Ptr::new(s),
                    Ptr::new(f + 0x10),
                    Ptr::new(tr + 0x20),
                    Ptr::new(f + 0x30),
                    Ptr::new(f + 0x80)
                )
            );
            let first_distance = load_float(e, f + 0x70);
            let second_distance = load_float(e, f + 0xa0);
            let which = u32::from(second_distance < first_distance);
            copy16(e, tr + 0x20, tr + 16 * which);
            copy16(e, tr + 0x60, tr + 16 * (which + 4));
            decrement(e, counter_b.addr());
            return 2;
        }
        let t0 = ld(e, tr);
        let s1 = ld(e, s + 0x10);
        let normal = ld(e, t + 0x120);
        let saved = [0, 4, 8, 12].map(|o| e.mem.u32(t + 0x160 + o));
        let e1 = sum3(vmul(vsub(s1, t0), normal));
        let s0 = ld(e, s);
        let e0 = sum3(vmul(vsub(s0, t0), normal));
        if (e0 * e1).to_bits() >> 31 != 0 {
            let fraction = e0 / (e0 - e1);
            let ones = ld(e, ONES);
            let point = vadd(vmul(vsub(ones, [fraction; 4]), s0), vmul(s1, [fraction; 4]));
            st(e, f + 0x30, point);
            let r = typed_call!(
                FAMILY,
                0x00da_8500,
                crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                    e,
                    this,
                    Ptr::<()>::new(f + 0x30),
                    triangle,
                    0i32
                )
            );
            if r == 7 {
                return 1;
            }
        }
        let r = typed_call!(
            FAMILY,
            0x00da_8500,
            crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                e,
                this,
                Ptr::<()>::new(s + 0x10),
                triangle,
                0i32
            )
        );
        if r == 7 {
            decrement(e, counter_a.addr());
            copy16(e, s + 0x10, s);
            copy16(e, s + 0x50, s + 0x40);
            e.mem.set_u32(t + 0x174, value);
            return 0;
        }
        let s10 = f32::from_bits(saved[0]);
        let s14 = f32::from_bits(saved[1]);
        let s18 = f32::from_bits(saved[2]);
        let c160 = load_float(e, t + 0x160);
        let c164 = load_float(e, t + 0x164);
        let c168 = load_float(e, t + 0x168);
        // The three exits: replace vertex 0, replace vertex 1, or replace nothing.
        let diff =
            |current: f32, old: f32| crate::native::to_float(f64::from(current) - f64::from(old));
        let wide = |lhs: f32, a: f32, rhs: f32, b: f32| {
            f64::from(lhs) * f64::from(a) > f64::from(rhs) * f64::from(b)
        };
        // 0: vertex 0, 1: vertex 1, 2: neither.
        let exit = match r {
            6 => 0,
            5 => 1,
            3 => 2,
            1 => {
                let f1 = diff(c164, s14);
                let f2 = diff(c168, s18);
                if wide(f1, s18, s14, f2) {
                    2
                } else {
                    1
                }
            }
            2 => {
                let f1 = diff(c168, s18);
                let f2 = diff(c160, s10);
                if wide(f1, s10, s18, f2) {
                    0
                } else {
                    2
                }
            }
            4 => {
                let f1 = diff(c160, s10);
                let f2 = diff(c164, s14);
                if wide(f1, s14, s10, f2) {
                    1
                } else {
                    0
                }
            }
            _ => 0,
        };
        match exit {
            0 => {
                copy16(e, tr + 0x20, tr);
                copy16(e, tr + 0x60, tr + 0x40);
            }
            1 => {
                copy16(e, tr + 0x20, tr + 0x10);
                copy16(e, tr + 0x60, tr + 0x50);
            }
            _ => {}
        }
        decrement(e, counter_b.addr());
        2
    })
}

// Typed from 00da98f0
pub fn hkp_gsk_reduce_dimension_extended(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let first = |e: &Engine, at: u32| signed_byte(e, at) as u32;
    if count(e, t + 4) == 3 {
        let mut i = 0;
        while i < count(e, t) {
            let r = typed_call!(
                FAMILY,
                0x00da_8500,
                crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                    e,
                    this,
                    Ptr::<()>::new(t + 0x20 + 16 * i as u32),
                    Ptr::<()>::new(t + 0xa0),
                    0i32
                )
            );
            if r == 7 {
                copy16(e, t + 0x20 + 16 * i as u32, t + 0x20);
                e.mem.set_i32(t, 1);
                return;
            }
            i += 1;
        }
    }
    if count(e, t) == 3 {
        let mut j = 0;
        while j < count(e, t + 4) {
            let r = typed_call!(
                FAMILY,
                0x00da_8500,
                crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                    e,
                    this,
                    Ptr::<()>::new(t + 0xa0 + 16 * j as u32),
                    Ptr::<()>::new(t + 0x20),
                    0i32
                )
            );
            if r == 7 {
                copy16(e, t + 0xe0 + 16 * j as u32, t + 0xe0);
                copy16(e, t + 0xa0 + 16 * j as u32, t + 0xa0);
                e.mem.set_i32(t + 4, 1);
                return;
            }
            j += 1;
        }
    }
    let count_a = if count(e, t) == 3 { 3u32 } else { 1 };
    let count_b = if count(e, t + 4) == 3 { 3u32 } else { 1 };
    let mut best_a = 0u32;
    let mut best_b = 0u32;
    e.with_stack(0x90, |e, frame| {
        let f = frame.addr();
        let mut best = load_float(e, BIG_FLOAT);
        for i in 0..count_a {
            for j in 0..count_b {
                let next_a = first(e, EDGE_TABLE_SECOND + i);
                let next_b = first(e, EDGE_TABLE_SECOND + j);
                let a = ld(e, t + 0x20 + 16 * i);
                let a_next = ld(e, t + 0x20 + 16 * next_a);
                st(e, f + 0x50, vsub(a_next, a));
                let b = ld(e, t + 0xa0 + 16 * j);
                let b_next = ld(e, t + 0xa0 + 16 * next_b);
                st(e, f + 0x40, vsub(b_next, b));
                typed_call!(
                    FAMILY,
                    0x00d2_2e40,
                    crate::havok::gsk::closest_segments(
                        e,
                        Ptr::new(t + 0x20 + 16 * i),
                        Ptr::new(f + 0x50),
                        Ptr::new(t + 0xa0 + 16 * j),
                        Ptr::new(f + 0x40),
                        Ptr::new(f + 0x60)
                    )
                );
                let distance = load_float(e, f + 0x80);
                if best > distance {
                    best = distance;
                    best_a = i;
                    best_b = j;
                }
            }
        }
    });
    if count_a == 3 {
        let n = count(e, t) - 1;
        e.mem.set_i32(t, n);
        let slot = first(e, EDGE_TABLE_FIRST + best_a);
        copy16(e, t + 0x20 + 16 * n as u32, t + 0x20 + 16 * slot);
    }
    if count_b == 3 {
        let n = count(e, t + 4) - 1;
        e.mem.set_i32(t + 4, n);
        let slot = first(e, EDGE_TABLE_FIRST + best_b);
        copy16(e, t + 0xe0 + 16 * n as u32, t + 0xe0 + 16 * slot);
        copy16(e, t + 0xa0 + 16 * n as u32, t + 0xa0 + 16 * slot);
    }
}

// Typed from 00daa7e0
pub fn hkp_gsk_handle_penetration(
    e: &mut Engine,
    this: Ptr,
    shape_a: Ptr,
    shape_b: Ptr,
    transform: Ptr,
) {
    let t = this.addr();
    let count_a = count(e, t);
    let count_b = count(e, t + 4);
    let mut n = 4u32;
    if count_b >= 3 {
        if count_b > 3 {
            copy16(e, t + 0x20, t + 0x50);
        } else if count_a > 1 {
            copy16(e, t + 0x30, t + 0x50);
            copy16(e, t + 0xe0, t + 0x110);
            copy16(e, t + 0xa0, t + 0xd0);
        } else {
            n = 3;
        }
        copy16(e, t + 0x20, t + 0x30);
        copy16(e, t + 0x20, t + 0x40);
    } else if count_a >= 3 {
        if count_a > 3 {
            copy16(e, t + 0xe0, t + 0x110);
            copy16(e, t + 0xa0, t + 0xd0);
        } else if count_b > 1 {
            copy16(e, t + 0x20, t + 0x50);
            copy16(e, t + 0xf0, t + 0x110);
            copy16(e, t + 0xb0, t + 0xd0);
        } else {
            n = 3;
        }
        copy16(e, t + 0xe0, t + 0xf0);
        copy16(e, t + 0xa0, t + 0xb0);
        copy16(e, t + 0xe0, t + 0x100);
        copy16(e, t + 0xa0, t + 0xc0);
    } else {
        let (na, nb) = (count_a as u32, count_b as u32);
        copy16(e, t + 0x20, t + 0x20 + 16 * na);
        copy16(e, t + 0x20, t + 0x30 + 16 * na);
        copy16(e, t + 0xe0, t + 0xe0 + 16 * nb);
        copy16(e, t + 0xe0, t + 0xf0 + 16 * nb);
        copy16(e, t + 0xa0, t + 0xa0 + 16 * nb);
        copy16(e, t + 0xa0, t + 0xb0 + 16 * nb);
        n = 1;
    }
    e.with_stack(0xd0, |e, frame| {
        let f = frame.addr();
        for k in 0..n {
            let a = ld(e, t + 0x20 + 16 * k);
            let b = ld(e, t + 0xa0 + 16 * k);
            st(e, f + 0x80 + 16 * k, vsub(a, b));
        }
        let tolerance = x87_quiet_bits(e.mem.u32(PENETRATION_TOLERANCE));
        let r = typed_call!(
            FAMILY,
            0x00df_aac0,
            crate::havok::service_ops::hkpconvexpenetrationutil::hk_calculate_penetration_depth(
                e,
                shape_a.addr(),
                shape_b.addr(),
                Ptr::new(transform.addr()),
                f32::from_bits(tolerance),
                t + 0x20,
                t + 0xe0,
                f + 0x80,
                n,
                f + 0x50
            )
        ) as u32;
        if r == 1 {
            e.mem.set_i32(t, 1);
            e.mem.set_i32(t + 4, 1);
            e.mem.set_u32(t + 0x14, 1);
            copy16(e, f + 0x50, t + 0x120);
            return;
        }
        let id_a2 = masked_id(e, t + 0x4c);
        let id_a1 = masked_id(e, t + 0x3c);
        e.mem.set_i32(t, 3);
        e.mem.set_i32(t + 4, 3);
        if id_a1 == id_a2 || masked_id(e, t + 0x2c) == id_a2 {
            e.mem.set_i32(t, 2);
        }
        if masked_id(e, t + 0x2c) == id_a1 {
            let n = count(e, t) - 1;
            e.mem.set_i32(t, n);
            copy16(e, t + 0x20 + 16 * n as u32, t + 0x20);
        }
        let id_b2 = masked_id(e, t + 0x10c);
        let id_b1 = masked_id(e, t + 0xfc);
        if id_b1 == id_b2 || masked_id(e, t + 0xec) == id_b2 {
            let n = count(e, t + 4) - 1;
            e.mem.set_i32(t + 4, n);
        }
        let nb = count(e, t + 4);
        if nb >= 2 && masked_id(e, t + 0xec) == id_b1 {
            e.mem.set_i32(t + 4, nb - 1);
            copy16(e, t + 0xe0 + 16 * (nb - 1) as u32, t + 0xe0);
        }
        let rows = [0, 0x10, 0x20, 0x30].map(|o| ld(e, transform.addr() + o));
        let mut k = count(e, t + 4) - 1;
        while k >= 0 {
            let at = t + 0xe0 + 16 * k as u32;
            let v = ld(e, at);
            let xy = vadd(vmul([v[1]; 4], rows[1]), vmul([v[0]; 4], rows[0]));
            let zw = vadd(vmul([v[2]; 4], rows[2]), rows[3]);
            st(e, at - 0x40, vadd(xy, zw));
            k -= 1;
        }
        if count(e, t) + count(e, t + 4) > 4 {
            typed_call!(
                FAMILY,
                0x00da_98f0,
                crate::havok::link_ops::hkpgsk::hkp_gsk_reduce_dimension_extended(e, this)
            );
        }
        if count(e, t) == 2 && count(e, t + 4) == 2 {
            let a0 = ld(e, t + 0x20);
            let a1 = ld(e, t + 0x30);
            st(e, f + 0x20, vsub(a1, a0));
            let b0 = ld(e, t + 0xa0);
            let b1 = ld(e, t + 0xb0);
            st(e, f + 0x30, vsub(b1, b0));
            typed_call!(
                FAMILY,
                0x00d2_2e40,
                crate::havok::gsk::closest_segments(
                    e,
                    Ptr::new(t + 0x20),
                    Ptr::new(f + 0x20),
                    Ptr::new(t + 0xa0),
                    Ptr::new(f + 0x30),
                    Ptr::new(t + 0x130)
                )
            );
        }
        e.mem.set_u32(t + 0x14, 1);
        copy16(e, f + 0x50, t + 0x120);
    });
}
