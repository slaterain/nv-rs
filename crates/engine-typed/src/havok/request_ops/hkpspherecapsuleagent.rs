use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
const LABEL_END: u32 = 0x010c_41f8;
const LABEL_SPHERE_CAPSULE: u32 = 0x010c_f158;
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn store_ends(e: &mut Engine, at: u32, ends: [Vec4; 2]) {
    store_vec(e, at, ends[0]);
    store_vec(e, at + 0x10, ends[1]);
}
fn world_ends(e: &Engine, body: u32) -> [Vec4; 2] {
    let shape = e.mem.u32(body);
    let motion = e.mem.u32(body + 8);
    let rows = load_matrix(e, motion);
    [0x20, 0x30].map(|offset| transform_point(&rows, load_vec(e, shape + offset)))
}
fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}
fn transform_point(rows: &[Vec4; 4], point: Vec4) -> Vec4 {
    let by_y = zip_with([point[1]; 4], rows[1], |a, b| a * b);
    let by_x = zip_with([point[0]; 4], rows[0], |a, b| a * b);
    let by_z = zip_with([point[2]; 4], rows[2], |a, b| a * b);
    let moved = zip_with(by_z, rows[3], |a, b| a + b);
    let first = zip_with(by_y, by_x, |a, b| a + b);
    zip_with(first, moved, |a, b| a + b)
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn sum3(v: Vec4) -> f32 {
    v[2] + (v[1] + v[0])
}
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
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
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
fn closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    profile_record(e, LABEL_SPHERE_CAPSULE);
    if let Some(found) = contact(e, body_a.addr(), body_b.addr(), input.addr()) {
        e.with_stack(0x28, |e, point| {
            let point = point.addr();
            store_vec(e, point, found.position);
            store_vec(e, point + 0x10, found.normal);
            e.mem.set_u32(point + 0x20, body_a.addr());
            e.mem.set_u32(point + 0x24, body_b.addr());
            e.vcall(collector.addr(), 4, &args![point]);
        });
    }
    profile_record(e, LABEL_END);
}
fn contact(e: &mut Engine, body_a: u32, body_b: u32, input: u32) -> Option<Contact> {
    let shape_a = e.mem.u32(body_a);
    let centre_at = e.mem.u32(body_a + 8) + 0x30;
    let shape_b = e.mem.u32(body_b);
    let ends = world_ends(e, body_b);
    let closest = e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, ends);
        typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(
                e,
                Ptr::new(centre_at),
                Ptr::new(frame),
                Ptr::new(frame + 0x10),
                Ptr::new(frame + 0x20)
            )
        );
        load_vec(e, frame + 0x20)
    });
    let radius_a = f64::from(e.mem.f32(shape_a + 0x10));
    let radius_b = e.mem.f32(shape_b + 0x10);
    let radius_sum = crate::native::to_float(radius_a + f64::from(radius_b));
    let centre = load_vec(e, centre_at);
    let difference = zip_with(centre, closest, |centre, closest| centre - closest);
    let reach = crate::native::to_float(f64::from(e.mem.f32(input + 8)) + f64::from(radius_sum));
    let distance_squared = sum3(mul(difference, difference));
    let reach_squared = crate::native::to_float(f64::from(reach) * f64::from(reach));
    if reach_squared <= distance_squared {
        return None;
    }
    let (normal, distance) = if distance_squared > 0.0 {
        let root =
            crate::native::to_float(e.call(X87_SQRT, &args![f64::from(distance_squared)]).f64());
        (difference, root)
    } else {
        (perpendicular(ends), 0.0)
    };
    let scale = inverse_length(e, sum3(mul(normal, normal)));
    let mut normal = mul([scale; 4], normal);
    let gap = crate::native::to_float(f64::from(radius_b) - f64::from(distance));
    let position = add_lanes(mul([gap; 4], normal), centre);
    normal[3] = crate::native::to_float(f64::from(distance) - f64::from(radius_sum));
    Some(Contact { position, normal })
}
struct Contact {
    position: Vec4,
    normal: Vec4,
}
const X87_SQRT: u32 = 0x00ec_6040;
fn perpendicular(ends: [Vec4; 2]) -> Vec4 {
    let direction = zip_with(ends[1], ends[0], |end, start| end - start);
    let magnitude = |lane: usize| x87_quiet(direction[lane]).abs();
    let (x, y, z) = (magnitude(0), magnitude(1), magnitude(2));
    let (other, kept, least) = if x > y { (0, 1, y) } else { (1, 0, x) };
    let smallest = if least > z { kept } else { 2 };
    let mut normal = [0.0f32; 4];
    normal[other] = x87_quiet(direction[smallest]);
    normal[smallest] = f32::from_bits(x87_quiet_bits(direction[other].to_bits()) ^ 0x8000_0000);
    normal
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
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
// Typed from 00d3e330
pub fn hkp_sphere_capsule_agent_static_get_penetrations(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    _unused_3: u32,
    collector: Ptr,
) {
    profile_record(e, LABEL_SPHERE_CAPSULE);
    let shape_a = e.mem.u32(body_a.addr());
    let centre_at = e.mem.u32(body_a.addr() + 8) + 0x30;
    let shape_b = e.mem.u32(body_b.addr());
    let ends = world_ends(e, body_b.addr());
    let closest = e.with_stack(0x30, |e, frame| {
        let frame = frame.addr();
        store_ends(e, frame, ends);
        typed_call!(
            FAMILY,
            0x00d2_30e0,
            crate::havok::contact_ops::hklinesegmentutil::hk_line_segment_closest_point(
                e,
                Ptr::new(centre_at),
                Ptr::new(frame),
                Ptr::new(frame + 0x10),
                Ptr::new(frame + 0x20)
            )
        );
        load_vec(e, frame + 0x20)
    });
    let radius_sum = crate::native::to_float(
        f64::from(e.mem.f32(shape_b + 0x10)) + f64::from(e.mem.f32(shape_a + 0x10)),
    );
    let centre = load_vec(e, centre_at);
    let difference = zip_with(centre, closest, |centre, closest| centre - closest);
    let distance_squared = sum3(mul(difference, difference));
    let reach_squared = crate::native::to_float(f64::from(radius_sum) * f64::from(radius_sum));
    if reach_squared > distance_squared {
        e.vcall(collector.addr(), 4, &args![body_a, body_b]);
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3e510
pub fn hkp_sphere_capsule_agent_get_penetrations(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: u32,
    collector: Ptr,
) {
    typed_call!(FAMILY,0x00d3_e330, crate::havok::request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_static_get_penetrations(e, body_a, body_b, input, collector));
}

// Typed from 00d3e850
pub fn hkp_sphere_capsule_agent_get_closest_points(
    e: &mut Engine,
    _this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3ebe0
pub fn check_closest_points(e: &mut Engine, body_a: Ptr, body_b: Ptr, input: Ptr, collector: Ptr) {
    closest_points(e, body_a, body_b, input, collector);
}

// Typed from 00d3f000
pub fn hkp_symmetric_agent_linear_cast_sphere_capsule_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d3_e510, crate::havok::request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_get_penetrations(e, this, body_b, body_a, input.addr(), Ptr::new(flip)));
    });
}

