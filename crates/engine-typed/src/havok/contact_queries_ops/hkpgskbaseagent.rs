use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn convert_vertex_ids(
    e: &mut Engine,
    shapes: (u32, u32),
    cache: u32,
    object: u32,
    outputs: (u32, u32),
) {
    let first_count = e.mem.u32(object);
    e.vcall(shapes.0, 0x3c, &args![cache, first_count, outputs.0]);
    let count_b = e.mem.u32(object + 4);
    let count_a = e.mem.u32(object);
    e.vcall(
        shapes.1,
        0x3c,
        &args![cache + count_a * 2, count_b, outputs.1],
    );
}
fn init_gsk_object(e: &mut Engine, object: u32, counts: (u32, u32), flags: u32, third: u32) {
    e.mem.set_u32(object, counts.0);
    e.mem.set_u32(object + 4, counts.1);
    e.mem.set_u32(object + 8, flags & 0xf);
    e.mem.set_u32(object + 0xc, flags >> 4);
    e.mem.set_u32(object + 0x10, third);
    e.mem.set_u32(object + 0x14, 0);
}
fn lanes(e: &Engine, at: u32) -> [f32; 4] {
    [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
}
fn motion_rows(e: &Engine, motion: u32) -> [[f32; 4]; 3] {
    [
        lanes(e, motion),
        lanes(e, motion + 0x10),
        lanes(e, motion + 0x20),
    ]
}
fn rotate_by_columns(v: [f32; 4], rows: [[f32; 4]; 3]) -> [f32; 4] {
    let low = unpcklps(rows[0], rows[1]);
    let high = unpckhps(rows[0], rows[1]);
    let column0 = movlhps(low, rows[2]);
    let column1 = shufps(movhlps(column0, low), rows[2], 0xd4);
    let column2 = shufps(high, rows[2], 0xe4);
    let by_y = shufps(v, v, 0x55);
    let by_x = shufps(v, v, 0x00);
    let by_z = shufps(v, v, 0xaa);
    [0usize, 1, 2, 3].map(|i| (by_y[i] * column1[i] + by_x[i] * column0[i]) + column2[i] * by_z[i])
}
fn rotate_by_rows(v: [f32; 4], rows: [[f32; 4]; 3]) -> [f32; 4] {
    [0usize, 1, 2, 3].map(|i| (v[1] * rows[1][i] + v[0] * rows[0][i]) + v[2] * rows[2][i])
}
fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
    for (i, lane) in value.into_iter().enumerate() {
        e.mem.set_f32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            lane,
        );
    }
}
fn surface_gap(distance: f32, radius_a: f32, radius_b: f32) -> f32 {
    crate::native::to_float((f64::from(distance) - f64::from(radius_a)) - f64::from(radius_b))
}
fn movhlps(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    [src[2], src[3], dst[2], dst[3]]
}
fn movlhps(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    [dst[0], dst[1], src[0], src[1]]
}
fn shufps(dst: [f32; 4], src: [f32; 4], imm: u32) -> [f32; 4] {
    [
        dst[(imm & 3) as usize],
        dst[((imm >> 2) & 3) as usize],
        src[((imm >> 4) & 3) as usize],
        src[((imm >> 6) & 3) as usize],
    ]
}
fn unpckhps(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    [dst[2], src[2], dst[3], src[3]]
}
fn unpcklps(dst: [f32; 4], src: [f32; 4]) -> [f32; 4] {
    [dst[0], src[0], dst[1], src[1]]
}
// Typed from 00dac7f0
pub fn hkp_gsk_base_agent_get_closest_point(
    e: &mut Engine,
    this: Ptr,
    found: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    out: Ptr,
) {
    let t = this.addr();
    let (a, b) = (body_a.addr(), body_b.addr());
    let out = out.addr();
    let shape_a = e.mem.u32(a);
    let motion_a = e.mem.u32(a + 8);
    let shape_b = e.mem.u32(b);
    let motion_b = e.mem.u32(b + 8);
    e.with_stack(0x400, |e, frame| {
        let x = frame.addr();
        let (result, transform, object) = (x + 0x10, x + 0x20, x + 0x60);
        let cache = t + 0xc;
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(transform),
                Ptr::new(motion_a),
                Ptr::new(motion_b)
            )
        );
        let count_b = u32::from(e.mem.u8(t + 0x15));
        let flags = u32::from(e.mem.u8(t + 0x16));
        let count_a = u32::from(e.mem.u8(t + 0x14));
        init_gsk_object(e, object, (count_a, count_b), flags, 0);
        convert_vertex_ids(e, (shape_a, shape_b), cache, object, (x + 0x80, x + 0x140));
        typed_call!(
            FAMILY,
            0x00da_ad40,
            crate::havok::numeric_ops::hkpgsk::hkp_gsk_get_closest_feature(
                e,
                Ptr::new(object),
                Ptr::new(shape_a),
                Ptr::new(shape_b),
                Ptr::new(transform),
                Ptr::new(result)
            )
        );
        if e.mem.u32(object + 0x14) != 0 {
            typed_call!(
                FAMILY,
                0x00da_9790,
                crate::havok::gsk::export_cache(e, Ptr::new(object), Ptr::new(cache))
            );
        }
        typed_call!(
            FAMILY,
            0x00da_9880,
            crate::havok::gsk::convert_feature(
                e,
                Ptr::new(object),
                Ptr::new(result),
                Ptr::new(out)
            )
        );
        let normal = lanes(e, out);
        let rows = motion_rows(e, e.mem.u32(a + 8));
        set_lanes(e, out + 0x40, rotate_by_rows(normal, rows));
        let gap = surface_gap(
            e.mem.f32(out + 0x20),
            e.mem.f32(shape_a + 0x10),
            e.mem.f32(shape_b + 0x10),
        );
        e.mem.set_f32(out + 0x20, gap);
        if f64::from(e.mem.f32(input.addr() + 8)) > f64::from(gap) {
            let radius_a = crate::havok::quiet(e.mem.f32(shape_a + 0x10));
            let point = lanes(e, out + 0x10);
            let pulled = [0usize, 1, 2, 3].map(|i| point[i] - radius_a * normal[i]);
            set_lanes(e, out + 0x10, pulled);
            let negative_gap = -gap;
            let offset = lanes(e, transform + 0x30);
            let delta =
                [0usize, 1, 2, 3].map(|i| (negative_gap * normal[i] + pulled[i]) - offset[i]);
            let rotation = [
                lanes(e, transform),
                lanes(e, transform + 0x10),
                lanes(e, transform + 0x20),
            ];
            set_lanes(e, out + 0x30, rotate_by_columns(delta, rotation));
            e.mem.set_u8(found.addr(), 1);
        } else {
            e.mem.set_u8(found.addr(), 0);
        }
    });
}
