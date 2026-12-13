use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const CHECK_POINT_INSIDE_TRIANGLE: u32 = 0x00de_a6b0;
const CLIP_SEPARATOR: u32 = 0x0106_3cd8;
const NORMALIZED_TOLERANCE: u32 = 0x0101_41cc;
const ONES: u32 = 0x010e_c7f0;
const POINT_TO_LINE_DISTANCE: u32 = 0x00de_94b0;
const SEGMENT_DISTANCE: u32 = 0x00de_a450;
const TRIANGLE_VERTEX_0: u32 = 0x08;
const VERTEX_POSITION: u32 = 0x10;
type Vec4 = [f32; 4];
const ZERO_LANES: u32 = 0x010c_7160;
fn add_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] + b[lane])
}
fn corner_position(e: &Engine, triangle: u32, slot: u32) -> Vec4 {
    let vertex = e.mem.u32(triangle + TRIANGLE_VERTEX_0 + 4 * slot);
    load_vec(e, vertex + VERTEX_POSITION)
}
fn cross_ps(first: Vec4, second: Vec4) -> Vec4 {
    let negative = mul_ps(shuffle_d2(second), shuffle_c9(first));
    let positive = mul_ps(shuffle_c9(second), shuffle_d2(first));
    sub_ps(negative, positive)
}
fn fcom_ah(st0: f64, st1: f64) -> u8 {
    if st0.is_nan() || st1.is_nan() {
        0x45
    } else if st0 > st1 {
        0
    } else if st0 < st1 {
        0x01
    } else {
        0x40
    }
}
fn is_normalized_3(e: &mut Engine, vector: u32, flag: u32, tolerance: u32) -> bool {
    let at = e
        .call(IS_NORMALIZED_3, &args![vector, flag, tolerance])
        .u32();
    e.mem.u8(at) != 0
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
fn mul_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] * b[lane])
}
fn next_corner(k: u32) -> u32 {
    (9i32 >> (k.wrapping_mul(2) & 31)) as u32 & 3
}
fn parity_even(masked: u8) -> bool {
    masked.count_ones() % 2 == 0
}
fn report_message(e: &mut Engine, pieces: &[ReportPiece], line: u32) {
    e.with_stack(0x220, |e, frame| {
        let object = frame.addr();
        let buffer = frame.addr() + 0x10;
        typed_call!(FAMILY,0x00cb_1600, crate::havok::dispatch_ops::support_90_hk_err_stream_construct::hk_err_stream_construct(e, Ptr::new(object), buffer, 0x200u32));
        let mut stream = object;
        for piece in pieces {
            stream = match piece {
                ReportPiece::Text(text) => {
                    typed_call!(FAMILY,0x00cc_01c0, crate::havok::service_ops::hkostream::writes_through_the_writer_and_returns_this(e, Ptr::new(stream), Ptr::new(*text))).addr()
                }
                ReportPiece::Float(bits) => e
                    .call(STRING_BUFFER_APPEND_FLOAT, &args![stream, *bits])
                    .u32(),
            };
        }
        let reporter = e.mem.u32(ERROR_REPORTER);
        e.vcall(
            reporter,
            0x0c,
            &args![0u32, 0xffff_ffffu32, buffer, MESH_SOURCE_FILE, line],
        );
        typed_call!(FAMILY,0x00cc_00e0, crate::havok::dispatch_ops::support_90_hk_ostream_destruct::hk_ostream_destruct(e, Ptr::new(object)));
    });
}
fn squared_distance(a: Vec4, b: Vec4) -> f32 {
    let difference = sub_ps(a, b);
    sum_of_three(mul_ps(difference, difference))
}
fn store_vec(e: &mut Engine, addr: u32, value: Vec4) {
    for (lane, word) in value.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
fn sub_ps(a: Vec4, b: Vec4) -> Vec4 {
    std::array::from_fn(|lane| a[lane] - b[lane])
}
fn sum_of_three(p: Vec4) -> f32 {
    p[2] + (p[1] + p[0])
}
const ERROR_REPORTER: u32 = 0x0126_8360;
const IS_NORMALIZED_3: u32 = 0x00c7_f520;
const MESH_SOURCE_FILE: u32 = 0x010e_aeb4;
const STRING_BUFFER_APPEND_FLOAT: u32 = 0x00cc_0320;
fn shuffle_c9(v: Vec4) -> Vec4 {
    [v[1], v[2], v[0], v[3]]
}
fn shuffle_d2(v: Vec4) -> Vec4 {
    [v[2], v[0], v[1], v[3]]
}
// Typed from 00e19d60
pub fn mesh_clip_triangles(
    e: &mut Engine,
    mesh_a: Ptr,
    triangle_a: u32,
    mesh_b: Ptr,
    triangle_b: u32,
    tolerance: f32,
) -> u8 {
    let tolerance_q = x87_load32(tolerance.to_bits());
    let tol2_bits = store_float(rounded(tolerance_q * tolerance_q));
    let tol2 = x87_load32(tol2_bits);
    let meshes = [mesh_a, mesh_b];
    let triangles = [triangle_a, triangle_b];
    e.with_stack(0x200, |e, frame| {
        let s = frame.addr();
        let out = s + 0x10;
        let split_point = s + 0xb0;
        let segment_p0 = s + 0x70;
        let segment_p1 = s + 0x90;
        let segment_q0 = s + 0x40;
        let segment_q1 = s + 0x50;
        let parameter_s = s + 0x24;
        let parameter_t = s + 0x2c;
        let ones = load_vec(e, ONES);
        // Edges of a against edges of b.
        for i in 0..3u32 {
            let p0 = corner_position(e, triangle_a, i);
            let p1 = corner_position(e, triangle_a, next_corner(i));
            store_vec(e, segment_p0, p0);
            store_vec(e, segment_p1, p1);
            for j in 0..3u32 {
                let q0 = corner_position(e, triangle_b, j);
                let q1 = corner_position(e, triangle_b, next_corner(j));
                store_vec(e, segment_q0, q0);
                store_vec(e, segment_q1, q1);
                let distance = e
                    .call(
                        SEGMENT_DISTANCE,
                        &args![
                            segment_p0,
                            segment_p1,
                            segment_q0,
                            segment_q1,
                            parameter_s,
                            parameter_t
                        ],
                    )
                    .st0;
                if fcom_ah(tolerance_q, distance) & 0x41 != 0 {
                    continue;
                }
                let along = e.mem.f32(parameter_s);
                let point = add_ps(mul_ps(sub_ps(ones, [along; 4]), p0), mul_ps(p1, [along; 4]));
                store_vec(e, split_point, point);
                let from_p0 = squared_distance(p0, point);
                let mut first_ok = fcom_ah(tol2, x87_load32(from_p0.to_bits())) & 0x01 != 0;
                let mut second_ok = first_ok;
                let from_p1 = squared_distance(p1, point);
                if !parity_even(fcom_ah(x87_load32(from_p1.to_bits()), tol2) & 0x41) {
                    first_ok = false;
                }
                let from_q0 = squared_distance(q0, point);
                if !parity_even(fcom_ah(x87_load32(from_q0.to_bits()), tol2) & 0x41) {
                    second_ok = false;
                }
                let from_q1 = squared_distance(q1, point);
                if !parity_even(fcom_ah(x87_load32(from_q1.to_bits()), tol2) & 0x41) {
                    second_ok = false;
                }
                if first_ok && second_ok {
                    typed_call!(
                        FAMILY,
                        0x00e1_91a0,
                        crate::havok::link_ops::hkgpmesh::splits_an_edge_at_a_new_vertex(
                            e,
                            mesh_a,
                            Ptr::new(out),
                            triangle_a,
                            i,
                            Ptr::new(split_point),
                            0
                        )
                    );
                    typed_call!(
                        FAMILY,
                        0x00e1_91a0,
                        crate::havok::link_ops::hkgpmesh::splits_an_edge_at_a_new_vertex(
                            e,
                            mesh_b,
                            Ptr::new(out),
                            triangle_b,
                            j,
                            Ptr::new(split_point),
                            0
                        )
                    );
                    let along_bits = x87_quiet_bits(e.mem.u32(parameter_s));
                    let across_bits = x87_quiet_bits(e.mem.u32(parameter_t));
                    report_message(
                        e,
                        &[
                            ReportPiece::Text(0x010e_b040),
                            ReportPiece::Float(along_bits),
                            ReportPiece::Text(CLIP_SEPARATOR),
                            ReportPiece::Float(across_bits),
                        ],
                        0x89f,
                    );
                    return 0;
                }
            }
        }
        // Vertices of one triangle against the edges of the other.
        for pass in [1usize, 0] {
            let vertex_triangle = triangles[1 - pass];
            let edge_triangle = triangles[pass];
            let edge_mesh = meshes[pass];
            for v in 0..3u32 {
                let vertex = e.mem.u32(vertex_triangle + TRIANGLE_VERTEX_0 + 4 * v);
                let at = vertex + VERTEX_POSITION;
                for edge in 0..3u32 {
                    let point = load_vec(e, at);
                    let end_0 = corner_position(e, edge_triangle, edge);
                    store_vec(e, segment_q0, end_0);
                    let end_1 = corner_position(e, edge_triangle, next_corner(edge));
                    store_vec(e, segment_q1, end_1);
                    e.mem.set_f32(s + 0x68, 1.0);
                    let near_0 = squared_distance(point, end_0);
                    if !parity_even(fcom_ah(x87_load32(near_0.to_bits()), tol2) & 0x05) {
                        continue;
                    }
                    let near_1 = squared_distance(point, end_1);
                    if !parity_even(fcom_ah(x87_load32(near_1.to_bits()), tol2) & 0x05) {
                        continue;
                    }
                    let distance = e
                        .call(
                            POINT_TO_LINE_DISTANCE,
                            &args![at, segment_q0, segment_q1, s + 0x68],
                        )
                        .st0;
                    if fcom_ah(tol2, distance) & 0x41 == 0 {
                        typed_call!(
                            FAMILY,
                            0x00e1_91a0,
                            crate::havok::link_ops::hkgpmesh::splits_an_edge_at_a_new_vertex(
                                e,
                                edge_mesh,
                                Ptr::new(out),
                                edge_triangle,
                                edge,
                                Ptr::new(at),
                                0
                            )
                        );
                        report_message(e, &[ReportPiece::Text(0x010e_b028)], 0x8b7);
                        return 1;
                    }
                }
            }
        }
        // The plane of each triangle against the edges of the other.
        let zero = e.mem.f32(0x0101_1d78);
        let three = e.mem.f32(0x0101_7718);
        let half = e.mem.f32(0x0101_6248);
        let plane_at = s + 0x90;
        let flag = s + 0x73;
        for (q, r) in [(0usize, 1usize), (1, 0)] {
            let plane_triangle = triangles[q];
            let other_triangle = triangles[1 - q];
            let v0 = corner_position(e, plane_triangle, 0);
            let v1 = corner_position(e, plane_triangle, 1);
            let v2 = corner_position(e, plane_triangle, 2);
            store_vec(e, s + 0xc0, v0);
            store_vec(e, s + 0xd0, v1);
            store_vec(e, s + 0xe0, v2);
            let normal = cross_ps(sub_ps(v1, v0), sub_ps(v2, v0));
            let squared = sum_of_three(mul_ps(normal, normal));
            let estimate = rsqrt_estimate(squared);
            let refined = (half * estimate) * (three - (squared * estimate) * estimate);
            let scale = if squared == zero { 0.0 } else { refined };
            let plane_normal = mul_ps([scale; 4], normal);
            store_vec(e, plane_at, plane_normal);
            let offset = e.mem.f32(ZERO_LANES) - sum_of_three(mul_ps(plane_normal, v0));
            e.mem
                .set_u32(plane_at + 0xc, x87_quiet_bits(offset.to_bits()));
            let tolerance_bits = x87_quiet_bits(e.mem.u32(NORMALIZED_TOLERANCE));
            if !is_normalized_3(e, plane_at, flag, tolerance_bits) {
                continue;
            }
            let plane = load_vec(e, plane_at);
            for i in 0..3u32 {
                let a0 = corner_position(e, other_triangle, i);
                let a1 = corner_position(e, other_triangle, next_corner(i));
                let signed_distance = |position: Vec4| {
                    let products = mul_ps(position, plane);
                    (products[2] + (products[1] + products[0])) + plane[3]
                };
                let clamp = |distance: f32| {
                    let magnitude = x87_quiet_bits(distance.to_bits()) & 0x7fff_ffff;
                    if !parity_even(fcom_ah(x87_load32(magnitude), tolerance_q) & 0x41) {
                        0
                    } else {
                        x87_quiet_bits(distance.to_bits())
                    }
                };
                let d0_bits = clamp(signed_distance(a0));
                let d1_bits = clamp(signed_distance(a1));
                let product = rounded(x87_load32(d1_bits) * x87_load32(d0_bits));
                if parity_even(fcom_ah(product, e.mem.f64(0x0101_2060)) & 0x05) {
                    continue;
                }
                let fraction = store_float(rounded(
                    x87_load32(d0_bits) / rounded(x87_load32(d0_bits) - x87_load32(d1_bits)),
                ));
                let fraction_v = f32::from_bits(fraction);
                let point = add_ps(
                    mul_ps(sub_ps(ones, [fraction_v; 4]), a0),
                    mul_ps([fraction_v; 4], a1),
                );
                let from_a0 = squared_distance(point, a0);
                store_vec(e, split_point, point);
                if fcom_ah(x87_load32(from_a0.to_bits()), tol2) & 0x41 != 0 {
                    continue;
                }
                let from_a1 = squared_distance(point, a1);
                if fcom_ah(x87_load32(from_a1.to_bits()), tol2) & 0x41 != 0 {
                    continue;
                }
                let inside = e
                    .call(
                        CHECK_POINT_INSIDE_TRIANGLE,
                        &args![
                            split_point,
                            s + 0xc0,
                            s + 0xd0,
                            s + 0xe0,
                            x87_quiet_bits(e.mem.u32(0x010c_8440))
                        ],
                    )
                    .bool();
                if !inside {
                    continue;
                }
                typed_call!(
                    FAMILY,
                    0x00e1_91a0,
                    crate::havok::link_ops::hkgpmesh::splits_an_edge_at_a_new_vertex(
                        e,
                        meshes[r],
                        Ptr::<()>::new(s + 0x70),
                        other_triangle,
                        i,
                        Ptr::new(split_point),
                        0
                    )
                );
                typed_call!(
                    FAMILY,
                    0x00e1_9200,
                    crate::havok::link_ops::hkgpmesh::splits_a_triangle_into_three(
                        e,
                        meshes[q],
                        plane_triangle,
                        Ptr::new(split_point),
                        0
                    )
                );
                let t = store_float(rounded(
                    x87_load32(d0_bits) / rounded(x87_load32(d0_bits) - x87_load32(d1_bits)),
                ));
                report_message(
                    e,
                    &[
                        ReportPiece::Text(0x010e_b010),
                        ReportPiece::Float(x87_quiet_bits(t)),
                    ],
                    0x8d7,
                );
                return 1;
            }
        }
        0
    })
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
enum ReportPiece {
    Text(u32),
    Float(u32),
}
