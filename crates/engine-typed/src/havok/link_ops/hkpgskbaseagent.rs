use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const GSK_SOLVE: u32 = 0x00da_ad40;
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
const LABEL_PENETRATIONS_END: u32 = 0x0107_6f38;
const LABEL_ST_SEP_NORMAL: u32 = 0x010d_5204;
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
fn monitor_record(e: &mut Engine, label: u32) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0xc);
    }
}
fn monitor_record_pair(e: &mut Engine) {
    let index: u32 = e.global(MONITOR_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![index]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, LABEL_LT_GSK);
        e.mem.set_u32(cursor + 0xc, LABEL_STTIM);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
const LABEL_LT_GSK: u32 = 0x010d_5218;
const LABEL_STTIM: u32 = 0x010d_5210;
const MONITOR_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
const GSK_INIT_OTHER: u32 = 0x00da_fcd0;
const GSK_INIT_TYPE_3: u32 = 0x00da_fe70;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_START: u32 = 0x010c_f22c;
const ZERO_LIMIT: u32 = 0x0101_1d78;
#[allow(clippy::too_many_arguments)] // Preserve the parameters of the translated helper.
fn emit_contact(
    e: &mut Engine,
    x: u32,
    a: u32,
    b: u32,
    input: u32,
    collector: u32,
    shape_b: u32,
    gap: f32,
    radius_a: f32,
) {
    let normal = lanes(e, x + 0x30);
    let point = lanes(e, x + 0x40);
    let negative_radius = -x87_quiet(radius_a);
    let moved = [0, 1, 2, 3].map(|i| negative_radius * normal[i] + point[i]);
    set_lanes(e, x + 0x40, moved);
    let negative_gap = -gap;
    let local = [0, 1, 2, 3].map(|i| negative_gap * normal[i] + moved[i]);
    let offset = lanes(e, x + 0xb0);
    let delta = [0, 1, 2, 3].map(|i| local[i] - offset[i]);
    let (m0, m1, m2) = (lanes(e, x + 0x80), lanes(e, x + 0x90), lanes(e, x + 0xa0));
    let low = unpcklps(m0, m1);
    let high = unpckhps(m0, m1);
    let column0 = movlhps(low, m2);
    let column1 = shufps(movhlps(column0, low), m2, 0xd4);
    let column2 = shufps(high, m2, 0xe4);
    let by_y = shufps(delta, delta, 0x55);
    let by_x = shufps(delta, delta, 0x00);
    let by_z = shufps(delta, delta, 0xaa);
    let mut world = [0.0f32; 4];
    for i in 0..4 {
        world[i] = (by_y[i] * column1[i] + by_x[i] * column0[i]) + column2[i] * by_z[i];
    }
    set_lanes(e, x + 0x60, world);
    if e.mem.u32(shape_b + 0xc) == 3 && e.mem.u32(input + 4) != 0 {
        if e.mem.u32(x + 0x114) != 0 {
            typed_call!(
                FAMILY,
                0x00da_9790,
                crate::havok::gsk::export_cache(e, Ptr::new(x + 0x100), Ptr::new(x + 0x10))
            );
        }
        let direction = lanes(e, x + 0x70);
        set_lanes(e, x + 0x20, direction);
        let second_motion = e.mem.u32(b + 8);
        let first_motion = e.mem.u32(a + 8);
        let count_a = u32::from(e.mem.u8(x + 0x18));
        let second_ids = x + 0x10 + count_a * 2;
        e.mem.set_u32(x + 0xc, second_motion);
        e.mem.set_u32(x + 0x1c, second_ids);
        let verdict = e
            .vcall(
                shape_b,
                0x40,
                &args![
                    second_ids,
                    x + 0x19,
                    x + 0x60,
                    second_motion,
                    e.mem.u32(a),
                    first_motion,
                    x + 0x20
                ],
            )
            .u32();
        if verdict == 0 {
            return;
        }
        if verdict == 1 {
            let refined = lanes(e, x + 0x20);
            set_lanes(e, x + 0x70, refined);
        }
    }
    let world = lanes(e, x + 0x60);
    let second_motion = e.mem.u32(b + 8);
    let rows = [
        lanes(e, second_motion),
        lanes(e, second_motion + 0x10),
        lanes(e, second_motion + 0x20),
        lanes(e, second_motion + 0x30),
    ];
    let spread_y = shufps(world, world, 0x55);
    let spread_x = shufps(world, world, 0x00);
    let spread_z = shufps(world, world, 0xaa);
    let mut moved_point = [0.0f32; 4];
    for i in 0..4 {
        let sum = (spread_y[i] * rows[1][i] + spread_x[i] * rows[0][i])
            + (spread_z[i] * rows[2][i] + rows[3][i]);
        moved_point[i] = sum;
    }
    set_lanes(e, x + 0xd0, moved_point);
    let normal = lanes(e, x + 0x70);
    set_lanes(e, x + 0xe0, normal);
    e.mem.set_f32(x + 0xec, x87_quiet(e.mem.f32(x + 0x50)));
    e.mem.set_u32(x + 0xf0, a);
    e.mem.set_u32(x + 0xf4, b);
    let table = e.mem.u32(collector);
    let callback = e.mem.u32(table + 4);
    e.call(callback, &args![collector, x + 0xd0]);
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
// Typed from 00dac020
pub fn hkp_gsk_base_agent_calc_separating_normal(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    gsk: Ptr,
    out: Ptr,
) {
    let (a, b) = (body_a.addr(), body_b.addr());
    let shape_b = e.mem.u32(b);
    let motion_b = e.mem.u32(b + 8);
    let motion_a = e.mem.u32(a + 8);
    let shape_a = e.mem.u32(a);
    e.with_stack(0x80, |e, frame| {
        let x = frame.addr();
        let (result, transform) = (x + 0x10, x + 0x20);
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
        e.call(
            GSK_SOLVE,
            &args![gsk.addr(), shape_a, shape_b, transform, result],
        );
        let distance = e.mem.f32(result + 0xc);
        let vector = lanes(e, result);
        let rows = motion_rows(e, e.mem.u32(a + 8));
        set_lanes(e, out.addr(), rotate_by_rows(vector, rows));
        let gap = surface_gap(
            distance,
            e.mem.f32(shape_a + 0x10),
            e.mem.f32(shape_b + 0x10),
        );
        e.mem.set_f32(out.addr() + 0xc, gap);
    });
}

// Typed from 00dac0b0
pub fn hkp_gsk_base_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    _unused_4: u32,
    collector: Ptr,
) {
    let t = this.addr();
    monitor_record_pair(e);
    monitor_record(e, LABEL_ST_SEP_NORMAL);
    let (a, b) = (body_a.addr(), body_b.addr());
    let shape_b = e.mem.u32(b);
    let motion_b = e.mem.u32(b + 8);
    let motion_a = e.mem.u32(a + 8);
    let shape_a = e.mem.u32(a);
    e.with_stack(0x400, |e, frame| {
        let x = frame.addr();
        let (object, result, transform) = (x + 0x30, x + 0x20, x + 0x1b0);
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
        let count_a = u32::from(e.mem.u8(t + 0x14));
        let flags = u32::from(e.mem.u8(cache + 0xa));
        init_gsk_object(e, object, (count_a, count_b), flags, 1);
        convert_vertex_ids(e, (shape_a, shape_b), cache, object, (x + 0x50, x + 0x110));
        let failed = e
            .call(
                GSK_SOLVE,
                &args![object, shape_a, shape_b, transform, result],
            )
            .u32();
        if e.mem.u32(object + 0x14) != 0 {
            typed_call!(
                FAMILY,
                0x00da_9790,
                crate::havok::gsk::export_cache(e, Ptr::new(object), Ptr::new(cache))
            );
        }
        if failed != 0 {
            set_lanes(e, t + 0x20, [0.0; 4]);
            e.vcall(collector.addr(), 4, &args![a, b]);
        } else {
            let vector = lanes(e, result);
            let gap = surface_gap(
                vector[3],
                e.mem.f32(shape_a + 0x10),
                e.mem.f32(shape_b + 0x10),
            );
            let rows = motion_rows(e, e.mem.u32(a + 8));
            set_lanes(e, t + 0x20, rotate_by_rows(vector, rows));
            e.mem.set_f32(t + 0x2c, gap);
            if f64::from(gap) < 0.0 {
                e.vcall(collector.addr(), 4, &args![a, b]);
            }
        }
    });
    monitor_record(e, LABEL_PENETRATIONS_END);
}

// Typed from 00dac2b0
pub fn hkp_gsk_base_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    collector: Ptr,
) {
    monitor_record(e, LABEL_START);
    let (a, b) = (body_a.addr(), body_b.addr());
    let shape_b = e.mem.u32(b);
    let motion_b = e.mem.u32(b + 8);
    let motion_a = e.mem.u32(a + 8);
    let shape_a = e.mem.u32(a);
    let outcome = e.with_stack(0x400, |e, frame| {
        let x = frame.addr();
        let (cache, result, transform, object) = (x + 0x14, x + 0x20, x + 0x30, x + 0x70);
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
        let init = if e.mem.u32(shape_b + 0xc) == 3 {
            GSK_INIT_TYPE_3
        } else {
            GSK_INIT_OTHER
        };
        e.call(init, &args![cache, shape_a, shape_b, transform]);
        let count_b = u32::from(e.mem.u8(cache + 9));
        let flags = u32::from(e.mem.u8(cache + 0xa));
        let count_a = u32::from(e.mem.u8(cache + 8));
        init_gsk_object(e, object, (count_a, count_b), flags, 1);
        convert_vertex_ids(e, (shape_a, shape_b), cache, object, (x + 0x90, x + 0x150));
        let failed = e
            .call(
                GSK_SOLVE,
                &args![object, shape_a, shape_b, transform, result],
            )
            .u32();
        (failed == 0).then(|| e.mem.f32(result + 0xc))
    });
    monitor_record(e, LABEL_END);
    let report = match outcome {
        None => true,
        Some(distance) => {
            let gap = surface_gap(
                distance,
                e.mem.f32(shape_a + 0x10),
                e.mem.f32(shape_b + 0x10),
            );
            f64::from(gap) < f64::from(e.mem.f32(ZERO_LIMIT))
        }
    };
    if report {
        e.vcall(collector.addr(), 4, &args![a, b]);
    }
}

