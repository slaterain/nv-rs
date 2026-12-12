use super::{add_lanes, load_bits, load_vec, mul, shufps, splat, store_vec, sum3, zip_with};
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
use engine_core::x87::rsqrt_estimate;
type Vec4 = [f32; 4];
const ABORT_FLAG: u32 = 0x0126_9200;
#[derive(Clone, Copy)]
struct AgentPass {
    callback: u32,

    this: u32,
    entry: u32,
    info: u32,

    output: u32,
}
const GET_COLLISION_ENTRIES_SORTED: u32 = 0x00d0_8260;
const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;
const MAP_DESTRUCTOR: u32 = 0x00a2_9680;
const MAP_FIND_KEY: u32 = 0x00cb_18f0;
const MAP_INSERT: u32 = 0x00cb_1870;
const MAP_RESERVE: u32 = 0x00cb_1fe0;
const OUTPUT_INITIAL_FLOAT: u32 = 0x0104_da48;
fn sweep_time_of_impact(e: &mut Engine, pass: AgentPass, body: u32, frame: u32) {
    let output = pass.output;
    let info = pass.info;
    let transform = body + 0xf0;
    let old_rotation = frame + 0x70;
    for word in 0..4 {
        let value = e.mem.u32(body + 0x160 + 4 * word);
        e.mem.set_u32(old_rotation + 4 * word, value);
    }
    for part in 0..4 {
        copy_vec(e, transform + 0x10 * part, frame + 0x140 + 0x10 * part);
    }

    let mut normal = load_vec(e, output + 0x20);
    if e.mem.u32(pass.entry + 0x10) != body + 0x10 {
        let signs = load_bits(e, SIGN_MASK);
        normal = std::array::from_fn(|lane| f32::from_bits(normal[lane].to_bits() ^ signs[lane]));
    }
    let contact = load_vec(e, output + 0x10);
    let gap = sub(load_vec(e, body + 0x140), contact);
    let swept_axis = cross(normal, gap);
    store_vec(e, frame + 0xb0, swept_axis);
    let axis_length = sum3(mul(swept_axis, swept_axis)).sqrt();
    let along = sum3(mul(gap, normal));
    let distance = sum3(mul(gap, gap)).sqrt();
    let cosine = crate::native::to_float(f64::from(along) / f64::from(distance));
    let smallest_axis: f32 = e.global(MIN_AXIS_LENGTH);
    let largest_cosine = e.mem.f64(MAX_SWEEP_COSINE);

    if smallest_axis < axis_length && f64::from(cosine) < largest_cosine {
        let step = x87_quiet(e.mem.f32(info + 8));
        let saved_step_bits = x87_quiet_bits(e.mem.u32(info + 8));
        let scaled = crate::native::to_float(f64::from(step) * e.mem.f64(SWEEP_TIME_SCALE));
        e.mem.set_f32(info + 8, scaled);
        let limits = e.mem.u32(info + 0x60);
        let saved_first_bits = x87_quiet_bits(e.mem.u32(limits + 4));
        let saved_second_bits = x87_quiet_bits(e.mem.u32(limits + 8));
        e.mem.set_f32(limits + 4, scaled);
        let limits = e.mem.u32(info + 0x60);
        e.mem.set_f32(limits + 8, scaled);

        let target = crate::native::to_float(
            (f64::from(along) - f64::from(scaled) * e.mem.f64(SWEEP_DISTANCE_SCALE))
                / f64::from(distance),
        );
        let target = if target > 0.0 { target } else { 0.0 };
        let first_angle = crate::native::to_float(e.call(ARC_COSINE, &args![cosine]).st0);
        let second_angle = e.call(ARC_COSINE, &args![target]).st0;
        let angle = crate::native::to_float(f64::from(first_angle) - second_angle);
        let axis = splat(crate::native::to_float(1.0 / f64::from(axis_length)));
        let axis = mul(axis, swept_axis);
        store_vec(e, frame + 0xb0, axis);

        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + 0x100),
                Ptr::new(frame + 0xb0),
                angle
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(frame + 0x130),
                Ptr::new(frame + 0x100),
                Ptr::new(body + 0x160)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                Ptr::new(transform),
                Ptr::new(frame + 0x130)
            )
        );
        follow_body_rotation(e, body);
        pass.collide(e);

        let across = cross(axis, normal);
        let scale = inverse_length(e, sum3(mul(across, across)));
        let across = mul(splat(scale), across);
        store_vec(e, frame + 0x110, across);
        typed_call!(
            FAMILY,
            0x00cb_2450,
            crate::havok::world::set_axis_angle(
                e,
                Ptr::new(frame + 0xe0),
                Ptr::new(frame + 0x110),
                angle
            )
        );
        typed_call!(
            FAMILY,
            0x00c6_6320,
            crate::havok::maths::quaternion_set_mul(
                e,
                Ptr::new(frame + 0xd0),
                Ptr::new(frame + 0xe0),
                Ptr::new(old_rotation)
            )
        );
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                Ptr::new(transform),
                Ptr::new(frame + 0xd0)
            )
        );
        follow_body_rotation(e, body);
        pass.collide(e);

        e.call(
            QUATERNION_SET_MUL_INVERSE,
            &args![frame + 0xd0, frame + 0xe0, old_rotation],
        );
        typed_call!(
            FAMILY,
            0x00cb_2d90,
            crate::havok::maths::rotation_from_quaternion(
                e,
                Ptr::new(transform),
                Ptr::new(frame + 0xd0)
            )
        );
        follow_body_rotation(e, body);
        pass.collide(e);

        e.mem.set_u32(info + 8, saved_step_bits);
        let limits = e.mem.u32(info + 0x60);
        e.mem.set_u32(limits + 4, saved_first_bits);
        let limits = e.mem.u32(info + 0x60);
        e.mem.set_u32(limits + 8, saved_second_bits);
        e.vcall(body + 0xe0, 0x3c, &args![frame + 0x140]);
        pass.collide(e);
    }
}
const ARC_COSINE: u32 = 0x00ce_0c40;
const MAX_SWEEP_COSINE: u32 = 0x010c_c5d0;
const MIN_AXIS_LENGTH: u32 = 0x0107_18c0;
const QUATERNION_SET_MUL_INVERSE: u32 = 0x00c7_4b70;
const SWEEP_DISTANCE_SCALE: u32 = 0x0108_2cb0;
const SWEEP_TIME_SCALE: u32 = 0x0102_fc70;
fn follow_body_rotation(e: &mut Engine, body: u32) {
    let transform = body + 0xf0;
    let offset = load_vec(e, body + 0x170);
    let row_y = load_vec(e, transform + 0x10);
    let row_x = load_vec(e, transform);
    let row_z = load_vec(e, transform + 0x20);
    let swept = add_lanes(
        add_lanes(mul(splat(offset[1]), row_y), mul(splat(offset[0]), row_x)),
        mul(splat(offset[2]), row_z),
    );
    let position = sub(load_vec(e, body + 0x140), swept);
    store_vec(e, transform + 0x30, position);
}
const SIGN_MASK: u32 = 0x010c_44d0;

fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
fn cross(a: Vec4, b: Vec4) -> Vec4 {
    let plus = mul(shufps(a, a, 0xc9), shufps(b, b, 0xd2));
    let minus = mul(shufps(a, a, 0xd2), shufps(b, b, 0xc9));
    sub(plus, minus)
}

fn sub(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x - y)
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

const COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE: u32 = 0x00cf_9c60;
const PROCESS_TRACK: u32 = 0x00cf_f3c0;
const PROFILE_COLLIDE: u32 = 0x010c_c64c;
const PROFILE_ISLAND_POST_COLLIDE: u32 = 0x010c_c634;
const PROFILE_NARROW_PHASE: u32 = 0x010c_c54c;
fn read_step_info(e: &Engine, at: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.u32(at + offset))
}
fn release_world_lock(e: &mut Engine, world: u32) {
    let count = e.mem.u32(world + 0x94).wrapping_sub(1);
    e.mem.set_u32(world + 0x94, count);
    if count != 0 || e.mem.u8(world + 0x9c) != 0 {
        return;
    }
    if e.mem.u32(world + 0x8c) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
        );
    }
    if e.mem.u32(world + 0xa4) == 1 && e.mem.u32(world + 0x90) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
        );
    }
}
fn store_step_info(e: &mut Engine, at: u32, info: [u32; 4]) {
    for (index, word) in info.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(index).expect("index fits in a game word"),
            word,
        );
    }
}
const PROFILE_END: u32 = 0x010c_41f8;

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
            u32::from_le_bytes(elapsed.as_nanos().to_le_bytes()[..4].try_into().unwrap())
        })
        .unwrap_or(0)
}
// Typed from 00cf9480
pub fn collision_pass_calls_the_callback_for_unseen_entries_and_releases_its_storage(
    e: &mut Engine,
    this: u32,
    bodies: u32,
    count: i32,
    info: u32,
    callback: u32,
    mode: u32,
) {
    e.with_stack(0x3220, |e, frame| {
        let base = frame.addr();
        let map = base + 0x3c;
        let list = base + 0x24;
        let output = base + 0x180;
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, u32::MAX);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.call(MAP_RESERVE, &args![map, allocator, count as u32]);
        let bias_bits = x87_quiet_bits(e.mem.u32(OUTPUT_INITIAL_FLOAT));
        e.mem.set_u32(base + 0x31b0, bias_bits);
        e.mem.set_u32(output + 4, 0);
        e.mem.set_u32(base + 0x31d0, 0);
        e.mem.set_u32(base + 0x31d4, 0);
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 4, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        'bodies: for index in 0..count.max(0) as u32 {
            let body = e.mem.u32(bodies + 4 * index);
            let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
            let allocator = e.mem.u32(router + 0x10);
            e.call(MAP_INSERT, &args![map, allocator, body + 0x10, 0u32]);
            e.call(GET_COLLISION_ENTRIES_SORTED, &args![body + 0x10, list]);
            let mut position = 0u32;
            while (position as i32) < e.mem.i32(list + 4) {
                let slot = e.mem.u32(list) + position * 8;
                position += 1;
                let key = e.mem.u32(slot + 4);
                let found = e.call(MAP_FIND_KEY, &args![map, key]).i32();
                if found <= e.mem.i32(map + 8) {
                    continue;
                }
                let entry = e.mem.u32(slot);
                let first = e.mem.u32(entry + 0x10);
                let owner = first.wrapping_add(i32::from(e.mem.i8(first + 0x10)) as u32);
                let second = e.mem.u32(entry + 0x14);
                let value = if e.mem.u8(owner + 0xe8) == 5 {
                    let other = second.wrapping_add(i32::from(e.mem.i8(second + 0x10)) as u32);
                    e.mem.u32(other + 0xcc)
                } else {
                    e.mem.u32(owner + 0xcc)
                };
                e.mem.set_u32(output + 4, value);
                let pass = AgentPass {
                    callback,
                    this,
                    entry,
                    info,
                    output,
                };
                e.call(INVALIDATE_TIM_IN_AGENT, &args![entry, info]);
                // 00cf95a5: MOV ECX,[ESP+0x28] (saved at 00cf9495); 00cf95b6: CALL [EBP+0x14].
                e.call(callback, &args![this, entry, info, output]);
                if mode == 1 && e.mem.u32(output) != output + 0x10 {
                    sweep_time_of_impact(e, pass, body, base);
                }
                if e.global::<u32>(ABORT_FLAG) == 1 {
                    break 'bodies;
                }
            }
        }
        // The entry array and the map are released on every path.
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.mem.set_u32(list + 4, 0);
        let capacity = e.mem.u32(list + 8);
        if (capacity as i32) >= 0 {
            let size = (capacity & 0x3fff_ffff).wrapping_mul(8);
            let block = e.mem.u32(list);
            e.vcall(allocator, 0x10, &args![block, size]);
        }
        e.mem.set_u32(list, 0);
        e.mem.set_u32(list + 8, 0x8000_0000);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.call(MAP_CLEAR_AND_DEALLOCATE, &args![map, allocator]);
        e.call(MAP_DESTRUCTOR, &args![map]);
    });
}

