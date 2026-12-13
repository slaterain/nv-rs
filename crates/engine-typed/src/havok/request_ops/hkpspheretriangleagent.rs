use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn penetrations(e: &mut Engine, this: Option<u32>, body_a: u32, body_b: u32, collector: u32) {
    profile_record(e, LABEL_SPHERE_TRIANGLE);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let shape = e.mem.u32(body_b);
        let cache = cache_of(e, this, frame, body_b);
        let rows = load_matrix(e, e.mem.u32(body_b + 8));
        let centre = load_vec(e, e.mem.u32(body_a + 8) + 0x30);
        store_vec(e, frame + POINT, into_triangle_space(&rows, centre));
        e.call(
            CLOSEST_POINT_TRIANGLE,
            &args![frame + POINT, shape + 0x20, cache, frame + RESULT, 0u32],
        );
        let distance = x87_quiet(e.mem.f32(frame + RESULT + 0x10));
        if radius_sum(e, body_a, body_b) > distance {
            e.vcall(collector, 4, &args![body_a, body_b]);
        }
    });
    profile_record(e, LABEL_END);
}
const CLOSEST_POINT_TRIANGLE: u32 = 0x00cd_7850;
const FRAME_SIZE: u32 = 0xd0;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_SPHERE_TRIANGLE: u32 = 0x010c_f0d4;
const POINT: u32 = 0;
const RESULT: u32 = 0x10;
fn cache_of(e: &mut Engine, this: Option<u32>, frame: u32, body_b: u32) -> u32 {
    match this {
        Some(this) => this + 0x10,
        None => {
            let shape = e.mem.u32(body_b);
            typed_call!(FAMILY,0x00cd_7160, crate::havok::contact_ops::support_90_right_angle_triangle_factors::right_angle_triangle_factors(e, Ptr::new(shape + 0x20), Ptr::new(frame + CACHE)));
            frame + CACHE
        }
    }
}
fn into_triangle_space(rows: &[Vec4; 4], centre: Vec4) -> Vec4 {
    let difference = sub(centre, rows[3]);
    let low = unpcklps(rows[0], rows[1]);
    let high = unpckhps(rows[0], rows[1]);
    let x_column = movlhps(low, rows[2]);
    let y_column = shufps(movhlps(x_column, low), rows[2], 0xd4);
    let z_column = shufps(high, rows[2], 0xe4);
    let by_y = mul([difference[1]; 4], y_column);
    let by_x = mul([difference[0]; 4], x_column);
    let by_z = mul([difference[2]; 4], z_column);
    add_lanes(add_lanes(by_y, by_x), by_z)
}
fn radius_sum(e: &Engine, body_a: u32, body_b: u32) -> f32 {
    crate::native::to_float(f64::from(radius(e, body_a)) + f64::from(radius(e, body_b)))
}
const CACHE: u32 = 0x40;
fn radius(e: &Engine, body: u32) -> f32 {
    x87_quiet(e.mem.f32(e.mem.u32(body) + 0x10))
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
}
fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn movhlps(a: Vec4, b: Vec4) -> Vec4 {
    [b[2], b[3], a[2], a[3]]
}
fn movlhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], a[1], b[0], b[1]]
}
fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
}
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn unpckhps(a: Vec4, b: Vec4) -> Vec4 {
    [a[2], b[2], a[3], b[3]]
}
fn unpcklps(a: Vec4, b: Vec4) -> Vec4 {
    [a[0], b[0], a[1], b[1]]
}
fn profile_record(e: &mut Engine, label: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, label);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 12);
    }
}
const PROFILE_SLOT: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
fn time_stamp_low() -> u32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| {
            u32::from_le_bytes((elapsed.as_nanos()).to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
fn closest_points(
    e: &mut Engine,
    this: Option<u32>,
    bodies: (u32, u32),
    input: u32,
    collector: u32,
) {
    profile_record(e, LABEL_SPHERE_TRIANGLE);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let cache = cache_of(e, this, frame, bodies.1);
        let feature = if this.is_none() { frame + FEATURE } else { 0 };
        let Some(found) = touch(e, frame, bodies, input, cache, feature) else {
            return;
        };
        let point = frame + CD_POINT;
        store_vec(e, point, found.position);
        store_vec(e, point + 0x10, found.normal);
        e.mem.set_u32(point + 0x20, bodies.0);
        e.mem.set_u32(point + 0x24, bodies.1);
        if this.is_none() {
            let kind = e.mem.u8(frame + FEATURE);
            e.mem.set_u8(frame + KIND, kind);
            if e.mem.u32(input + 4) != 0 && kind != 0 {
                match ask_feature(e, frame, bodies, point, point + 0x10) {
                    0 => return,
                    1 => {
                        e.call(SET_NORMAL, &args![point, frame + NORMAL_COPY]);
                    }
                    _ => {}
                }
            }
        }
        e.vcall(collector, 4, &args![point]);
    });
    profile_record(e, LABEL_END);
}
const CD_POINT: u32 = 0xa0;
const FEATURE: u32 = 0x30;
const KIND: u32 = 0x38;
const NORMAL_COPY: u32 = 0x80;
const SET_NORMAL: u32 = 0x00ca_ad60;
fn ask_feature(e: &mut Engine, frame: u32, bodies: (u32, u32), position: u32, normal: u32) -> u32 {
    let (body_a, body_b) = bodies;
    copy_vec(e, normal, frame + NORMAL_COPY);
    copy_vec(e, position, frame + POSITION_COPY);
    let shape_a = e.mem.u32(body_a);
    let motion_a = e.mem.u32(body_a + 8);
    let shape_b = e.mem.u32(body_b);
    let motion_b = e.mem.u32(body_b + 8);
    e.vcall(
        shape_b,
        WELD_SLOT,
        &args![
            frame + FEATURE + 2,
            frame + KIND,
            frame + POSITION_COPY,
            motion_b,
            shape_a,
            motion_a,
            frame + NORMAL_COPY
        ],
    )
    .u32()
}
fn touch(
    e: &mut Engine,
    frame: u32,
    bodies: (u32, u32),
    input: u32,
    cache: u32,
    feature: u32,
) -> Option<Touch> {
    let (body_a, body_b) = bodies;
    store_world_vertices(e, frame + VERTICES, body_b);
    let centre_at = e.mem.u32(body_a + 8) + 0x30;
    let _answer = e
        .call(
            CLOSEST_POINT_TRIANGLE,
            &args![centre_at, frame + VERTICES, cache, frame + RESULT, feature],
        )
        .u32();
    let sum = radius_sum(e, body_a, body_b);
    let distance = x87_quiet(e.mem.f32(frame + RESULT + 0x10));
    let tolerance = x87_quiet(e.mem.f32(input + 8));
    let reach = crate::native::to_float(f64::from(tolerance) + f64::from(sum));
    if reach > distance {
        let inside = crate::native::to_float(f64::from(radius(e, body_b)) - f64::from(distance));
        let mut normal = load_vec(e, frame + RESULT);
        let position = add_lanes(mul([inside; 4], normal), load_vec(e, centre_at));
        normal[3] = crate::native::to_float(f64::from(distance) - f64::from(sum));
        Some(Touch { position, normal })
    } else {
        None
    }
}
const POSITION_COPY: u32 = 0x90;
struct Touch {
    position: Vec4,
    normal: Vec4,
}
const VERTICES: u32 = 0x50;
const WELD_SLOT: u32 = 0x40;
fn store_world_vertices(e: &mut Engine, at: u32, body_b: u32) {
    let shape = e.mem.u32(body_b);
    let rows = load_matrix(e, e.mem.u32(body_b + 8));
    for n in 0..3 {
        let vertex = transform_point(&rows, load_vec(e, shape + 0x20 + 0x10 * n));
        store_vec(e, at + 0x10 * n, vertex);
    }
}
fn transform_point(rows: &[Vec4; 4], point: Vec4) -> Vec4 {
    let by_y = zip_with([point[1]; 4], rows[1], |a, b| a * b);
    let by_x = zip_with([point[0]; 4], rows[0], |a, b| a * b);
    let by_z = zip_with([point[2]; 4], rows[2], |a, b| a * b);
    let moved = zip_with(by_z, rows[3], |a, b| a + b);
    let first = zip_with(by_y, by_x, |a, b| a + b);
    zip_with(first, moved, |a, b| a + b)
}
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn with_flip_body_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_BODY_COLLECTOR_VTABLE);
        e.mem.set_u8(flip + 4, 0);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}