// Typed from 00dac450
pub fn hkp_gsk_base_agent_static_get_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    monitor_record(e, LABEL_START);
    let (a, b) = (body_a.addr(), body_b.addr());
    let motion_a = e.mem.u32(a + 8);
    let motion_b = e.mem.u32(b + 8);
    let shape_a = e.mem.u32(a);
    let shape_b = e.mem.u32(b);
    e.with_stack(0x290, |e, frame| {
        let x = frame.addr();
        e.mem.set_u32(x + 0xc, shape_a);
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(x + 0x80),
                Ptr::new(motion_a),
                Ptr::new(motion_b)
            )
        );
        let init = if e.mem.u32(shape_b + 0xc) == 3 {
            GSK_INIT_TYPE_3
        } else {
            GSK_INIT_OTHER
        };
        e.call(init, &args![x + 0x10, shape_a, shape_b, x + 0x80]);
        let count_a = u32::from(e.mem.u8(x + 0x18));
        let count_b = u32::from(e.mem.u8(x + 0x19));
        let flags = u32::from(e.mem.u8(x + 0x1a));
        e.mem.set_u32(x + 0x104, count_b);
        e.mem.set_u32(x + 0x108, flags & 0xf);
        e.mem.set_u32(x + 0x100, count_a);
        e.mem.set_u32(x + 0x10c, flags >> 4);
        e.mem.set_u32(x + 0x110, 0);
        e.mem.set_u32(x + 0x114, 0);
        e.vcall(shape_a, 0x3c, &args![x + 0x10, count_a, x + 0x120]);
        let second_ids = x + 0x10 + count_a * 2;
        e.vcall(shape_b, 0x3c, &args![second_ids, count_b, x + 0x1e0]);
        let failed = e
            .call(
                GSK_SOLVE,
                &args![x + 0x100, shape_a, shape_b, x + 0x80, x + 0xc0],
            )
            .u32();
        if failed == 0 {
            typed_call!(
                FAMILY,
                0x00da_9880,
                crate::havok::gsk::convert_feature(
                    e,
                    Ptr::new(x + 0x100),
                    Ptr::new(x + 0xc0),
                    Ptr::new(x + 0x30)
                )
            );
            typed_call!(
                FAMILY,
                0x00c7_f700,
                crate::havok::maths::set_rotated_dir(
                    e,
                    Ptr::new(x + 0x70),
                    Ptr::new(motion_a),
                    Ptr::new(x + 0x30)
                )
            );
            let radius_a = e.mem.f32(shape_a + 0x10);
            let radius_b = e.mem.f32(shape_b + 0x10);
            let raw = e.mem.f32(x + 0x50);
            let gap = crate::native::to_float(
                (f64::from(raw) - f64::from(radius_a)) - f64::from(radius_b),
            );
            e.mem.set_f32(x + 0xc, gap);
            let gap = e.mem.f32(x + 0xc);
            e.mem.set_f32(x + 0x50, gap);
            let tolerance = e.mem.f32(input.addr() + 8);
            if f64::from(tolerance) > f64::from(gap) {
                emit_contact(
                    e,
                    x,
                    a,
                    b,
                    input.addr(),
                    collector.addr(),
                    shape_b,
                    gap,
                    radius_a,
                );
            }
        }
    });
    monitor_record(e, LABEL_END);
}

