use super::sum3;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const ZERO_VECTOR: u32 = 0x010c_7160;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn ld(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn recalc_point_point(e: &mut Engine, a: u32, b: u32, reference: u32, out: (u32, u32)) {
    let (out_point, out_normal) = out;
    let diff = vsub(ld(e, a), ld(e, b));
    st(e, out_normal, diff);
    let projected = sum3(vmul(ld(e, reference), diff));
    let squared = sum3(vmul(diff, diff));
    let limit = f64::from(projected) * e.mem.f64(POINT_TOLERANCE);
    let value = if f64::from(squared) > limit {
        copy16(e, reference, out_normal);
        projected
    } else {
        let scale = refined_rsqrt(e, squared);
        st(e, out_normal, vmul([scale; 4], diff));
        sum3(vmul(diff, diff)) * scale
    };
    e.mem.set_f32(out_normal + 0xc, x87_quiet(value));
    copy16(e, a, out_point);
}
fn recalc_triangle(
    e: &mut Engine,
    triangle: u32,
    vertex: u32,
    reference: u32,
    out: (u32, u32),
    vertex_is_first: bool,
) {
    let (out_point, out_normal) = out;
    let raw = triangle_normal(e, triangle);
    let scale = refined_rsqrt(e, sum3(vmul(raw, raw)));
    st(e, out_normal, raw);
    let dot = sum3(vmul(ld(e, reference), raw));
    let normal = vmul(with_sign_of(e, raw, dot), [scale; 4]);
    st(e, out_normal, normal);
    let v = ld(e, vertex);
    let distance = sum3(vmul(vsub(v, ld(e, triangle)), normal));
    st(e, out_point, v);
    if vertex_is_first {
        e.mem.set_f32(out_normal + 0xc, x87_quiet(distance));
        return;
    }
    let moved = vsub(v, vmul([distance; 4], ld(e, out_normal)));
    st(e, out_point, moved);
    let negated = e.mem.f32(ZERO_VECTOR) - distance;
    e.mem.set_f32(out_normal + 0xc, x87_quiet(negated));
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
fn st(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}

fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
const EDGE_TOLERANCE: u32 = 0x0101_6978;
const POINT_TOLERANCE: u32 = 0x0101_7b70;
type Vec4 = [f32; 4];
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
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |v: Vec4, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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
fn vadd(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
fn with_sign_of(e: &Engine, v: Vec4, reference: f32) -> Vec4 {
    let sign = andps([reference; 4], mask_at(e, SIGN_MASK));
    xorps(v, sign.map(f32::to_bits))
}
const HALF: u32 = 0x0101_6248;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn andps(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() & mask[i]))
}
fn mask_at(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.u32(at + o))
}
fn xorps(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() ^ mask[i]))
}
const EDGE_TABLE_FIRST: u32 = 0x010c_b440;
const EDGE_TABLE_SECOND: u32 = 0x010c_b442;
const LC_A2: u32 = 0x00da_a533;
const LC_A3: u32 = 0x00da_a227;
const LC_A4: u32 = 0x00da_a1f8;
const LC_B2: u32 = 0x00da_a424;
const LC_B3: u32 = 0x00da_a0ce;
const LC_B4: u32 = 0x00da_a08e;
const LC_DISPATCH: u32 = 0x00da_a302;
const LC_EDGE_A2_B3: u32 = 0x00da_9f9e;
const LC_EDGE_A3_B2: u32 = 0x00da_9fb5;
const LC_EXIT: u32 = 0x00da_a31c;
const LC_LOOP: u32 = 0x00da_9d10;
const LC_MISS: u32 = 0x00da_a787;
const LC_POINTS: u32 = 0x00da_a617;
const LC_POST: u32 = 0x00da_a628;
const LC_SEGMENTS: u32 = 0x00da_9fe8;
const LINEAR_CAST_BOUND_LIMIT: u32 = 0x010d_51a8;
const LINEAR_CAST_STALL_LIMIT: u32 = 0x0109_cc78;
const LINEAR_CAST_START_DISTANCE: u32 = 0x010d_51b0;
const MASK_TABLE: u32 = 0x010c_b438;
const MINUS_ONE: u32 = 0x0101_2054;
const SHAPE_VERTICES: u32 = 0x3c;

