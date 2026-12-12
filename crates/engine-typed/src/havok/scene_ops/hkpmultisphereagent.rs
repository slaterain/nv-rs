use super::{load_vec, store_vec};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const AGENTS: u32 = 0x0c;
const CD_SHAPE_KEY: u32 = 0x04;
const FRAME_SIZE: u32 = 0x100;
fn build_locals(e: &mut Engine, frame: u32, body_a: u32) {
    let motion = e.mem.u32(body_a + 8);
    typed_call!(
        FAMILY,
        0x00d4_31b0,
        crate::havok::dispatch_ops::hkptransformagent::hkp_motion_state_copy_constructor(
            e,
            Ptr::new(frame + MOTION),
            Ptr::new(motion)
        )
    );
    e.call(SPHERE_CONSTRUCT, &args![frame + SPHERE, 0.0f32]);
    e.mem.set_u32(frame + CD_MOTION, frame + MOTION);
    e.mem.set_u32(frame + CD_PARENT, body_a);
}
fn place_sphere(e: &mut Engine, frame: u32, body_a: u32, sphere: u32, outputs: &[u32]) {
    let rotated = rotate(e, frame + MOTION, load_vec(e, sphere));
    let motion = e.mem.u32(body_a + 8);
    for &offset in outputs {
        let base = load_vec(e, motion + offset);
        store_vec(
            e,
            frame + MOTION + offset,
            std::array::from_fn(|lane| base[lane] + rotated[lane]),
        );
    }
    let radius = x87_quiet_bits(e.mem.u32(sphere + 0xc));
    e.mem.set_u32(frame + SPHERE + SPHERE_RADIUS, radius);
    e.mem.set_u32(frame + CD_SHAPE, frame + SPHERE);
}
const CD_MOTION: u32 = 0x08;
const CD_PARENT: u32 = 0x0c;
const CD_SHAPE: u32 = 0x00;
const MOTION: u32 = 0x30;
const SPHERE: u32 = 0x10;
const SPHERE_CONSTRUCT: u32 = 0x00cd_8160;
const SPHERE_RADIUS: u32 = 0x10;

fn rotate(e: &Engine, motion: u32, v: Vec4) -> Vec4 {
    let column0 = load_vec(e, motion);
    let column1 = load_vec(e, motion + 0x10);
    let column2 = load_vec(e, motion + 0x20);
    std::array::from_fn(|lane| (v[1] * column1[lane] + v[0] * column0[lane]) + v[2] * column2[lane])
}

