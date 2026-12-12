use super::{load_vec, mul, store_vec, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn rotate(rows: &[Vec4; 4], v: Vec4) -> Vec4 {
    let by_y = mul(splat(v, 1), rows[1]);
    let by_x = mul(splat(v, 0), rows[0]);
    let by_z = mul(splat(v, 2), rows[2]);
    add_lanes(add_lanes(by_y, by_x), by_z)
}
fn add_lanes(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x + y)
}

fn splat(v: Vec4, lane: u8) -> Vec4 {
    shufps(v, v, 0x55 * lane)
}
fn load_matrix(e: &Engine, motion: u32) -> [Vec4; 4] {
    [0, 0x10, 0x20, 0x30].map(|offset| load_vec(e, motion + offset))
}

type Vec4 = [f32; 4];

fn shufps(dst: Vec4, src: Vec4, imm: u8) -> Vec4 {
    let pick = |from: Vec4, shift: u8| from[((imm >> shift) & 3) as usize];
    [pick(dst, 0), pick(dst, 2), pick(src, 4), pick(src, 6)]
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
fn symmetric_linear_cast(
    e: &mut Engine,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
    perform_cast: impl FnOnce(&mut Engine, u32, u32, u32),
) {
    e.with_stack(0xc0, |e, frame| {
        let frame = frame.addr();
        let copy = frame;
        let first = frame + 0x70;
        let second = frame + 0x98;
        let large = x87_quiet_bits(e.global::<u32>(LARGE_FLOAT));
        let path = input.addr() + 0x50;

        let bytes = e.mem.bytes(input.addr(), 0x70);
        e.mem.write(copy, &bytes);
        for lane in 0..4u32 {
            let mask = e.mem.u32(NEGATE_ALL_MASK + 4 * lane);
            let value = e.mem.u32(path + 4 * lane) ^ mask;
            e.mem.set_u32(copy + 0x50 + 4 * lane, value);
        }

        e.mem.set_u32(first, FLIP_CAST_COLLECTOR_VTABLE);
        e.mem.set_u32(first + 4, large);
        for lane in 0..4u32 {
            let value = e.mem.u32(path + 4 * lane);
            e.mem.set_u32(first + 0x10 + 4 * lane, value);
        }
        e.mem.set_u32(first + 0x20, cast_collector);
        let second_argument = if start_collector != 0 {
            e.mem.set_u32(second, FLIP_CAST_COLLECTOR_VTABLE);
            e.mem.set_u32(second + 4, large);
            for lane in 0..4u32 {
                let value = e.mem.u32(path + 4 * lane);
                e.mem.set_u32(second + 0x10 + 4 * lane, value);
            }
            e.mem.set_u32(second + 0x20, start_collector);
            second
        } else {
            0
        };
        perform_cast(e, copy, first, second_argument);
    });
}
const FLIP_CAST_COLLECTOR_VTABLE: u32 = 0x010c_e80c;
const NEGATE_ALL_MASK: u32 = 0x010c_44d0;
const LABEL_PROCESS: u32 = 0x010c_eae0;
fn sphere_buffer_size(count: i32) -> u32 {
    ((count as u32) << 4).wrapping_add(0x7f) & 0xffff_ff80
}
fn stack_reset(e: &mut Engine, top: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}
fn stack_take(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(router, top.wrapping_add(size));
    top
}
fn transform_spheres(e: &mut Engine, rows: &[Vec4; 4], from: u32, to: u32, count: i32) {
    let mut index = count.wrapping_sub(1);
    loop {
        let offset = (index as u32) << 4;
        let sphere = load_vec(e, from.wrapping_add(offset));
        let mut moved = transform_point(rows, sphere);
        moved[3] = sphere[3];
        store_vec(e, to.wrapping_add(offset), moved);
        index = index.wrapping_sub(1);
        if index < 0 {
            break;
        }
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
const PROFILE_END: u32 = 0x010c_41f8;
const AGENT_VTABLE: u32 = 0x010c_eaa8;
const BASE_VTABLE: u32 = 0x0102_e388;
fn symmetric_process_collision(
    e: &mut Engine,
    output: u32,
    process_contacts: impl FnOnce(&mut Engine),
) {
    let mut point = e.mem.u32(output);
    let old_time = e.mem.f32(output + 0x3030);
    process_contacts(e);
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
// Typed from 00d31770
pub fn hkp_height_field_agent_cleanup(e: &mut Engine, this: Ptr, param: u32) {
    let this = this.addr();
    if e.mem.u32(this + 8) != 0 && e.mem.i32(this + 0x10) > 0 {
        let mut index = 0i32;
        loop {
            let data = e.mem.u32(this + 0xc);
            let id = e.mem.u16(data.wrapping_add((index as u32) << 1));
            if id != 0xffff {
                let manager = e.mem.u32(this + 8);
                e.vcall(manager, 0x14, &args![u32::from(id), param]);
            }
            index = index.wrapping_add(1);
            if index >= e.mem.i32(this + 0x10) {
                break;
            }
        }
    }
    e.vcall(this, 0, &args![1u32]);
}

// Typed from 00d32030
pub fn hkp_height_field_agent_linear_cast(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    e.call(
        0x00d3_1d30,
        &args![body_a, body_b, input, cast_collector, start_collector,],
    );
}

// Typed from 00d32150
pub fn hkp_height_field_agent_get_penetrations(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    e.call(0x00d3_17d0, &args![body_a, body_b, input, collector]);
}

// Typed from 00d32170
pub fn hkp_height_field_agent_get_closest_points(
    e: &mut Engine,
    _unused_this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: Ptr,
) {
    e.call(0x00d3_19e0, &args![body_a, body_b, input, collector]);
}

// Typed from 00d32270
pub fn hk_height_field_ray_forwarding_collector_add_ray_hit(
    e: &mut Engine,
    this: Ptr,
    cd_body: Ptr,
    hit_info: Ptr,
) {
    let this = this.addr();
    let body_a = e.mem.u32(this + 0x40);
    let reach = -x87_quiet(e.mem.f32(this + 0x20));
    let fraction = e.mem.f32(hit_info.addr() + 0x10);
    let fraction_lane = x87_quiet_bits(fraction.to_bits());
    let motion = e.mem.u32(cd_body.addr() + 8);
    let cast_collector = e.mem.u32(this + 0x44);
    let path = load_vec(e, this + 0x30);
    let start = load_vec(e, this + 0x10);
    let point = add_lanes(mul([fraction; 4], path), start);
    let rows = load_matrix(e, motion);
    let normal_in = load_vec(e, hit_info.addr());
    let normal = rotate(&rows, normal_in);
    e.with_stack(0x28, |e, contact| {
        let contact = contact.addr();
        e.mem.set_u32(contact + 0x20, body_a);
        e.mem.set_u32(contact + 0x24, cd_body.addr());
        store_vec(e, contact + 0x10, normal);
        e.mem.set_u32(contact + 0x1c, fraction_lane);
        store_vec(e, contact, add_lanes(mul([reach; 4], normal), point));
        e.vcall(cast_collector, 4, &args![contact]);
    });
    let cast_fraction = x87_quiet(e.mem.f32(e.mem.u32(this + 0x44) + 4));
    let own_fraction = x87_quiet(e.mem.f32(this + 4));
    // `FCOM; TEST AH,0x41`: the cast collector's fraction is taken only when the collector's
    // own is above it.
    let kept = if own_fraction > cast_fraction {
        cast_fraction
    } else {
        own_fraction
    };
    e.mem.set_u32(this + 4, x87_quiet_bits(kept.to_bits()));
}

// Typed from 00d32370
pub fn symmetric_static_queries_swap_the_bodies_and_wrap_the_collector(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_body_collector(e, collector, |e, flip| {
        e.call(0x00d3_17d0, &args![body_b, body_a, input, flip]);
    });
}

// Typed from 00d323b0
pub fn symmetric_static_queries_swap_the_bodies_and_wrap_the_collector_ov2(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_collector(e, collector, |e, flip| {
        e.call(0x00d3_19e0, &args![body_b, body_a, input, flip]);
    });
}

// Typed from 00d323f0
pub fn symmetric_linear_casts_swap_the_bodies_and_negate_the_path(
    e: &mut Engine,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    cast_collector: u32,
    start_collector: u32,
) {
    symmetric_linear_cast(
        e,
        input,
        cast_collector,
        start_collector,
        |e, copy, first, second| {
            e.call(0x00d3_1d30, &args![body_b, body_a, copy, first, second,]);
        },
    );
}

// Typed from 00d324e0
pub fn hkp_height_field_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let this = this.addr();
    let output = output.addr();
    profile_record(e, LABEL_PROCESS);
    let shape_a = e.mem.u32(body_a.addr());
    let motion_a = e.mem.u32(body_a.addr() + 8);
    let shape_b = e.mem.u32(body_b.addr());
    let motion_b = e.mem.u32(body_b.addr() + 8);
    let (count, size, top, ids) = e.with_stack(0x40, |e, matrix| {
        let matrix = matrix.addr();
        typed_call!(
            FAMILY,
            0x00cb_22f0,
            crate::havok::maths::set_mul_inverse_mul(
                e,
                Ptr::new(matrix),
                Ptr::new(motion_b),
                Ptr::new(motion_a)
            )
        );
        let count = e.mem.i32(this + 0x10);
        let size = sphere_buffer_size(count);
        let top = stack_take(e, size);
        let ids = e.mem.u32(this + 0xc);
        let spheres = e.vcall(shape_a, 0x30, &args![top]).u32();
        let rows = load_matrix(e, matrix);
        transform_spheres(e, &rows, spheres, top, count);
        (count, size, top, ids)
    });
    let results = stack_take(e, size);
    let tolerance_bits = x87_quiet_bits(e.mem.u32(input.addr() + 8));
    e.with_stack(0xc, |e, request| {
        let request = request.addr();
        e.mem.set_u32(request, top);
        e.mem.set_u32(request + 4, count as u32);
        e.mem.set_u32(request + 8, tolerance_bits);
        e.vcall(shape_b, 0x2c, &args![request, results]);
    });
    let tolerance = f32::from_bits(x87_quiet_bits(e.mem.u32(input.addr() + 8)));
    let mut remaining = count.wrapping_sub(1);
    if remaining >= 0 {
        let offset = top.wrapping_sub(results);
        let mut at = results;
        let mut id_at = ids;
        loop {
            let distance = e.mem.f32(at.wrapping_add(0xc));
            // `FCOMPP; TEST AH,5; JP`: the contact is made unless the tolerance is below the
            // distance (a NaN makes one).
            if tolerance < distance {
                let id = e.mem.u16(id_at);
                if id != 0xffff {
                    let word = e.mem.u32(output + 4);
                    let manager = e.mem.u32(this + 8);
                    e.vcall(manager, 0x14, &args![u32::from(id), word]);
                    e.mem.set_u16(id_at, 0xffff);
                }
            } else {
                let radius = x87_quiet(e.mem.f32(at.wrapping_add(offset).wrapping_add(0xc)));
                let point = e.mem.u32(output);
                let direction = load_vec(e, at);
                let centre = load_vec(e, at.wrapping_add(offset));
                let rows = load_matrix(e, motion_b);
                let moved = add_lanes(mul([-radius; 4], direction), centre);
                store_vec(e, point, transform_point(&rows, moved));
                store_vec(e, point + 0x10, rotate(&rows, direction));
                e.mem
                    .set_u32(point + 0x1c, x87_quiet_bits(distance.to_bits()));
                if e.mem.u16(id_at) == 0xffff {
                    let manager = e.mem.u32(this + 8);
                    let made = u16::from_le_bytes(
                        (e.vcall(
                            manager,
                            0xc,
                            &args![body_a, body_b, input, output, 0u32, point],
                        )
                        .u32())
                        .to_le_bytes()[..2]
                            .try_into()
                            .unwrap(),
                    );
                    e.mem.set_u16(id_at, made);
                    if made != 0xffff {
                        let next = e.mem.u32(output);
                        e.mem.set_u32(output, next.wrapping_add(0x30));
                    }
                } else {
                    let next = e.mem.u32(output);
                    e.mem.set_u32(output, next.wrapping_add(0x30));
                }
                let id = u32::from(e.mem.u16(id_at));
                e.mem.set_u32(point + 0x20, id);
            }
            at = at.wrapping_add(0x10);
            id_at = id_at.wrapping_add(2);
            remaining = remaining.wrapping_sub(1);
            if remaining < 0 {
                break;
            }
        }
    }
    stack_reset(e, results);
    stack_reset(e, top);
    profile_record(e, PROFILE_END);
}

// Typed from 00d327e0
pub fn hkp_height_field_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let this_at = this.addr();
    e.mem.set_u32(this_at, AGENT_VTABLE);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.i32(this_at + 0x14);
    e.mem.set_u32(this_at + 0x10, 0);
    if capacity >= 0 {
        let owned = (capacity as u32) & 0x3fff_ffff;
        let bytes = owned.wrapping_add(owned);
        let data = e.mem.u32(this_at + 0xc);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(this_at + 0xc, 0);
    e.mem.set_u32(this_at + 0x14, 0x8000_0000);
    e.mem.set_u32(this_at, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let size = u32::from(e.mem.u16(this_at + 4));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![this_at, size]);
    }
    this
}

// Typed from 00d32850
pub fn hkp_symmetric_agent_linear_cast_height_field_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    output: Ptr,
) {
    let output_at = output.addr();
    symmetric_process_collision(e, output_at, |e| {
        typed_call!(
            FAMILY,
            0x00d3_24e0,
            crate::havok::agent_ops::hkpheightfieldagent::hkp_height_field_agent_process_collision(
                e, this, body_b, body_a, input, output
            )
        );
    });
}

// Typed from 00d32970
pub fn hkp_symmetric_agent_linear_cast_height_field_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_body_collector(e, collector, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_2150,
            crate::havok::agent_ops::hkpheightfieldagent::hkp_height_field_agent_get_penetrations(
                e,
                this,
                body_b,
                body_a,
                input,
                Ptr::new(flip)
            )
        );
    });
}

// Typed from 00d329b0
pub fn hkp_symmetric_agent_linear_cast_height_field_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: Ptr,
    body_b: Ptr,
    input: Ptr,
    collector: u32,
) {
    with_flip_collector(e, collector, |e, flip| {
        typed_call!(
            FAMILY,
            0x00d3_2170,
            crate::havok::agent_ops::hkpheightfieldagent::hkp_height_field_agent_get_closest_points(
                e,
                this,
                body_b,
                body_a,
                input,
                Ptr::new(flip)
            )
        );
    });
}