fn load_float(e: &Engine, at: u32) -> f32 {
    x87_quiet(e.mem.f32(at))
}
fn negative(value: f32) -> bool {
    value.to_bits() >> 31 != 0
}
fn rotate_back(e: &Engine, transform: u32, n: Vec4) -> Vec4 {
    let r0 = ld(e, transform);
    let r1 = ld(e, transform + 0x10);
    let r2 = ld(e, transform + 0x20);
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let col_x = movlhps(low, r2);
    let col_y = shufps(movhlps(col_x, low), r2, 0xd4);
    let col_z = shufps(high, r2, 0xe4);
    vadd(
        vadd(vmul([n[1]; 4], col_y), vmul([n[0]; 4], col_x)),
        vmul(col_z, [n[2]; 4]),
    )
}
fn signed_byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at) as i8)
}
fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
// Typed from 00da8a00
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hk_gsk_recalc_contact_internal(
    e: &mut Engine,
    a: Ptr,
    b: Ptr,
    count_a: u32,
    count_b: u32,
    reference: Ptr,
    out_point: Ptr,
    out_normal: Ptr,
) {
    let (a, b) = (a.addr(), b.addr());
    let (reference, out_point, out_normal) =
        (reference.addr(), out_point.addr(), out_normal.addr());
    let key = count_a.wrapping_mul(8) | count_b;
    let out = (out_point, out_normal);
    match key.wrapping_sub(9) {
        0 => recalc_point_point(e, a, b, reference, out),
        1 => {
            // A single vertex against an edge: the normal is `reference` and its fourth lane
            // the dot product of `reference` with the vertex minus the edge's first end.
            let diff = vsub(ld(e, a), ld(e, b));
            copy16(e, reference, out_normal);
            let normal = ld(e, reference);
            let dot = sum3(vmul(diff, normal));
            e.mem.set_f32(out_normal + 0xc, x87_quiet(dot));
            copy16(e, a, out_point);
        }
        2 => recalc_triangle(e, b, a, reference, out, true),
        8 => {
            // An edge against a single vertex: the normal is `reference`, the contact point
            // the vertex moved onto the edge's line by the dot product, the normal's fourth
            // lane the negated dot product.
            let diff = vsub(ld(e, b), ld(e, a));
            copy16(e, reference, out_normal);
            let normal = ld(e, reference);
            let dot = sum3(vmul(diff, normal));
            copy16(e, b, out_point);
            let moved = vsub(ld(e, b), vmul([dot; 4], ld(e, out_normal)));
            st(e, out_point, moved);
            let negated = e.mem.f32(ZERO_VECTOR) - dot;
            e.mem.set_f32(out_normal + 0xc, x87_quiet(negated));
        }
        9 => segment_segment_contact(e, a, b, reference, out_normal, out_point),
        16 => recalc_triangle(e, a, b, reference, out, false),
        // Keys 12 to 16 (indexes 3 to 7), 19 to 24 and anything above 25 fall to the table's
        // default, which only returns.
        _ => {}
    }
}