type Vec4 = [f32; 4];
const SLOT_GET_CLOSEST_POINTS: u32 = 0x08;
const SPHERE_TYPE: u32 = 0x0c;
const TABLE_AGENT: u32 = 0x1a0;
fn agent_function(
    e: &Engine,
    dispatcher: u32,
    table: u32,
    own_type: u32,
    other_type: u32,
    slot: u32,
) -> u32 {
    let kind = e.mem.u8(dispatcher
        .wrapping_add(table)
        .wrapping_add(own_type << 5)
        .wrapping_add(other_type));
    e.mem.u32(
        dispatcher
            .wrapping_add(u32::from(kind) * 0x14)
            .wrapping_add(FUNCTIONS + slot),
    )
}
fn shape_type(e: &Engine, body: u32) -> u32 {
    let shape = e.mem.u32(body);
    e.mem.u32(shape + 0xc)
}
const FUNCTIONS: u32 = 0x9a0;
const SLOT_LINEAR_CAST: u32 = 0x0c;
const SLOT_GET_PENETRATIONS: u32 = 0x04;
const FLIPPED_PENETRATIONS_VTABLE: u32 = 0x010c_e81c;
fn with_flipped_record(
    e: &mut Engine,
    vtable: u32,
    closest: bool,
    collector: u32,
    f: impl FnOnce(&mut Engine, u32),
) {
    e.with_stack(0xc, |e, record| {
        let record = record.addr();
        e.mem.set_u32(record + 8, collector);
        if closest {
            let max = x87_quiet_bits(e.mem.u32(MAX_FLOAT));
            e.mem.set_u32(record + 4, max);
        } else {
            e.mem.set_u8(record + 4, 0);
        }
        e.mem.set_u32(record, vtable);
        f(e, record)
    })
}
const MAX_FLOAT: u32 = 0x0104_da48;
const FLIPPED_CLOSEST_VTABLE: u32 = 0x010c_e7fc;
fn flip_cast_records(
    e: &mut Engine,
    frame: u32,
    input: u32,
    output: u32,
    early_out: u32,
) -> (u32, u32, u32) {
    let copy = frame;
    let first = frame + 0x70;
    let second = frame + 0xa0;
    let max = x87_quiet_bits(e.mem.u32(MAX_FLOAT));
    let bytes = e.mem.bytes(input, 0x70);
    e.mem.write(copy, &bytes);
    for lane in 0..4 {
        let path = e.mem.u32(input + 0x50 + 4 * lane);
        let mask = e.mem.u32(PATH_SIGN_MASK + 4 * lane);
        e.mem.set_u32(copy + 0x50 + 4 * lane, path ^ mask);
        e.mem.set_u32(first + 0x10 + 4 * lane, path);
    }
    e.mem.set_u32(first, FLIPPED_CAST_VTABLE);
    e.mem.set_u32(first + 4, max);
    e.mem.set_u32(first + 0x20, output);
    if early_out == 0 {
        return (copy, first, 0);
    }
    e.mem.set_u32(second, FLIPPED_CAST_VTABLE);
    e.mem.set_u32(second + 4, max);
    for lane in 0..4 {
        let path = e.mem.u32(input + 0x50 + 4 * lane);
        e.mem.set_u32(second + 0x10 + 4 * lane, path);
    }
    e.mem.set_u32(second + 0x20, early_out);
    (copy, first, second)
}
const FLIPPED_CAST_VTABLE: u32 = 0x010c_e80c;
const PATH_SIGN_MASK: u32 = 0x010c_44d0;
fn flip_contacts(e: &mut Engine, result: u32, first_point: u32, saved: f32) {
    let mut point = first_point;
    while point < e.mem.u32(result) {
        let normal = load_vec(e, point + 0x10);
        let position = load_vec(e, point);
        let scale = normal[3];
        store_vec(
            e,
            point,
            std::array::from_fn(|lane| scale * normal[lane] + position[lane]),
        );
        for lane in 0..4 {
            let bits = e.mem.u32(point + 0x10 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(point + 0x10 + 4 * lane, bits ^ mask);
        }
        point += 0x30;
    }
    if e.mem.f32(result + 0x3030) != saved {
        for lane in 0..4 {
            let bits = e.mem.u32(result + 0x3020 + 4 * lane);
            let mask = e.mem.u32(SIGN_MASK + 4 * lane);
            e.mem.set_u32(result + 0x3020 + 4 * lane, bits ^ mask);
        }
        let third = e.mem.u8(result + 0x304a);
        let rotated = (third >> 4) | ((third & 0xf) << 4);
        let second = e.mem.u8(result + 0x3049);
        e.mem.set_u8(result + 0x304a, rotated);
        let first = e.mem.u8(result + 0x3048);
        e.mem.set_u8(result + 0x3049, first);
        e.mem.set_u8(result + 0x3048, second);
        let head = e.mem.u16(result + 0x3040);
        let other = u32::from(second)
            .wrapping_add(u32::from(first))
            .wrapping_sub(1);
        let other_at = (result + 0x3040).wrapping_add(other.wrapping_mul(2));
        let moved = e.mem.u16(other_at);
        e.mem.set_u16(result + 0x3040, moved);
        e.mem.set_u16(other_at, head);
        if e.mem.u8(result + 0x3048) & e.mem.u8(result + 0x3049) == 2 {
            let low = e.mem.u16(result + 0x3042);
            let high = e.mem.u16(result + 0x3044);
            e.mem.set_u16(result + 0x3042, high);
            e.mem.set_u16(result + 0x3044, low);
        }
    }
}
const SIGN_MASK: u32 = 0x010c_4c00;
const BASE_VTABLE: u32 = 0x0102_e388;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
// Typed from 00d443a0
pub fn hkp_multi_sphere_agent_cleanup(e: &mut Engine, this: Ptr, owner: u32) {
    let me = this.addr();
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(me + AGENTS + 4) {
        let data = e.mem.u32(me + AGENTS);
        let agent = e.mem.u32(data + index * 8 + 4);
        e.vcall(agent, 0x1c, &args![owner]);
        index += 1;
    }
    e.vcall(me, 0, &args![1u32]);
}

// Typed from 00d443e0
pub fn hkp_multi_sphere_agent_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let mut entry = e.mem.u32(me + AGENTS);
        let mut key = e.mem.i32(me + AGENTS + 4) - 1;
        while key >= 0 {
            let sphere = shape.wrapping_add(e.mem.u32(entry).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30, 0x40, 0x50]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, key as u32);
            let agent = e.mem.u32(entry + 4);
            e.vcall(agent, 0x18, &args![frame, body_b, input, output]);
            entry += 8;
            key -= 1;
        }
    });
}

