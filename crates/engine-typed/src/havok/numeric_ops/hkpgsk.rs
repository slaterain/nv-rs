use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const EDGE_TABLE_FIRST: u32 = 0x010c_b440;
const EDGE_TABLE_SECOND: u32 = 0x010c_b442;
const FEATURE_TOLERANCE: u32 = 0x010d_51c4;
const HALF: u32 = 0x0101_6248;
const MASK_TABLE: u32 = 0x010c_b438;
const MINUS_ONE: u32 = 0x0101_2054;
const PC_A2: u32 = 0x00da_b677;
const PC_A3: u32 = 0x00da_b158;
const PC_A4: u32 = 0x00da_b125;
const PC_B2: u32 = 0x00da_b54a;
const PC_B3: u32 = 0x00da_aff5;
const PC_B4: u32 = 0x00da_afb2;
const PC_CONVERGED: u32 = 0x00da_bb07;
const PC_DISPATCH: u32 = 0x00da_ae9f;
const PC_EDGE_A2_B3: u32 = 0x00da_aeae;
const PC_EDGE_A3_B2: u32 = 0x00da_aecd;
const PC_FINISH: u32 = 0x00da_bb28;
const PC_POINTS: u32 = 0x00da_b75d;
const PC_POST: u32 = 0x00da_b260;
const PC_SEGMENTS: u32 = 0x00da_af03;
const PC_STORE_KIND: u32 = 0x00da_b771;
const PC_TOP: u32 = 0x00da_ae60;
const SIGN_MASK: u32 = 0x010c_44d0;
const THREE: u32 = 0x0101_7718;
const ZERO: u32 = 0x0101_1d78;
fn copy16(e: &mut Engine, from: u32, to: u32) {
    for i in 0..4 {
        let word = e.mem.u32(from + 4 * i);
        e.mem.set_u32(to + 4 * i, word);
    }
}
fn extend_first_list(e: &mut Engine, t: u32, shape: u32, dir_at: u32, threshold: f32) -> bool {
    let normal = ld(e, t + 0x120);
    st(e, dir_at, xorps(normal, mask_at(e, SIGN_MASK)));
    let count = e.mem.u32(t);
    e.vcall(shape, 0x38, &args![dir_at, t + 0x20 + 16 * count]);
    let count = e.mem.u32(t);
    let dir = ld(e, dir_at);
    let new_vertex = ld(e, t + 0x20 + 16 * count);
    let reach = |e: &Engine, k: u32| {
        signed_square(sum3(vmul(vsub(new_vertex, ld(e, t + 0x20 + 16 * k)), dir)))
    };
    let far_enough = threshold < reach(e, 0);
    if !far_enough {
        return false;
    }
    match count {
        2 if reach(e, 1) < threshold => return false,
        3 if reach(e, 2) < threshold || reach(e, 1) < threshold => return false,
        _ => {}
    }
    e.mem.set_u32(t, count.wrapping_add(1));
    e.mem.set_u32(t + 0x14, 1);
    true
}
fn extend_second_list(
    e: &mut Engine,
    t: u32,
    shape: u32,
    transform: u32,
    dir_at: u32,
    threshold: f32,
) -> bool {
    let r0 = ld(e, transform);
    let r1 = ld(e, transform + 0x10);
    let r2 = ld(e, transform + 0x20);
    let normal = ld(e, t + 0x120);
    let low = unpcklps(r0, r1);
    let high = unpckhps(r0, r1);
    let col_x = movlhps(low, r2);
    let col_y = shufps(movhlps(col_x, low), r2, 0xd4);
    let col_z = shufps(high, r2, 0xe4);
    let dir = vadd(
        vadd(vmul([normal[1]; 4], col_y), vmul([normal[0]; 4], col_x)),
        vmul(col_z, [normal[2]; 4]),
    );
    let count = e.mem.u32(t + 4);
    st(e, dir_at, dir);
    e.vcall(shape, 0x38, &args![dir_at, t + 0xe0 + 16 * count]);
    let count = e.mem.u32(t + 4);
    let dir = ld(e, dir_at);
    let new_vertex = ld(e, t + 0xe0 + 16 * count);
    let reach = |e: &Engine, k: u32| {
        signed_square(sum3(vmul(vsub(new_vertex, ld(e, t + 0xe0 + 16 * k)), dir)))
    };
    let far_enough = threshold < reach(e, 0);
    if far_enough {
        match count {
            2 if reach(e, 1) < threshold => return false,
            3 if reach(e, 2) < threshold || reach(e, 1) < threshold => return false,
            _ => {}
        }
        let rows = [0, 0x10, 0x20, 0x30].map(|o| ld(e, transform + o));
        let moved = transform_point(&rows, ld(e, t + 0xe0 + 16 * count));
        st(e, t + 0xa0 + 16 * count, moved);
        let n = e.mem.u32(t + 4).wrapping_add(1);
        e.mem.set_u32(t + 4, n);
        e.mem.set_u32(t + 0x14, 1);
        return true;
    }
    false
}
fn ld(e: &Engine, at: u32) -> Vec4 {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn load_float(e: &Engine, at: u32) -> f32 {
    x87_quiet(e.mem.f32(at))
}
fn mask_at(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|o| e.mem.u32(at + o))
}
fn negative(value: f32) -> bool {
    value.to_bits() >> 31 != 0
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |v: Vec4, shift: u8| v[usize::from((imm >> shift) & 3)];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn signed_byte(e: &Engine, at: u32) -> i32 {
    i32::from(e.mem.u8(at) as i8)
}
fn st(e: &mut Engine, at: u32, v: Vec4) {
    for (i, lane) in v.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn transform_point(rows: &[Vec4; 4], v: Vec4) -> Vec4 {
    let xy = vadd(vmul([v[1]; 4], rows[1]), vmul([v[0]; 4], rows[0]));
    let zw = vadd(vmul([v[2]; 4], rows[2]), rows[3]);
    vadd(xy, zw)
}
fn vmul(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] * b[i])
}
fn vsub(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] - b[i])
}
fn xorps(v: Vec4, mask: [u32; 4]) -> Vec4 {
    [0, 1, 2, 3].map(|i| f32::from_bits(v[i].to_bits() ^ mask[i]))
}
type Vec4 = [f32; 4];