// Typed from 00da9b30
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn hkp_gsk_linear_cast(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    shape_a: Ptr,
    shape_b: Ptr,
    transform: Ptr,
    ray: Ptr,
    result: Ptr,
) {
    let t = this.addr();
    let ta = t + 0x20;
    let tb = t + 0xa0;
    let a = move |k: u32| ta.wrapping_add(k.wrapping_mul(16));
    let b = move |k: u32| tb.wrapping_add(k.wrapping_mul(16));
    let bp = move |k: u32| (tb + 0x40).wrapping_add(k.wrapping_mul(16));
    e.with_stack(0x140, |e, frame| {
        let f = frame.addr();
        let ray_start = ld(e, ray.addr());
        let direction = vsub(ld(e, ray.addr() + 0x10), ray_start);
        st(e, f + 0xe0, direction);
        let radius = if shape_b.addr() != 0 {
            let radius_a = x87_quiet(e.mem.f32(shape_a.addr() + 0x10));
            let radius_b = x87_quiet(e.mem.f32(shape_b.addr() + 0x10));
            crate::native::to_float(f64::from(radius_b) + f64::from(radius_a))
        } else {
            x87_quiet(e.mem.f32(shape_a.addr() + 0x10))
        };
        let widened = f64::from(radius) + e.mem.f64(EDGE_TOLERANCE);
        let bound = f64::from(x87_quiet(crate::native::to_float(widened * widened)));
        let mut point = ld(e, ray.addr());
        let mut tfrac = 0.0f32;
        e.mem.set_u32(f + 0xc, 0);
        e.vcall(
            shape_a.addr(),
            SHAPE_VERTICES,
            &args![f + 0xc, 1u32, f + 0x90],
        );
        let mut min_distance = x87_quiet(e.mem.f32(LINEAR_CAST_START_DISTANCE));
        st(e, t + 0x120, vsub(point, ld(e, f + 0x90)));
        copy16(e, t + 0x120, f + 0x50);
        let first = ld(e, f + 0x50);
        let first_scale = refined_rsqrt(e, sum3(vmul(first, first)));
        let mut unit = vmul(first, [first_scale; 4]);
        let mut hit_normal: Vec4 = [0.0; 4];
        e.mem.set_u32(t, 0);
        e.mem.set_u32(t + 4, 1);
        st(e, f + 0x40, hit_normal);
        st(e, f + 0xd0, hit_normal);
        let limit = e.mem.f64(LINEAR_CAST_BOUND_LIMIT);
        let mut stalls = 0i32;
        let mut pc = if bound < limit { LC_LOOP } else { LC_EXIT };
        loop {
            match pc {
                LC_LOOP => {
                    e.vcall(shape_a.addr(), 0x38, &args![t + 0x120, f + 0x40]);
                    if shape_b.addr() != 0 {
                        let reversed = xorps(ld(e, t + 0x120), mask_at(e, SIGN_MASK));
                        let rotated = rotate_back(e, transform.addr(), reversed);
                        st(e, f + 0x120, rotated);
                        e.vcall(shape_b.addr(), 0x38, &args![f + 0x120, f + 0xd0]);
                        typed_call!(
                            FAMILY,
                            0x00c7_f700,
                            crate::havok::maths::set_rotated_dir(
                                e,
                                Ptr::new(f + 0x100),
                                Ptr::new(transform.addr()),
                                Ptr::new(f + 0xd0)
                            )
                        );
                        let vertex = vsub(ld(e, f + 0x40), ld(e, f + 0x100));
                        st(e, f + 0x40, vertex);
                    }
                    let vertex = ld(e, f + 0x40);
                    let count = e.mem.u32(t);
                    let mut known = false;
                    if (count as i32) > 0 {
                        let (x, y, z) = (
                            e.mem.f32(f + 0x40),
                            e.mem.f32(f + 0x44),
                            e.mem.f32(f + 0x48),
                        );
                        let mut k = 0u32;
                        loop {
                            let at = ta + 16 * k;
                            if x == e.mem.f32(at)
                                && y == e.mem.f32(at + 4)
                                && z == e.mem.f32(at + 8)
                            {
                                known = true;
                                break;
                            }
                            k += 1;
                            if (k as i32) >= e.mem.u32(t) as i32 {
                                break;
                            }
                        }
                    }
                    if !known {
                        st(
                            e,
                            t.wrapping_add(count.wrapping_add(2).wrapping_mul(16)),
                            vertex,
                        );
                        let n = e.mem.u32(t).wrapping_add(1);
                        e.mem.set_u32(t, n);
                    }
                    let normal = ld(e, t + 0x120);
                    let reach = vadd(vmul([radius; 4], unit), vertex);
                    let dot = sum3(vmul(normal, vsub(point, reach)));
                    let dot_x87 = x87_quiet(dot);
                    if dot_x87 > 0.0 {
                        let approach = x87_quiet(sum3(vmul(normal, direction)));
                        if approach >= 0.0 {
                            pc = LC_MISS;
                            continue;
                        }
                        tfrac = crate::native::to_float(
                            f64::from(tfrac) - f64::from(dot_x87) / f64::from(approach),
                        );
                        if 1.0 <= x87_quiet(tfrac) {
                            pc = LC_MISS;
                            continue;
                        }
                        point = vadd(ld(e, ray.addr()), vmul([tfrac; 4], direction));
                        hit_normal = unit;
                    }
                    copy16(e, t + 0x120, f + 0x80);
                    st(e, t + 0xe0, point);
                    copy16(e, t + 0xe0, t + 0xa0);
                    e.mem.set_u32(t + 0x174, 0);
                    pc = LC_DISPATCH;
                }
                LC_DISPATCH => {
                    let key = (e.mem.u32(t).wrapping_mul(8) | e.mem.u32(t + 4)).wrapping_sub(9);
                    pc = if key > 0x18 {
                        LC_EXIT
                    } else {
                        match key {
                            0 => LC_POINTS,
                            1 => LC_B2,
                            2 => LC_B3,
                            3 => LC_B4,
                            8 => LC_A2,
                            9 => LC_SEGMENTS,
                            10 => LC_EDGE_A2_B3,
                            16 => LC_A3,
                            17 => LC_EDGE_A3_B2,
                            24 => LC_A4,
                            _ => LC_EXIT,
                        }
                    };
                }
                LC_EDGE_A2_B3 | LC_EDGE_A3_B2 => {
                    let flag = u8::from(e.mem.u32(t + 0x170) == 2);
                    let r = if pc == LC_EDGE_A2_B3 {
                        typed_call!(
                            FAMILY,
                            0x00da_9340,
                            crate::havok::link_ops::hkpgsk::hkp_gsk_process_edge_triangle(
                                e,
                                this,
                                Ptr::<()>::new(a(0)),
                                Ptr::<()>::new(b(0)),
                                Ptr::new(t),
                                Ptr::<()>::new(t + 4),
                                flag,
                                1
                            )
                        )
                    } else {
                        typed_call!(
                            FAMILY,
                            0x00da_9340,
                            crate::havok::link_ops::hkpgsk::hkp_gsk_process_edge_triangle(
                                e,
                                this,
                                Ptr::<()>::new(b(0)),
                                Ptr::<()>::new(a(0)),
                                Ptr::<()>::new(t + 4),
                                Ptr::new(t),
                                flag,
                                u32::MAX
                            )
                        )
                    };
                    pc = match r {
                        1 => LC_EXIT,
                        2 => LC_SEGMENTS,
                        _ => LC_POST,
                    };
                }
                LC_SEGMENTS => {
                    let a0 = ld(e, a(0));
                    let a1 = ld(e, a(1));
                    st(e, f + 0x90, vsub(a1, a0));
                    let b0 = ld(e, b(0));
                    let b1 = ld(e, b(1));
                    st(e, f + 0xc0, vsub(b1, b0));
                    let mask = typed_call!(
                        FAMILY,
                        0x00d2_2e40,
                        crate::havok::gsk::closest_segments(
                            e,
                            Ptr::new(a(0)),
                            Ptr::new(f + 0x90),
                            Ptr::new(b(0)),
                            Ptr::new(f + 0xc0),
                            Ptr::new(t + 0x130)
                        )
                    );
                    if mask == 0 {
                        let dir_b = ld(e, f + 0xc0);
                        let dir_a = ld(e, f + 0x90);
                        let normal = vsub(
                            vmul(shufps(dir_b, dir_b, 0xd2), shufps(dir_a, dir_a, 0xc9)),
                            vmul(shufps(dir_b, dir_b, 0xc9), shufps(dir_a, dir_a, 0xd2)),
                        );
                        st(e, t + 0x120, normal);
                        let side = sum3(vmul(vsub(ld(e, a(0)), ld(e, b(0))), normal));
                        let signed = with_sign_of(e, normal, side);
                        st(e, t + 0x120, signed);
                        pc = LC_POST;
                    } else {
                        if mask & 1 != 0 {
                            copy16(e, a(1), a(0));
                        }
                        if mask & 3 != 0 {
                            e.mem.set_u32(t, 1);
                        }
                        if mask & 4 != 0 {
                            copy16(e, b(1), b(0));
                            copy16(e, bp(1), bp(0));
                            e.mem.set_u32(t + 4, 1);
                        } else if mask & 8 != 0 {
                            e.mem.set_u32(t + 4, 1);
                        }
                        pc = LC_DISPATCH;
                    }
                }
                LC_B4 => {
                    let r = typed_call!(
                        FAMILY,
                        0x00da_8fb0,
                        crate::havok::service_ops::hkpgsk::find_closest_triangle(
                            e,
                            Ptr::<()>::new(b(0)),
                            Ptr::<()>::new(a(0)),
                            1.0f32
                        )
                    );
                    if r < 0 {
                        pc = LC_EXIT;
                    } else {
                        let n = e.mem.u32(t + 4).wrapping_sub(1);
                        e.mem.set_u32(t + 4, n);
                        copy16(e, b(3), b(u32::from_le_bytes(r.to_le_bytes())));
                        copy16(e, bp(3), bp(u32::from_le_bytes(r.to_le_bytes())));
                        pc = LC_B3;
                    }
                }
                LC_B3 => {
                    let r = typed_call!(
                        FAMILY,
                        0x00da_8500,
                        crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                            e,
                            this,
                            Ptr::<()>::new(a(0)),
                            Ptr::<()>::new(b(0)),
                            1i32
                        )
                    );
                    if r == 7 {
                        pc = LC_POST;
                        continue;
                    }
                    let m = signed_byte(e, MASK_TABLE + r);
                    if m < 0 {
                        let mut index = u32::from_le_bytes((m + 8).to_le_bytes());
                        if i32::from_le_bytes(index.to_le_bytes()) > 3 {
                            index = 1;
                        }
                        let n = e.mem.u32(t + 4).wrapping_sub(1);
                        e.mem.set_u32(t + 4, n);
                        copy16(e, b(2), b(index));
                        copy16(e, bp(2), bp(index));
                        pc = LC_B2;
                        continue;
                    }
                    let first = u32::from_le_bytes(
                        signed_byte(e, EDGE_TABLE_FIRST + u32::from_le_bytes(m.to_le_bytes()))
                            .to_le_bytes(),
                    );
                    let second = u32::from_le_bytes(
                        signed_byte(e, EDGE_TABLE_SECOND + u32::from_le_bytes(m.to_le_bytes()))
                            .to_le_bytes(),
                    );
                    let query = ld(e, a(0));
                    let base = ld(e, b(u32::from_le_bytes(m.to_le_bytes())));
                    let p_second = ld(e, b(second));
                    let p_first = ld(e, b(first));
                    let to_query = vsub(query, base);
                    let side_first = sum3(vmul(vsub(p_first, base), to_query));
                    let b2 = ld(e, b(2));
                    e.mem.set_u32(t + 4, 2);
                    if negative(side_first) {
                        st(e, b(first), b2);
                        copy16(e, bp(2), bp(first));
                        let side_second = sum3(vmul(vsub(p_second, base), to_query));
                        if negative(side_second) {
                            let mut keep = second;
                            let mut n = e.mem.u32(t + 4);
                            if keep == n {
                                keep = first;
                            }
                            n = n.wrapping_sub(1);
                            e.mem.set_u32(t + 4, n);
                            copy16(e, b(n), b(keep));
                            copy16(e, bp(n), bp(keep));
                        }
                    } else {
                        st(e, b(second), b2);
                        copy16(e, bp(2), bp(second));
                    }
                    pc = LC_DISPATCH;
                }
                LC_A4 => {
                    let scale = load_float(e, MINUS_ONE);
                    let r = typed_call!(
                        FAMILY,
                        0x00da_8fb0,
                        crate::havok::service_ops::hkpgsk::find_closest_triangle(
                            e,
                            Ptr::<()>::new(a(0)),
                            Ptr::<()>::new(b(0)),
                            scale
                        )
                    );
                    if r < 0 {
                        pc = LC_EXIT;
                    } else {
                        let n = e.mem.u32(t).wrapping_sub(1);
                        e.mem.set_u32(t, n);
                        copy16(e, a(3), a(u32::from_le_bytes(r.to_le_bytes())));
                        pc = LC_A3;
                    }
                }
                LC_A3 => {
                    let r = typed_call!(
                        FAMILY,
                        0x00da_8500,
                        crate::havok::dispatch_ops::hkpgsk::hkp_gsk_check_triangle_boundaries(
                            e,
                            this,
                            Ptr::<()>::new(b(0)),
                            Ptr::<()>::new(a(0)),
                            -1i32
                        )
                    );
                    if r == 7 {
                        pc = LC_POST;
                        continue;
                    }
                    let m = signed_byte(e, MASK_TABLE + r);
                    if m < 0 {
                        let mut index = u32::from_le_bytes((m + 8).to_le_bytes());
                        if i32::from_le_bytes(index.to_le_bytes()) > 3 {
                            index = 1;
                        }
                        let n = e.mem.u32(t).wrapping_sub(1);
                        e.mem.set_u32(t, n);
                        copy16(e, a(2), a(index));
                        pc = LC_A2;
                        continue;
                    }
                    let first = u32::from_le_bytes(
                        signed_byte(e, EDGE_TABLE_FIRST + u32::from_le_bytes(m.to_le_bytes()))
                            .to_le_bytes(),
                    );
                    let second = u32::from_le_bytes(
                        signed_byte(e, EDGE_TABLE_SECOND + u32::from_le_bytes(m.to_le_bytes()))
                            .to_le_bytes(),
                    );
                    let query = ld(e, b(0));
                    let base = ld(e, a(u32::from_le_bytes(m.to_le_bytes())));
                    let p_second = ld(e, a(second));
                    let p_first = ld(e, a(first));
                    let to_query = vsub(query, base);
                    let side_first = sum3(vmul(vsub(p_first, base), to_query));
                    let a2 = ld(e, a(2));
                    e.mem.set_u32(t, 2);
                    if negative(side_first) {
                        st(e, a(first), a2);
                        let side_second = sum3(vmul(vsub(p_second, base), to_query));
                        if negative(side_second) {
                            let mut keep = second;
                            let mut n = e.mem.u32(t);
                            if keep == n {
                                keep = first;
                            }
                            n = n.wrapping_sub(1);
                            e.mem.set_u32(t, n);
                            copy16(e, a(n), a(keep));
                        }
                    } else {
                        st(e, a(second), a2);
                    }
                    pc = LC_DISPATCH;
                }
                LC_B2 => {
                    let b0 = ld(e, b(0));
                    let b1 = ld(e, b(1));
                    let a0 = ld(e, a(0));
                    let edge = vsub(b1, b0);
                    let from_b0 = vsub(b0, a0);
                    let from_b1 = vsub(b1, a0);
                    let negative_b1 = negative(sum3(vmul(from_b1, edge)));
                    let negative_b0 = negative(sum3(vmul(from_b0, edge)));
                    if negative_b1 != negative_b0 {
                        let length_squared = sum3(vmul(edge, edge));
                        let along = vmul([rsqrt_estimate(length_squared); 4], edge);
                        let cross = vsub(
                            vmul(
                                shufps(from_b1, from_b1, 0xc9),
                                shufps(from_b0, from_b0, 0xd2),
                            ),
                            vmul(
                                shufps(from_b1, from_b1, 0xd2),
                                shufps(from_b0, from_b0, 0xc9),
                            ),
                        );
                        let normal = vsub(
                            vmul(shufps(along, along, 0xc9), shufps(cross, cross, 0xd2)),
                            vmul(shufps(along, along, 0xd2), shufps(cross, cross, 0xc9)),
                        );
                        st(e, t + 0x120, normal);
                        pc = LC_POST;
                    } else {
                        if negative_b1 {
                            st(e, b(0), b1);
                            copy16(e, bp(1), bp(0));
                        }
                        let n = e.mem.u32(t + 4).wrapping_sub(1);
                        e.mem.set_u32(t + 4, n);
                        pc = LC_POINTS;
                    }
                }
                LC_A2 => {
                    let a1 = ld(e, a(1));
                    let a0 = ld(e, a(0));
                    let b0 = ld(e, b(0));
                    let edge = vsub(a1, a0);
                    let from_b0 = vsub(a0, b0);
                    let to_a1 = vsub(a1, b0);
                    let negative_a1 = negative(sum3(vmul(to_a1, edge)));
                    let negative_a0 = negative(sum3(vmul(from_b0, edge)));
                    if negative_a1 != negative_a0 {
                        let length_squared = sum3(vmul(edge, edge));
                        let along = vmul([rsqrt_estimate(length_squared); 4], edge);
                        let cross = vsub(
                            vmul(shufps(from_b0, from_b0, 0xd2), shufps(to_a1, to_a1, 0xc9)),
                            vmul(shufps(from_b0, from_b0, 0xc9), shufps(to_a1, to_a1, 0xd2)),
                        );
                        let normal = vsub(
                            vmul(shufps(cross, cross, 0xc9), shufps(along, along, 0xd2)),
                            vmul(shufps(cross, cross, 0xd2), shufps(along, along, 0xc9)),
                        );
                        st(e, t + 0x120, normal);
                        pc = LC_POST;
                    } else {
                        if negative_a1 {
                            let parallel = ld(e, a(5));
                            st(e, a(0), a1);
                            st(e, a(4), parallel);
                        }
                        let n = e.mem.u32(t).wrapping_sub(1);
                        e.mem.set_u32(t, n);
                        pc = LC_POINTS;
                    }
                }
                LC_POINTS => {
                    let normal = vsub(ld(e, a(0)), ld(e, b(0)));
                    st(e, t + 0x120, normal);
                    pc = LC_POST;
                }
                LC_POST => {
                    let kind = e.mem.u32(t + 4);
                    e.mem.set_u32(t + 0x170, kind);
                    let minus_one = e.mem.f32(MINUS_ONE);
                    let negated = vmul([minus_one; 4], ld(e, t + 0x120));
                    let scale = refined_rsqrt(e, sum3(vmul(negated, negated)));
                    st(e, t + 0x120, negated);
                    unit = vmul([scale; 4], negated);
                    let count_a = e.mem.u32(t);
                    if (count_a as i32) > 0 {
                        let reach = sum3(vmul(vsub(ld(e, b(0)), ld(e, a(0))), unit));
                        let distance = x87_quiet(reach).abs();
                        for _ in 0..count_a {
                            if x87_quiet(min_distance) > distance {
                                min_distance = distance;
                            }
                        }
                    }
                    let change = vsub(negated, ld(e, f + 0x80));
                    let moved = x87_quiet(sum3(vmul(change, change)));
                    if f64::from(moved) < e.mem.f64(LINEAR_CAST_STALL_LIMIT) {
                        stalls += 1;
                        if stalls >= 3 {
                            pc = LC_EXIT;
                            continue;
                        }
                    }
                    let nearest = f64::from(x87_quiet(min_distance));
                    pc = if nearest * nearest > bound {
                        LC_LOOP
                    } else {
                        LC_EXIT
                    };
                }
                LC_EXIT => {
                    let current = x87_quiet(e.mem.f32(result.addr() + 0x10));
                    if current > x87_quiet(tfrac) {
                        e.mem.set_f32(result.addr() + 0x10, x87_quiet(tfrac));
                        st(e, result.addr(), hit_normal);
                        e.mem.set_u8(found.addr(), 1);
                        return;
                    }
                    pc = LC_MISS;
                }
                _ => {
                    // LC_MISS
                    e.mem.set_u8(found.addr(), 0);
                    return;
                }
            }
        }
    });
}