// Typed from 00d444f0
pub fn hkp_multi_sphere_agent_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let mut entry = e.mem.u32(me + AGENTS);
        let mut key = e.mem.i32(me + AGENTS + 4) - 1;
        while key >= 0 {
            let sphere = shape.wrapping_add(e.mem.u32(entry).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, key as u32);
            let agent = e.mem.u32(entry + 4);
            e.vcall(agent, 0x10, &args![frame, body_b, input, output]);
            entry += 8;
            key -= 1;
        }
    });
}

// Typed from 00d445e0
pub fn static_closest_points_goes_through_the_dispatcher_table(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < e.mem.i32(shape + 0x10) {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let dispatcher = e.mem.u32(input);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(
                e,
                dispatcher,
                TABLE_AGENT,
                own_type,
                other_type,
                SLOT_GET_CLOSEST_POINTS,
            );
            e.call(function, &args![frame, body_b, input, output]);
            index += 1;
        }
    });
}

// Typed from 00d446f0
pub fn hkp_multi_sphere_agent_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let data = e.mem.u32(me + AGENTS);
        let mut index = e.mem.i32(me + AGENTS + 4) - 1;
        while index >= 0 {
            let sphere = shape.wrapping_add((index as u32).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let agent = e.mem.u32(data + 4);
            e.vcall(agent, 0x14, &args![frame, body_b, input, output, early_out]);
            index -= 1;
        }
    });
}

// Typed from 00d447f0
pub fn static_linear_cast_passes_the_early_out_word(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < e.mem.i32(shape + 0x10) {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let dispatcher = e.mem.u32(input);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(
                e,
                dispatcher,
                TABLE_AGENT,
                own_type,
                other_type,
                SLOT_LINEAR_CAST,
            );
            e.call(function, &args![frame, body_b, input, output, early_out]);
            index += 1;
        }
    });
}

// Typed from 00d44900
pub fn hkp_multi_sphere_agent_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    let me = this.addr();
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let mut entry = e.mem.u32(me + AGENTS);
        let mut key = e.mem.i32(me + AGENTS + 4) - 1;
        while key >= 0 {
            let sphere = shape.wrapping_add(e.mem.u32(entry).wrapping_add(2) << 4);
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, key as u32);
            let agent = e.mem.u32(entry + 4);
            e.vcall(agent, 0xc, &args![frame, body_b, input, collector]);
            if e.mem.u8(collector + 4) != 0 {
                break;
            }
            entry += 8;
            key -= 1;
        }
    });
}

// Typed from 00d449f0
pub fn static_get_penetrations_stops_when_the_collector_says_so(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    let shape = e.mem.u32(body_a);
    e.with_stack(FRAME_SIZE, |e, frame| {
        let frame = frame.addr();
        build_locals(e, frame, body_a);
        let other_type = shape_type(e, body_b);
        let mut index = 0i32;
        while index < e.mem.i32(shape + 0x10) {
            let sphere = shape + 0x20 + 0x10 * index as u32;
            place_sphere(e, frame, body_a, sphere, &[0x30]);
            e.mem.set_u32(frame + CD_SHAPE_KEY, index as u32);
            let dispatcher = e.mem.u32(input);
            let own_type = e.mem.u32(frame + SPHERE + SPHERE_TYPE);
            let function = agent_function(
                e,
                dispatcher,
                TABLE_AGENT,
                own_type,
                other_type,
                SLOT_GET_PENETRATIONS,
            );
            e.call(function, &args![frame, body_b, input, collector]);
            if e.mem.u8(collector + 4) != 0 {
                break;
            }
            index += 1;
        }
    });
}