const FLIP_BODY_COLLECTOR_VTABLE: u32 = 0x010c_e81c;
fn release_id(e: &mut Engine, this: u32, output: u32) {
    let id = e.mem.u16(this + 0xc);
    if id != 0xffff {
        let manager = e.mem.u32(this + 8);
        let second = e.mem.u32(output + 4);
        e.vcall(manager, 0x14, &args![u32::from(id), second]);
        e.mem.set_u16(this + 0xc, 0xffff);
    }
}
fn with_flip_collector(e: &mut Engine, output: u32, f: impl FnOnce(&mut Engine, u32)) {
    e.with_stack(0xc, |e, flip| {
        let flip = flip.addr();
        e.mem.set_u32(flip, FLIP_COLLECTOR_VTABLE);
        let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        e.mem.set_u32(flip + 4, large);
        e.mem.set_u32(flip + 8, output);
        f(e, flip);
    });
}
const FLIP_COLLECTOR_VTABLE: u32 = 0x010c_e7fc;
const LARGE_FLOAT: u32 = 0x0104_da48;
fn symmetric_process_collision(
    e: &mut Engine,
    output: u32,
    run_collision: impl FnOnce(&mut Engine),
) {
    let mut point = e.mem.u32(output);
    let old_time = e.mem.f32(output + 0x3030);
    run_collision(e);
    while point < e.mem.u32(output) {
        let normal: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + 0x10 + offset));
        let position: [f32; 4] = [0, 4, 8, 12].map(|offset| e.mem.f32(point + offset));
        for lane in 0..4usize {
            e.mem.set_f32(
                point + 4 * u32::try_from(lane).expect("index fits in a game word"),
                normal[3] * normal[lane] + position[lane],
            );
        }
        negate_xyz(e, point + 0x10);
        point += 0x30;
    }
    let new_time = e.mem.f32(output + 0x3030);

    if old_time != new_time {
        negate_xyz(e, output + 0x3020);
        flip_toi_words(e, output + 0x3040);
    }
}
fn flip_toi_words(e: &mut Engine, base: u32) {
    let packed = e.mem.u8(base + 0xa);
    let swapped = (packed >> 4) | ((packed & 0xf) << 4);
    let old_9 = e.mem.u8(base + 9);
    e.mem.set_u8(base + 0xa, swapped);
    let old_8 = e.mem.u8(base + 8);
    e.mem.set_u8(base + 9, old_8);
    e.mem.set_u8(base + 8, old_9);
    let index = u32::from(old_9)
        .wrapping_add(u32::from(old_8))
        .wrapping_sub(1);
    let other_at = base.wrapping_add(index.wrapping_mul(2));
    let first = e.mem.u16(base);
    let other = e.mem.u16(other_at);
    e.mem.set_u16(base, other);
    e.mem.set_u16(other_at, first);
    if e.mem.u8(base + 8) & e.mem.u8(base + 9) == 2 {
        let at_2 = e.mem.u16(base + 2);
        let at_4 = e.mem.u16(base + 4);
        e.mem.set_u16(base + 2, at_4);
        e.mem.set_u16(base + 4, at_2);
    }
}
fn negate_xyz(e: &mut Engine, at: u32) {
    for lane in 0..4u32 {
        let mask = e.mem.u32(NEGATE_XYZ_MASK + 4 * lane);
        let value = e.mem.u32(at + 4 * lane) ^ mask;
        e.mem.set_u32(at + 4 * lane, value);
    }
}
const NEGATE_XYZ_MASK: u32 = 0x010c_4c00;
// Typed from 00d3d2a0
pub fn hkp_sphere_triangle_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    _input: u32,
    collector: Ptr,
) {
    penetrations(
        e,
        Some(this.addr()),
        body_a.addr(),
        body_b.addr(),
        collector.addr(),
    );
}

