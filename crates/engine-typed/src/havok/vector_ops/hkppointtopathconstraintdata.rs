use super::{load_bits, load_vec, shufps, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
type Vec4 = [f32; 4];
const BRIDGE_ATOM_INIT: u32 = 0x00d2_1ce0;
const MAX_FRICTION: u32 = 0x1c;
const ORIENTATION_TYPE: u32 = 0x20;
const PATH: u32 = 0x18;
const PATH_TRANSFORM: u32 = 0x70;
const PIVOT_TRANSFORM: u32 = 0x30;
const POINT_TO_PATH_VTABLE: u32 = 0x010d_a004;

const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn copy_vector(e: &mut Engine, from: u32, to: u32) {
    let v = load_bits(e, from);
    for (lane, word) in v.into_iter().enumerate() {
        e.mem.set_u32(
            to + 4 * u32::try_from(lane).expect("index fits in a game word"),
            word,
        );
    }
}
fn cross_yzx(a: Vec4, b: Vec4) -> Vec4 {
    let plus = zip_with(shufps(a, a, 0xc9), shufps(b, b, 0xd2), |x, y| x * y);
    let minus = zip_with(shufps(a, a, 0xd2), shufps(b, b, 0xc9), |x, y| x * y);
    zip_with(plus, minus, |x, y| x - y)
}

// Typed from 00dee750
pub fn point_to_path_construct(e: &mut Engine, this: Ptr) -> Ptr {
    let data = this.addr();
    e.mem.set_u32(data, POINT_TO_PATH_VTABLE);
    e.mem.set_u16(data + 6, 1);
    e.mem.set_u32(data + 8, 0);
    e.mem.set_u16(data + 0xc, 1);
    e.mem.set_f32(data + MAX_FRICTION, 0.0);
    e.mem.set_u32(data + PATH, 0);
    e.mem.set_u8(data + ORIENTATION_TYPE, 1);
    for transform in [PIVOT_TRANSFORM, PATH_TRANSFORM] {
        for row in 0..4 {
            store_vec(e, data + transform + 0x10 * row, [0.0; 4]);
        }
        for row in 0..3 {
            e.mem.set_f32(data + transform + 0x10 * row + 4 * row, 1.0);
        }
    }
    e.call(BRIDGE_ATOM_INIT, &args![data + 0xc, data]);
    this
}

// Typed from 00dee870
pub fn point_to_path_set_in_world_space(
    e: &mut Engine,
    this: Ptr,
    transform_a: u32,
    transform_b: u32,
    pivot: u32,
    path: u32,
    path_transform: u32,
) {
    let data = this.addr();
    if path != 0 {
        e.call(ADD_REFERENCE, &args![path]);
    }
    let old = e.mem.u32(data + PATH);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(data + PATH, path);
    for row in 0..4 {
        copy_vector(
            e,
            path_transform + 0x10 * row,
            data + PATH_TRANSFORM + 0x10 * row,
        );
    }
    // The frame of the original: `m` + 0x10 the nearest point, +0xC its parameter, +0x20 the
    // binormal, +0x30 the tangent, +0x40 the result transform, +0x80 the frame (tangent,
    // binormal, normal, point), +0xC0 and +0x100 temporary transforms.
    e.with_stack(0x140, |e, frame| {
        let m = frame.addr();
        let (point, binormal, tangent, result, matrix) =
            (m + 0x10, m + 0x20, m + 0x30, m + 0x40, m + 0x80);
        let (first, second) = (m + 0xc0, m + 0x100);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(first),
                Ptr::new(transform_b),
                Ptr::new(path_transform)
            )
        );
        typed_call!(
            FAMILY,
            0x00c7_f690,
            crate::havok::sdk::hkvector4::set_transformed_inverse_pos(
                e,
                Ptr::new(point),
                Ptr::new(first),
                Ptr::new(pivot)
            )
        );
        let curve = e.mem.u32(data + PATH);
        let t = e.vcall(curve, 0x10, &args![0.0f32, point, point]).f32();
        e.mem.set_f32(m + 0xc, t);
        let curve = e.mem.u32(data + PATH);
        let t = x87_quiet(e.mem.f32(m + 0xc));
        e.vcall(curve, 0x14, &args![t, tangent]);
        let curve = e.mem.u32(data + PATH);
        let t = x87_quiet(e.mem.f32(m + 0xc));
        e.vcall(curve, 0x24, &args![t, binormal]);
        let tangent_vector = load_vec(e, tangent);
        let binormal_vector = load_vec(e, binormal);
        let normal = cross_yzx(tangent_vector, binormal_vector);
        copy_vector(e, binormal, matrix + 0x10);
        let point_vector = load_vec(e, point);
        store_vec(e, matrix, tangent_vector);
        store_vec(e, matrix + 0x20, normal);
        store_vec(e, matrix + 0x30, point_vector);
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(second),
                Ptr::new(path_transform),
                Ptr::new(matrix)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2240,
            crate::havok::maths::set_mul(
                e,
                Ptr::new(first),
                Ptr::new(transform_b),
                Ptr::new(second)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(result),
                Ptr::new(transform_a),
                Ptr::new(first)
            )
        );
        for row in 0..4 {
            copy_vector(e, result + 0x10 * row, data + PIVOT_TRANSFORM + 0x10 * row);
        }
    });
}

// Typed from 00deea00
pub fn the_body_space_setter_stores_the_path_and_the_pivots(
    e: &mut Engine,
    this: Ptr,
    pivot_a: u32,
    pivot_b: u32,
    path: u32,
) {
    let data = this.addr();
    if path != 0 {
        e.call(ADD_REFERENCE, &args![path]);
    }
    let old = e.mem.u32(data + PATH);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(data + PATH, path);
    for transform in [PIVOT_TRANSFORM, PATH_TRANSFORM] {
        for row in 0..4 {
            store_vec(e, data + transform + 0x10 * row, [0.0; 4]);
        }
        for row in 0..3 {
            e.mem.set_f32(data + transform + 0x10 * row + 4 * row, 1.0);
        }
    }
    copy_vector(e, pivot_a, data + PIVOT_TRANSFORM + 0x30);
    copy_vector(e, pivot_b, data + PATH_TRANSFORM + 0x30);
}