// Typed from 00d44de0
pub fn flipped_get_penetrations_swaps_the_bodies_and_wraps_the_collector(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(
        e,
        FLIPPED_PENETRATIONS_VTABLE,
        false,
        collector,
        |e, record| {
            typed_call!(FAMILY,0x00d4_49f0, crate::havok::scene_ops::hkpmultisphereagent::static_get_penetrations_stops_when_the_collector_says_so(e, body_b, body_a, input, record));
        },
    );
}

// Typed from 00d44e20
pub fn flipped_closest_points_wraps_the_output_with_the_maximum_float(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    with_flipped_record(e, FLIPPED_CLOSEST_VTABLE, true, output, |e, record| {
        typed_call!(FAMILY,0x00d4_45e0, crate::havok::scene_ops::hkpmultisphereagent::static_closest_points_goes_through_the_dispatcher_table(e, body_b, body_a, input, record));
    });
}

// Typed from 00d44e60
pub fn flipped_linear_cast_copies_the_input_with_a_negated_path(
    e: &mut Engine,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    e.with_stack(0xd0, |e, frame| {
        let (copy, first, second) = flip_cast_records(e, frame.addr(), input, output, early_out);
        typed_call!(FAMILY,0x00d4_47f0, crate::havok::scene_ops::hkpmultisphereagent::static_linear_cast_passes_the_early_out_word(e, body_b, body_a, copy, first, second));
    });
}

// Typed from 00d44f50
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_get_penetrations(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    collector: u32,
) {
    with_flipped_record(
        e,
        FLIPPED_PENETRATIONS_VTABLE,
        false,
        collector,
        |e, record| {
            typed_call!(FAMILY,0x00d4_4900, crate::havok::scene_ops::hkpmultisphereagent::hkp_multi_sphere_agent_get_penetrations(e, this, body_b, body_a, input, record));
        },
    );
}

// Typed from 00d44f90
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_get_closest_points(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
) {
    with_flipped_record(e, FLIPPED_CLOSEST_VTABLE, true, output, |e, record| {
        typed_call!(
            FAMILY,
            0x00d4_44f0,
            crate::havok::scene_ops::hkpmultisphereagent::hkp_multi_sphere_agent_get_closest_points(
                e, this, body_b, body_a, input, record
            )
        );
    });
}

// Typed from 00d44fd0
pub fn hkp_symmetric_agent_linear_cast_multi_sphere_process_collision(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    result: u32,
) {
    let saved = e.mem.f32(result + 0x3030);
    let first_point = e.mem.u32(result);
    typed_call!(
        FAMILY,
        0x00d4_43e0,
        crate::havok::scene_ops::hkpmultisphereagent::hkp_multi_sphere_agent_process_collision(
            e, this, body_b, body_a, input, result
        )
    );
    flip_contacts(e, result, first_point, saved);
}

// Typed from 00d450f0
pub fn hkp_multi_sphere_agent_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let me = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(me + AGENTS + 8);
    e.mem.set_u32(me + AGENTS + 4, 0);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        let data = e.mem.u32(me + AGENTS);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK) << 3],
        );
    }
    e.mem.set_u32(me + AGENTS, 0);
    e.mem.set_u32(me + AGENTS + 8, DONT_DEALLOCATE_FLAG);
    e.mem.set_u32(me, BASE_VTABLE);
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(me + 4));
        e.vcall(allocator, 8, &args![me, size]);
    }
    this
}

// Typed from 00d45160
pub fn hkp_symmetric_agent_multi_sphere_linear_cast(
    e: &mut Engine,
    this: Ptr,
    body_a: u32,
    body_b: u32,
    input: u32,
    output: u32,
    early_out: u32,
) {
    e.with_stack(0xd0, |e, frame| {
        let (copy, first, second) = flip_cast_records(e, frame.addr(), input, output, early_out);
        typed_call!(
            FAMILY,
            0x00d4_46f0,
            crate::havok::scene_ops::hkpmultisphereagent::hkp_multi_sphere_agent_linear_cast(
                e, this, body_b, body_a, copy, first, second
            )
        );
    });
}