// Typed from 00d3d3e0
pub fn check_penetration(e: &mut Engine, body_a: Ptr, body_b: Ptr, _input: u32, collector: Ptr) {
    penetrations(e, None, body_a.addr(), body_b.addr(), collector.addr());
}

// Typed from 00d3d6b0
pub fn hkp_sphere_triangle_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    closest_points(
        e,
        Some(this.addr()),
        (body_a.addr(), body_b.addr()),
        input.addr(),
        collector.addr(),
    );
}

// Typed from 00d3d8c0
pub fn run_closest(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    closest_points(
        e,
        None,
        (body_a.addr(), body_b.addr()),
        input.addr(),
        collector.addr(),
    );
}

// Typed from 00d3dd10
pub fn hkp_symmetric_agent_linear_cast_sphere_triangle_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d3_d2a0, crate::havok::request_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_get_penetrations(e, this, body_b, body_a, input.addr(), Ptr::new(flip)));
    });
}

// Typed from 00d3dd50
pub fn check_symmetric_penetration(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_d3e0,
            crate::havok::request_ops::hkpspheretriangleagent::check_penetration(
                e,
                body_b,
                body_a,
                input.addr(),
                Ptr::new(flip)
            )
        );
    });
}

// Typed from 00d3dd90
pub fn hkp_sphere_triangle_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, LABEL_SPHERE_TRIANGLE);
    let id_at = this.addr() + 0xc;
    let record = e.mem.u32(output.addr());
    let bodies = (body_a.addr(), body_b.addr());
    let finished = e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        let cache = this.addr() + 0x10;
        let Some(found) = touch(e, frame, bodies, input.addr(), cache, frame + FEATURE) else {
            release_id(e, this.addr(), output.addr());
            return true;
        };
        store_vec(e, record, found.position);
        store_vec(e, record + 0x10, found.normal);
        let kind = e.mem.u8(frame + FEATURE);
        e.mem.set_u8(frame + KIND, kind);
        if kind != 0 {
            match ask_feature(e, frame, bodies, record, record + 0x10) {
                0 => {
                    release_id(e, this.addr(), output.addr());
                    return false;
                }
                1 => {
                    let changed = load_vec(e, frame + NORMAL_COPY);
                    let normal = load_vec(e, record + 0x10);
                    let kept = [changed[0], changed[1], changed[2], normal[3]];
                    store_vec(e, record + 0x10, kept);
                }
                _ => {}
            }
        }
        if e.mem.u16(id_at) == 0xffff {
            let manager = e.mem.u32(this.addr() + 8);
            let id = e
                .vcall(
                    manager,
                    0xc,
                    &args![body_a, body_b, input, output, 0u32, record],
                )
                .u16();
            e.mem.set_u16(id_at, id);
        }
        let id = e.mem.u16(id_at);
        if id != 0xffff {
            e.mem.set_u32(record + 0x20, u32::from(id));
            let free = e.mem.u32(output.addr());
            e.mem.set_u32(output.addr(), free.wrapping_add(0x30));
        }
        true
    });
    if finished {
        profile_record(e, LABEL_END);
    }
}

// Typed from 00d3e0d0
pub fn hkp_symmetric_agent_linear_cast_sphere_triangle_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d3_d6b0, crate::havok::request_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_get_closest_points(e, this, body_b, body_a, input, Ptr::new(flip)));
    });
}

// Typed from 00d3e110
pub fn check_symmetric_closest_points(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_d8c0,
            crate::havok::request_ops::hkpspheretriangleagent::run_closest(
                e,
                body_b,
                body_a,
                input,
                Ptr::new(flip)
            )
        );
    });
}

// Typed from 00d3e150
pub fn hkp_symmetric_agent_linear_cast_sphere_triangle_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        typed_call!(FAMILY,0x00d3_dd90, crate::havok::request_ops::hkpspheretriangleagent::hkp_sphere_triangle_agent_process_collision(e, this, body_b, body_a, input, output));
    });
}