fn movhlps(dst: Vec4, src: Vec4) -> Vec4 {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], dst[1], src[0], src[1]]
}
fn signed_square(value: f32) -> f32 {
    let value = x87_quiet(value);
    crate::native::to_float(f64::from(value) * f64::from(value.abs()))
}
fn unpckhps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: Vec4, src: Vec4) -> Vec4 {
    [dst[0], src[0], dst[1], src[1]]
}
fn vadd(a: Vec4, b: Vec4) -> Vec4 {
    [0, 1, 2, 3].map(|i| a[i] + b[i])
}
// Typed from 00daad40
pub fn hkp_gsk_get_closest_feature(
    e: &mut Engine,
    this: Ptr,
    shape_a: Ptr,
    shape_b: Ptr,
    transform: Ptr,
    result: Ptr,
) -> u32 {
    let t = this.addr();
    let ta = t + 0x20;
    let tb = t + 0xa0;
    let rows = [0u32, 0x10, 0x20, 0x30].map(|o| ld(e, transform.addr() + o));
    let mut k = e.mem.u32(t + 4).wrapping_sub(1);
    loop {
        let v = ld(e, t.wrapping_add(0xe0).wrapping_add(k.wrapping_mul(16)));
        st(
            e,
            t.wrapping_add(0xa0).wrapping_add(k.wrapping_mul(16)),
            transform_point(&rows, v),
        );
        k = k.wrapping_sub(1);
        if (k as i32) < 0 {
            break;
        }
    }
    let a = move |k: u32| ta.wrapping_add(k.wrapping_mul(16));
    let b = move |k: u32| tb.wrapping_add(k.wrapping_mul(16));
    let bp = move |k: u32| (tb + 0x40).wrapping_add(k.wrapping_mul(16));
    let mut tolerance = load_float(e, FEATURE_TOLERANCE);
    e.with_stack(0x100, |e, frame| {
        let f = frame.addr();
        let mut iteration = 0u32;
        #[allow(unused_assignments)]
        let mut previous_sum = e.mem.u32(t).wrapping_add(e.mem.u32(t + 4));
        let mut converged = false;
        let mut pc = PC_TOP;
        loop {
            match pc {
                PC_TOP => {
                    tolerance = x87_quiet(tolerance) * 2.0;
                    iteration += 1;
                    previous_sum = e.mem.u32(t).wrapping_add(e.mem.u32(t + 4));
                    e.mem.set_u32(t + 0x174, 0);
                    pc = PC_DISPATCH;
                }
                PC_DISPATCH => {
                    let key = (e.mem.u32(t).wrapping_mul(8) | e.mem.u32(t + 4)).wrapping_sub(9);
                    pc = if key > 0x18 {
                        converged = true;
                        PC_POST
                    } else {
                        match key {
                            0 => PC_POINTS,
                            1 => PC_B2,
                            2 => PC_B3,
                            3 => PC_B4,
                            8 => PC_A2,
                            9 => PC_SEGMENTS,
                            10 => PC_EDGE_A2_B3,
                            16 => PC_A3,
                            17 => PC_EDGE_A3_B2,
                            24 => PC_A4,
                            _ => {
                                converged = true;
                                PC_POST
                            }
                        }
                    };
                }
                PC_EDGE_A2_B3 | PC_EDGE_A3_B2 => {
                    let flag = u8::from(e.mem.u32(t + 0x170) == 2);
                    let r = if pc == PC_EDGE_A2_B3 {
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
                        1 => {
                            converged = true;
                            PC_POST
                        }
                        2 => PC_SEGMENTS,
                        _ => PC_STORE_KIND,
                    };
                }
                PC_SEGMENTS => {
                    let a0 = ld(e, a(0));
                    let a1 = ld(e, a(1));
                    st(e, f + 0xa0, vsub(a1, a0));
                    let b0 = ld(e, b(0));
                    let b1 = ld(e, b(1));
                    st(e, f + 0xc0, vsub(b1, b0));
                    let mask = typed_call!(
                        FAMILY,
                        0x00d2_2e40,
                        crate::havok::gsk::closest_segments(
                            e,
                            Ptr::new(a(0)),
                            Ptr::new(f + 0xa0),
                            Ptr::new(b(0)),
                            Ptr::new(f + 0xc0),
                            Ptr::new(t + 0x130)
                        )
                    );
                    if mask == 0 {
                        // The segments are parallel to nothing nearer: the plane normal.
                        let dir_b = ld(e, f + 0xc0);
                        let dir_a = ld(e, f + 0xa0);
                        let normal = vsub(
                            vmul(shufps(dir_b, dir_b, 0xd2), shufps(dir_a, dir_a, 0xc9)),
                            vmul(shufps(dir_b, dir_b, 0xc9), shufps(dir_a, dir_a, 0xd2)),
                        );
                        st(e, t + 0x120, normal);
                        let side = sum3(vmul(vsub(ld(e, a(0)), ld(e, b(0))), normal));
                        let sign = mask_at(e, SIGN_MASK);
                        let keep = [0, 1, 2, 3].map(|i| side.to_bits() & sign[i]);
                        st(e, t + 0x120, xorps(normal, keep));
                        pc = PC_STORE_KIND;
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
                        pc = PC_DISPATCH;
                    }
                }
                PC_B4 => {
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
                        converged = true;
                        pc = PC_POST;
                    } else {
                        let n = e.mem.u32(t + 4).wrapping_sub(1);
                        e.mem.set_u32(t + 4, n);
                        copy16(e, b(3), b(r as u32));
                        copy16(e, bp(3), bp(r as u32));
                        pc = PC_B3;
                    }
                }
                PC_B3 => {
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
                        pc = PC_STORE_KIND;
                        continue;
                    }
                    let m = signed_byte(e, MASK_TABLE + r);
                    if m < 0 {
                        let mut index = (m + 8) as u32;
                        if index as i32 > 3 {
                            index = 1;
                        }
                        let n = e.mem.u32(t + 4).wrapping_sub(1);
                        e.mem.set_u32(t + 4, n);
                        copy16(e, b(2), b(index));
                        copy16(e, bp(2), bp(index));
                        pc = PC_B2;
                        continue;
                    }
                    let first = signed_byte(e, EDGE_TABLE_FIRST + m as u32) as u32;
                    let second = signed_byte(e, EDGE_TABLE_SECOND + m as u32) as u32;
                    let query = ld(e, a(0));
                    let base = ld(e, b(m as u32));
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
                    pc = PC_DISPATCH;
                }
                PC_A4 => {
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
                        converged = true;
                        pc = PC_POST;
                    } else {
                        let n = e.mem.u32(t).wrapping_sub(1);
                        e.mem.set_u32(t, n);
                        copy16(e, a(3), a(r as u32));
                        pc = PC_A3;
                    }
                }
                PC_A3 => {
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
                        pc = PC_STORE_KIND;
                        continue;
                    }
                    let m = signed_byte(e, MASK_TABLE + r);
                    if m < 0 {
                        let mut index = (m + 8) as u32;
                        if index as i32 > 3 {
                            index = 1;
                        }
                        let n = e.mem.u32(t).wrapping_sub(1);
                        e.mem.set_u32(t, n);
                        copy16(e, a(2), a(index));
                        pc = PC_A2;
                        continue;
                    }
                    let first = signed_byte(e, EDGE_TABLE_FIRST + m as u32) as u32;
                    let second = signed_byte(e, EDGE_TABLE_SECOND + m as u32) as u32;
                    let query = ld(e, b(0));
                    let base = ld(e, a(m as u32));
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
                    pc = PC_DISPATCH;
                }
                PC_B2 => {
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
                        let direction = vmul([rsqrt_estimate(length_squared); 4], edge);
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
                            vmul(
                                shufps(direction, direction, 0xc9),
                                shufps(cross, cross, 0xd2),
                            ),
                            vmul(
                                shufps(direction, direction, 0xd2),
                                shufps(cross, cross, 0xc9),
                            ),
                        );
                        st(e, t + 0x120, normal);
                        pc = PC_STORE_KIND;
                    } else {
                        if negative_b1 {
                            st(e, b(0), b1);
                            copy16(e, bp(1), bp(0));
                        }
                        let n = e.mem.u32(t + 4).wrapping_sub(1);
                        e.mem.set_u32(t + 4, n);
                        pc = PC_POINTS;
                    }
                }
                PC_A2 => {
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
                        let direction = vmul([rsqrt_estimate(length_squared); 4], edge);
                        let cross = vsub(
                            vmul(shufps(from_b0, from_b0, 0xd2), shufps(to_a1, to_a1, 0xc9)),
                            vmul(shufps(from_b0, from_b0, 0xc9), shufps(to_a1, to_a1, 0xd2)),
                        );
                        let normal = vsub(
                            vmul(
                                shufps(cross, cross, 0xc9),
                                shufps(direction, direction, 0xd2),
                            ),
                            vmul(
                                shufps(cross, cross, 0xd2),
                                shufps(direction, direction, 0xc9),
                            ),
                        );
                        st(e, t + 0x120, normal);
                        pc = PC_STORE_KIND;
                    } else {
                        if negative_a1 {
                            let parallel = ld(e, a(5));
                            st(e, a(0), a1);
                            st(e, a(4), parallel);
                        }
                        let n = e.mem.u32(t).wrapping_sub(1);
                        e.mem.set_u32(t, n);
                        pc = PC_POINTS;
                    }
                }
                PC_POINTS => {
                    let normal = vsub(ld(e, a(0)), ld(e, b(0)));
                    st(e, t + 0x120, normal);
                    pc = PC_STORE_KIND;
                }
                PC_STORE_KIND => {
                    let n = e.mem.u32(t + 4);
                    e.mem.set_u32(t + 0x170, n);
                    converged = false;
                    pc = PC_POST;
                }
                PC_POST => {
                    let normal = ld(e, t + 0x120);
                    let normal_squared = sum3(vmul(normal, normal));
                    let na = e.mem.u32(t);
                    let nb = e.mem.u32(t + 4);
                    let grown = na.wrapping_sub(previous_sum).wrapping_add(nb);
                    let flags = e.mem.u32(t + 0x14) | grown;
                    e.mem.set_u32(t + 0x14, flags);
                    let along = sum3(vmul(vsub(ld(e, a(0)), ld(e, b(0))), normal));
                    if converged {
                        pc = PC_CONVERGED;
                        continue;
                    }
                    let nn = f64::from(x87_quiet(normal_squared));
                    let dd = x87_quiet(along);
                    let scaled = nn * f64::from(tolerance);
                    if f64::from(dd) * f64::from(dd.abs()) <= scaled || f64::from(tolerance) > nn {
                        pc = PC_CONVERGED;
                        continue;
                    }
                    let threshold = crate::native::to_float(scaled);
                    let odd = iteration & 1 != 0;
                    if odd
                        && na != e.mem.u32(t + 8)
                        && e.mem.u32(t + 0x174) != 1
                        && extend_first_list(e, t, shape_a.addr(), f + 0x80, threshold)
                    {
                        pc = PC_TOP;
                        continue;
                    }
                    let nb = e.mem.u32(t + 4);
                    if nb != e.mem.u32(t + 0xc)
                        && e.mem.u32(t + 0x174) as i32 != -1
                        && extend_second_list(
                            e,
                            t,
                            shape_b.addr(),
                            transform.addr(),
                            f + 0x60,
                            threshold,
                        )
                    {
                        pc = PC_TOP;
                        continue;
                    }
                    let na = e.mem.u32(t);
                    if !odd
                        && na != e.mem.u32(t + 8)
                        && e.mem.u32(t + 0x174) != 1
                        && extend_first_list(e, t, shape_a.addr(), f + 0xe0, threshold)
                    {
                        pc = PC_TOP;
                        continue;
                    }
                    pc = PC_FINISH;
                }
                PC_CONVERGED => {
                    if e.mem.u32(t + 0x10) == 0 {
                        typed_call!(
                            FAMILY,
                            0x00da_a7e0,
                            crate::havok::link_ops::hkpgsk::hkp_gsk_handle_penetration(
                                e, this, shape_a, shape_b, transform
                            )
                        );
                        pc = PC_FINISH;
                    } else {
                        let nb = e.mem.u32(t + 4);
                        let na = e.mem.u32(t);
                        if (na.wrapping_add(nb) as i32) > 4 {
                            if (na as i32) > (nb as i32) {
                                e.mem.set_u32(t, 3);
                                e.mem.set_u32(t + 4, 1);
                            } else {
                                e.mem.set_u32(t, 1);
                                e.mem.set_u32(t + 4, 3);
                            }
                        }
                        return 4;
                    }
                }
                _ => {
                    // PC_FINISH
                    let normal = ld(e, t + 0x120);
                    let difference = vsub(ld(e, a(0)), ld(e, b(0)));
                    let zero = e.mem.f32(ZERO);
                    let three = e.mem.f32(THREE);
                    let half = e.mem.f32(HALF);
                    let length_squared = sum3(vmul(normal, normal));
                    let estimate = rsqrt_estimate(length_squared);
                    let step = three - (length_squared * estimate) * estimate;
                    let refined = (half * estimate) * step;
                    let scale = if length_squared == zero { 0.0 } else { refined };
                    st(e, t + 0x120, vmul([scale; 4], normal));
                    copy16(e, t + 0x120, result.addr());
                    let distance = x87_quiet(sum3(vmul(ld(e, t + 0x120), difference)));
                    e.mem.set_f32(result.addr() + 0xc, distance);
                    e.mem.set_f32(t + 0x12c, distance);
                    return 0;
                }
            }
        }
    })
}