// Typed from 00cfa080
pub fn hkp_simulation_collide_internal(e: &mut Engine, this: Ptr, step_info: Ptr) {
    let base = this.addr();
    let step = step_info.addr();
    profile_record(e, PROFILE_COLLIDE);
    let world = e.mem.u32(base + 0xc);
    store_step_info(e, world + 0x1d0, read_step_info(e, step));
    let collision_input = e.mem.u32(e.mem.u32(base + 0xc) + 0x78);
    store_step_info(e, collision_input + 0x50, read_step_info(e, step));
    let world = e.mem.u32(base + 0xc);
    let scale = crate::native::to_float(
        f64::from(x87_quiet(e.mem.f32(world + 0x300))) * f64::from(x87_quiet(e.mem.f32(step + 8))),
    );
    e.mem.set_f32(world + 0x2ec, scale);
    let count_scale = crate::native::to_float(
        f64::from(e.mem.i32(world + 0x2f4)) * f64::from(x87_quiet(e.mem.f32(step + 0xc))),
    );
    e.mem.set_f32(world + 0x2f0, count_scale);
    let world = e.mem.u32(base + 0xc);
    e.mem
        .set_u32(world + 0x94, e.mem.u32(world + 0x94).wrapping_add(1));
    let world = e.mem.u32(base + 0xc);
    let islands = world + 0x28;
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(islands + 4) {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * index);
        let world = e.mem.u32(base + 0xc);
        let (entities, count) = (e.mem.u32(island + 0x48), e.mem.u32(island + 0x4c));
        e.call(
            COLLIDE_ENTITIES_BROAD_PHASE_DISCRETE,
            &args![entities, count, world],
        );
        if e.global::<u32>(ABORT_FLAG) == 1 {
            // The world is being torn down: unlock and end the record.
            let world = e.mem.u32(base + 0xc);
            release_world_lock(e, world);
            profile_record(e, PROFILE_END);
            return;
        }
        index += 1;
    }
    let world = e.mem.u32(base + 0xc);
    release_world_lock(e, world);
    let world = e.mem.u32(base + 0xc);
    e.mem
        .set_u32(world + 0x94, e.mem.u32(world + 0x94).wrapping_add(1));
    let world = e.mem.u32(base + 0xc);
    let islands = world + 0x28;
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(islands + 4) {
        let island = e.mem.u32(e.mem.u32(islands) + 4 * index);
        let collision_input = e.mem.u32(e.mem.u32(base + 0xc) + 0x78);
        profile_record(e, PROFILE_NARROW_PHASE);
        let agent_pool = e.mem.u32(collision_input) + 0x1c60;
        e.mem.set_u32(collision_input + 0x60, agent_pool);
        e.mem.set_u32(collision_input + 0x14, 0);
        e.call(
            PROCESS_TRACK,
            &args![island, island + 0x58, collision_input],
        );
        profile_record(e, PROFILE_END);
        if e.global::<u32>(ABORT_FLAG) == 1 {
            break;
        }
        let world = e.mem.u32(base + 0xc);
        if e.mem.u32(world + 0x198) != 0 {
            profile_record(e, PROFILE_ISLAND_POST_COLLIDE);
            let world = e.mem.u32(base + 0xc);
            typed_call!(
                FAMILY,
                0x00d0_1650,
                crate::havok::callbacks::fire_island_post_collide_callback(
                    e,
                    Ptr::new(world),
                    island,
                    step
                )
            );
            profile_record(e, PROFILE_END);
        }
        index += 1;
    }
    let world = e.mem.u32(base + 0xc);
    release_world_lock(e, world);
    profile_record(e, PROFILE_END);
}

impl AgentPass {
    /// `hkAgentNnMachine_InvalidateTimInAgent(entry, info)`, then `callback(entry, info, output)`
    /// with `ECX` the routine's saved register word.
    fn collide(self, e: &mut Engine) {
        e.call(INVALIDATE_TIM_IN_AGENT, &args![self.entry, self.info]);
        // 00cf9989 / 00cf9aba / 00cf9b53 / 00cf9b96: MOV ECX,[the slot of 00cf9495] before the
        // callback (00cf998f, 00cf9acb, 00cf9b59, 00cf9ba7).
        e.call(
            self.callback,
            &args![self.this, self.entry, self.info, self.output],
        );
    }
}