// Typed from 00d3f040
pub fn check_symmetric_penetration(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_body_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d3_e330, crate::havok::request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_static_get_penetrations(e, body_b, body_a, input.addr(), Ptr::new(flip)));
    });
}

// Typed from 00d3f080
pub fn hkp_sphere_capsule_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    profile_record(e, LABEL_SPHERE_CAPSULE);
    let id_at = this.addr() + 0xc;
    let record = e.mem.u32(output.addr());
    match contact(e, body_a.addr(), body_b.addr(), input.addr()) {
        Some(found) => {
            store_vec(e, record, found.position);
            store_vec(e, record + 0x10, found.normal);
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
        }
        None => {
            let id = e.mem.u16(id_at);
            if id != 0xffff {
                let manager = e.mem.u32(this.addr() + 8);
                let second = e.mem.u32(output.addr() + 4);
                e.vcall(manager, 0x14, &args![u32::from(id), second]);
                e.mem.set_u16(id_at, 0xffff);
            }
        }
    }
    profile_record(e, LABEL_END);
}

// Typed from 00d3f480
pub fn hkp_symmetric_agent_linear_cast_sphere_capsule_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: u32,
) {
    with_flip_collector(e, output, |e, flip| {
        typed_call!(FAMILY,0x00d3_e850, crate::havok::request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_get_closest_points(e, this, body_b, body_a, input, Ptr::new(flip)));
    });
}

// Typed from 00d3f4c0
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
            0x00d3_ebe0,
            crate::havok::request_ops::hkpspherecapsuleagent::check_closest_points(
                e,
                body_b,
                body_a,
                input,
                Ptr::new(flip)
            )
        );
    });
}

// Typed from 00d3f500
pub fn hkp_symmetric_agent_linear_cast_sphere_capsule_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    symmetric_process_collision(e, output.addr(), |e| {
        typed_call!(FAMILY,0x00d3_f080, crate::havok::request_ops::hkpspherecapsuleagent::hkp_sphere_capsule_agent_process_collision(e, this, body_b, body_a, input, output));
    });
}