// Typed from 00dac9e0
pub fn hkp_gsk_base_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    monitor_record(e, LABEL_START);
    let (a, b) = (body_a.addr(), body_b.addr());
    let motion_b = e.mem.u32(b + 8);
    let motion_a = e.mem.u32(a + 8);
    e.with_stack(0x100, |e, frame| {
        let x = frame.addr();
        let transform = x + 0x80;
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
        let shape_a = e.mem.u32(a);
        let shape_b = e.mem.u32(b);
        e.mem.set_u32(x + 0x24, shape_a);
        e.mem.set_u32(x + 0x1c, transform);
        e.mem.set_u32(x + 0x28, shape_b);
        let tolerance = x87_quiet(e.mem.f32(input.addr() + 8));
        e.mem.set_u32(x + 0x20, e.mem.u32(a + 8));
        e.mem.set_f32(x + 0x2c, tolerance);
        let missed = typed_call!(
            FAMILY,
            0x00da_bca0,
            crate::havok::gsk::closest_point(
                e,
                Ptr::new(x + 0x1c),
                Ptr::new(this.addr() + 0xc),
                Ptr::new(x + 0x40),
                Ptr::new(x + 0x30)
            )
        );
        if missed == 0 {
            for i in 0..4 {
                let first = e.mem.u32(x + 0x30 + 4 * i);
                e.mem.set_u32(x + 0x50 + 4 * i, first);
            }
            for i in 0..4 {
                let second = e.mem.u32(x + 0x40 + 4 * i);
                e.mem.set_u32(x + 0x60 + 4 * i, second);
            }
            e.mem.set_u32(x + 0x70, a);
            e.mem.set_u32(x + 0x74, b);
            e.vcall(collector.addr(), 4, &args![x + 0x50]);
        }
    });
    monitor_record(e, LABEL_END);
}
