use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const POST_COLLIDE_STATE_TABLE: u32 = 0x0126_9210;
const SIM_IN_STEP: u32 = 0x68;
const SIM_WORLD: u32 = 0x0c;
fn add_to_word(e: &mut Engine, addr: u32, amount: i32) {
    let value = e.mem.u32(addr).wrapping_add(amount as u32);
    e.mem.set_u32(addr, value);
}
fn leave_world_scope(e: &mut Engine, world: u32) {
    add_to_word(e, world + 0x94, -1);
    if e.mem.u32(world + 0x94) != 0 || e.mem.u8(world + 0x9c) != 0 {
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
fn step_info(start: u32, end: u32) -> [u32; 4] {
    let (start, end) = (
        crate::havok::quiet_bits(start),
        crate::havok::quiet_bits(end),
    );
    let delta = crate::native::to_float(load_float(end) - load_float(start));
    let inverse = if delta == 0.0 {
        0.0
    } else {
        crate::native::to_float(1.0 / f64::from(delta))
    };
    [start, end, delta.to_bits(), inverse.to_bits()]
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
const SIM_ADD_PAIRS: u32 = 0x6c;
const SIM_JOB_QUEUE: u32 = 0xc0;
const SIM_REMOVE_PAIRS: u32 = 0x90;
const STOP_FLAG: u32 = 0x0126_9200;
fn finish_pairs(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    profile_start_record(e, 0x010c_cd40, 0x010c_cd30);
    typed_call!(FAMILY,0x00cf_7130, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_duplicates(e, Ptr::new(me + SIM_ADD_PAIRS), Ptr::new(me + SIM_REMOVE_PAIRS)));
    profile_record(e, 0x010c_cd24);
    typed_call!(
        FAMILY,
        0x00d0_2250,
        crate::havok::dispatch_ops::hkpmultithreadedsimulation::sort_pair_list(
            e,
            me + SIM_ADD_PAIRS
        )
    );
    typed_call!(
        FAMILY,
        0x00d0_2250,
        crate::havok::dispatch_ops::hkpmultithreadedsimulation::sort_pair_list(
            e,
            me + SIM_REMOVE_PAIRS
        )
    );
    profile_record(e, 0x010c_cd18);
    e.with_stack(0x30a0, |e, out| {
        let out = out.addr();
        let buffer = out + 0x10;
        let threshold = crate::havok::quiet_bits(e.mem.u32(MAX_TIME_FLOAT));
        e.mem.set_u32(out + 0x3030, threshold);
        e.mem.set_u32(out + 0x3050, 0);
        e.mem.set_u32(out + 0x3054, 0);
        e.mem.set_u32(out + 4, 0);
        let mut index = 0u32;
        if e.mem.i32(me + SIM_ADD_PAIRS + 4) > 0 {
            loop {
                let pair = e.mem.u32(me + SIM_ADD_PAIRS) + index * 8;
                let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + 4));
                let collidable_b = second.wrapping_add(signed_byte(e, second + 5));
                let collidable_a = first.wrapping_add(signed_byte(e, first + 5));
                let object_b = collidable_b.wrapping_add(signed_byte(e, collidable_b + 0x10));
                let object_a = collidable_a.wrapping_add(signed_byte(e, collidable_a + 0x10));
                let island_b = e.mem.u32(object_b + 0xcc);
                let mut island_a = e.mem.u32(object_a + 0xcc);
                if island_a != island_b {
                    let world = e.mem.u32(me + SIM_WORLD);
                    typed_call!(FAMILY,0x00cb_4c60, crate::havok::link_ops::hkpworldoperationutil::hkp_world_operation_util_internal_merge_two_islands(e, Ptr::new(world), Ptr::new(island_a), Ptr::new(island_b)));
                    island_a = e.mem.u32(object_a + 0xcc);
                }
                e.mem.set_u32(out + 4, island_a);
                let world = e.mem.u32(me + SIM_WORLD);
                let holder = e.mem.u32(world + 0x78);
                let dispatcher = e.mem.u32(holder);
                let agent_type = e.mem.u8(signed_byte(e, collidable_b + 0x1a)
                    .wrapping_add(dispatcher)
                    .wrapping_add(signed_byte(e, collidable_a + 0x1a).wrapping_mul(10))
                    .wrapping_add(0x1bb0));
                if agent_type != 0 {
                    let creation = signed_byte_of(agent_type)
                        .wrapping_shl(6)
                        .wrapping_add(dispatcher)
                        .wrapping_add(0x1c30);
                    let creation = e.mem.u32(creation);
                    e.mem.set_u32(holder + 0x14, creation);
                    let agent = typed_call!(FAMILY,0x00cc_0f40, crate::havok::scene_ops::hkpworldagentutil::hkp_world_agent_util_add_agent(e, Ptr::new(collidable_a), Ptr::new(collidable_b), Ptr::new(holder)));
                    if agent != 0 {
                        run_new_agent(e, this, out, buffer, agent);
                    }
                }
                if e.global::<u32>(STOP_FLAG) == 1 {
                    break;
                }
                index += 1;
                if index as i32 >= e.mem.i32(me + SIM_ADD_PAIRS + 4) {
                    break;
                }
            }
        }
        e.mem.set_u32(me + SIM_ADD_PAIRS + 4, 0);
    });
    profile_record(e, 0x010c_cd0c);
    let mut index = 0u32;
    while (index as i32) < e.mem.i32(me + SIM_REMOVE_PAIRS + 4) {
        let pair = e.mem.u32(me + SIM_REMOVE_PAIRS) + index * 8;
        let (first, second) = (e.mem.u32(pair), e.mem.u32(pair + 4));
        let collidable_a = first.wrapping_add(signed_byte(e, first + 5));
        let collidable_b = second.wrapping_add(signed_byte(e, second + 5));
        let agent = typed_call!(
            FAMILY,
            0x00cf_dd70,
            crate::havok::group_ops::hkpagentnnmachine::hk_agent_nn_machine_find_agent(
                e,
                Ptr::new(collidable_a),
                Ptr::new(collidable_b)
            )
        )
        .addr();
        if agent != 0 {
            typed_call!(FAMILY,0x00cc_1160, crate::havok::dispatch_ops::hkpworldagentutil::hkp_world_agent_util_remove_agent_and_its_toi_events(e, Ptr::new(agent)));
        }
        index += 1;
    }
    e.mem.set_u32(me + SIM_REMOVE_PAIRS + 4, 0);
    profile_record(e, 0x0107_6f38);
}
const MAX_TIME_FLOAT: u32 = 0x0104_da48;
fn run_new_agent(e: &mut Engine, this: Ptr, out: u32, buffer: u32, agent: u32) {
    let me = this.addr();
    let world = e.mem.u32(me + SIM_WORLD);
    let holder = e.mem.u32(world + 0x78);
    let first = e.mem.u32(agent + 0x10);
    let quality = signed_byte(e, agent + 0xc);
    let second = e.mem.u32(agent + 0x14);
    let dispatcher = e.mem.u32(holder);
    let block = quality
        .wrapping_shl(6)
        .wrapping_add(dispatcher)
        .wrapping_add(0x1c20);
    e.mem.set_u32(holder + 0x60, block);
    let word = e.mem.u32(block + 0x10);
    e.mem.set_u32(holder + 0x14, word);
    let threshold = crate::havok::quiet_bits(e.mem.u32(MAX_TIME_FLOAT));
    e.mem.set_u32(out + 0x3030, threshold);
    e.mem.set_u32(out, buffer);
    e.mem.set_u32(out + 0x3080, 0);
    let manager = e.mem.u32(agent + 8);
    typed_call!(FAMILY,0x00cf_edd0, crate::havok::agents::process_agent(e, Ptr::new(agent), Ptr::new(holder), Ptr::new(out)); words agent,holder,out,manager);
    if e.mem.u32(out) != buffer {
        let manager = e.mem.u32(agent + 8);
        e.vcall(manager, 0x18, &args![first, second, holder, out]);
    }
    let time = f64::from(f32::from_bits(crate::havok::quiet_bits(
        e.mem.u32(out + 0x3030),
    )));
    if time != e.mem.f64(MAX_TIME_DOUBLE) {
        typed_call!(FAMILY,0x00d0_2e70, crate::havok::scene_ops::hkpmultithreadedsimulation::add_toi_event_with_critical_section_lock(e, this, out, agent, me + 0x100));
    }
}
fn signed_byte(e: &Engine, addr: u32) -> u32 {
    i32::from(e.mem.i8(addr)) as u32
}
fn signed_byte_of(byte: u8) -> u32 {
    i32::from(byte as i8) as u32
}
const MAX_TIME_DOUBLE: u32 = 0x0104_e138;
const PROFILE_END: u32 = 0x010c_41f8;
// Typed from 00d022b0
pub fn step_begin_st(e: &mut Engine, this: Ptr, queue: u32, delta_time: u32) -> u32 {
    let me = this.addr();
    profile_start_record(e, 0x010c_cbb0, 0x010c_c5bc);
    e.mem.set_u8(me + SIM_IN_STEP, 1);
    let world = e.mem.u32(me + SIM_WORLD);
    add_to_word(e, world + 0x94, 1);
    let step = crate::havok::quiet_bits(delta_time);
    e.mem.set_u32(me + 0x1c, step);
    let start = e.mem.u32(me + 0x18);
    let end =
        crate::native::to_float(f64::from(f32::from_bits(step)) + load_float(start)).to_bits();
    let info = step_info(start, end);
    e.with_stack(0x20, |e, frame| {
        let frame = frame.addr();
        let (info_at, usage_at) = (frame, frame + 0x10);
        let world = e.mem.u32(me + SIM_WORLD);
        for (lane, bits) in info.into_iter().enumerate() {
            e.mem.set_u32(world + 0x1d0 + 4 * u32::try_from(lane).expect("index fits in a game word"), bits);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let integrator = e.mem.u32(world + 0x78);
        for (lane, bits) in info.into_iter().enumerate() {
            e.mem.set_u32(integrator + 0x50 + 4 * u32::try_from(lane).expect("index fits in a game word"), bits);
        }
        for (lane, bits) in info.into_iter().enumerate() {
            e.mem.set_u32(info_at + 4 * u32::try_from(lane).expect("index fits in a game word"), bits);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let owner = e.mem.u32(world + 0x4c);
        e.vcall(owner, 0x14, &args![world, info_at]);
        let world = e.mem.u32(me + SIM_WORLD);
        typed_call!(FAMILY,0x00cb_55d0, crate::havok::island_state_ops::hkpworldoperationutil::hkp_world_operation_util_cleanup_dirty_islands(e, Ptr::new(world)));
        let world = e.mem.u32(me + SIM_WORLD);
        typed_call!(FAMILY,0x00c9_2b50, crate::havok::hkpworld_e::mem_usage_for_integration(e, Ptr::new(world), usage_at));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let guard = e.mem.u32(router + 0x18);
        let usage = e.mem.u32(usage_at);
        let enough = (e.vcall(guard, 0x20, &args![usage]).u32()).to_le_bytes()[0] != 0;
        if !enough {
            let world = e.mem.u32(me + SIM_WORLD);
            let watchdog = typed_call!(FAMILY,0x00c9_3570, crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(world))).addr();
            if watchdog == 0 {
                let world = e.mem.u32(me + SIM_WORLD);
                if e.mem.u8(world + 0x54) != 0 {
                    panic!(
                        "INT3 at 00d026c3 (no memory watchdog and the world byte at +0x54 is set)"
                    );
                }
                e.mem.set_u32(me + 0x28, 1);
                return 1;
            }
            let world = e.mem.u32(me + SIM_WORLD);
            leave_world_scope(e, world);
            let world = e.mem.u32(me + SIM_WORLD);
            typed_call!(FAMILY,0x00d0_1bc0, crate::havok::object_ops::hkpworldmemoryutil::hkp_world_memory_util_check_memory_for_integration(e, Ptr::new(world)));
            let world = e.mem.u32(me + SIM_WORLD);
            add_to_word(e, world + 0x94, 1);
        }
        typed_call!(FAMILY,0x00d8_92d0, crate::havok::registry::hk_solve_upload(e));
        let world = e.mem.u32(me + SIM_WORLD);
        for (lane, bits) in info.into_iter().enumerate() {
            e.mem.set_u32(world + 0x1d0 + 4 * u32::try_from(lane).expect("index fits in a game word"), bits);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let scale = crate::native::to_float(load_float(e.mem.u32(world + 0x300)) * load_float(info[2]));
        e.mem.set_f32(world + 0x2ec, scale);
        let ticks = f64::from(e.mem.i32(world + 0x2f4));
        e.mem
            .set_f32(world + 0x2f0, crate::native::to_float(ticks * load_float(info[3])));
        let from_scale = e.mem.f32(world + 0x2ec);
        let gravity = load_vec(e, world + 0x10);
        store_vec(
            e,
            world + 0x1f0,
            std::array::from_fn(|lane| from_scale * gravity[lane]),
        );
        let delta = f32::from_bits(crate::havok::quiet_bits(info[2]));
        let gravity = load_vec(e, world + 0x10);
        store_vec(
            e,
            world + 0x200,
            std::array::from_fn(|lane| delta * gravity[lane]),
        );
        let world = e.mem.u32(me + SIM_WORLD);
        let query = e.mem.u32(world + 0x1b8);
        e.mem.set_u32(query, 0);
        let world = e.mem.u32(me + SIM_WORLD);
        let state = e.mem.u32(world + 0x74);
        e.mem.set_u32(state + 0x114, world + 0x1d0);
        let integrator = e.mem.u32(world + 0x78);
        typed_call!(FAMILY,0x00cf_a7d0, crate::havok::sdk::support_91_copies_the_listed_fields_and_nothing_else::copies_the_listed_fields_and_nothing_else(e, Ptr::new(state + 0x90), Ptr::new(integrator)));
        let query = e.mem.u32(world + 0x1b8);
        typed_call!(FAMILY,0x00cf_a6e0, crate::havok::link_ops::hkpsimulation::hkp_constraint_query_in_set(e, Ptr::new(state + 0x10), Ptr::new(world + 0x1e0), Ptr::new(world + 0x1d0), query));
        e.mem.set_u32(state + 0x110, me);
        let world = e.mem.u32(me + SIM_WORLD);
        let integrator = e.mem.u32(world + 0x78);
        let time = crate::havok::quiet_bits(e.mem.u32(integrator + 8));
        e.mem.set_u32(state + 0x11c, POST_COLLIDE_STATE_TABLE);
        e.mem.set_u32(state + 0x118, time);
        let world = e.mem.u32(me + SIM_WORLD);
        e.mem.set_u32(state, world);
        let world = e.mem.u32(me + SIM_WORLD);
        let count = e.mem.i32(world + 0x2c);
        if count > 0 {
            if e.mem.u8(world + 0xb0) != 0 {
                profile_record(e, 0x010c_c5b0);
                let world = e.mem.u32(me + SIM_WORLD);
                add_to_word(e, world + 0x98, -1);
                typed_call!(FAMILY,0x00cf_8b00, crate::havok::dispatch_ops::hkpsimulation::island_entities_are_each_asked_with_the_world_step_info(e, Ptr::new(me)));
                let world = e.mem.u32(me + SIM_WORLD);
                add_to_word(e, world + 0x98, 1);
            }
            e.with_stack(0x30, |e, job| {
                let job = job.addr();
                let world = e.mem.u32(me + SIM_WORLD);
                e.mem.set_u8(job, 0);
                e.mem.set_u8(job + 1, 0);
                e.mem.set_u8(job + 2, 2);
                e.mem.set_u16(job + 4, 0x30);
                e.mem.set_u16(job + 6, 0xffff);
                e.mem.set_u16(job + 0x10, 0);
                e.mem.set_u32(job + 0x14, 0);
                e.mem.set_u32(job + 0x18, 0);
                e.mem.set_u32(job + 0x20, count as u32);
                let state = e.mem.u32(world + 0x74);
                e.mem.set_u32(job + 0x1c, state);
                typed_call!(FAMILY,0x00d0_4a80, crate::havok::service_ops::hkjobqueue::makes_room_in_the_shared_and_rule_rings(e, Ptr::new(queue), 0u32, count));
                typed_call!(FAMILY,0x00d0_4a80, crate::havok::service_ops::hkjobqueue::makes_room_in_the_shared_and_rule_rings(e, Ptr::new(queue), 1u32, count));
                typed_call!(FAMILY,0x00d0_4b90, crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_ov2(e, Ptr::new(queue), Ptr::new(job), 1u32));
            });
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let counter = e.mem.u8(world + 0x307).wrapping_add(1);
        e.mem.set_u8(world + 0x307, counter);
        if counter.wrapping_sub(4) & 7 == 0 {
            let flags = e.mem.u8(world + 0x305) ^ 1;
            e.mem.set_u8(world + 0x305, flags);
        }
        if counter & 7 == 0 {
            let flags = e.mem.u8(world + 0x305) ^ 2;
            e.mem.set_u8(world + 0x305, flags);
        }
        if counter & 0xf == 0 {
            let flip = 1u8.wrapping_sub(e.mem.u8(world + 0x306));
            e.mem.set_u8(world + 0x307, 0);
            e.mem.set_u8(world + 0x306, flip);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let actions = e.mem.u32(world + 0x2c);
        e.mem.set_u32(me + 0xb8, actions);
        let last = e.mem.u32(world + 0x38);
        e.mem.set_u32(me + 0xbc, last);
        typed_call!(FAMILY,0x00c9_10b0, crate::havok::hkpworld_a::check_determinism(e, Ptr::new(world)));
        profile_record(e, 0x0107_6f38);
        0
    })
}

// Typed from 00d03290
pub fn finish_mt_step(e: &mut Engine, this: Ptr, queue: u32, pool: u32) -> u32 {
    let me = this.addr();
    profile_record(e, 0x010c_c568);
    let world = e.mem.u32(me + SIM_WORLD);
    typed_call!(
        FAMILY,
        0x00c9_1180,
        crate::havok::hkpworld_c::lock_world(e, Ptr::new(world))
    );
    let mut remembered = 0u32;
    if queue != 0 && pool != 0 {
        remembered = typed_call!(
            FAMILY,
            0x00d0_4440,
            crate::havok::scalar::read_job_data(e, Ptr::new(queue))
        );
        typed_call!(
            FAMILY,
            0x00d0_49d0,
            crate::havok::service_ops::hkjobqueue::sets_the_flag_and_wakes_everyone_when_it_is_zero(
                e,
                Ptr::new(queue),
                1u32
            )
        );
        typed_call!(FAMILY,0x00d0_4450, crate::havok::service_ops::hkjobqueue::stores_the_mask_and_wakes_its_queue_when_a_thread_waits(e, Ptr::new(queue), 2u32));
        e.vcall(pool, 0xc, &args![queue, 0xbu32]);
    }
    let world = e.mem.u32(me + SIM_WORLD);
    let start = e.mem.i32(me + 0xb8);
    let count = e.mem.i32(world + 0x2c).wrapping_sub(start);
    if count > 1 {
        let islands = e.mem.u32(world + 0x28);
        typed_call!(FAMILY,0x00dd_7d00, crate::havok::dispatch_ops::hkpworldoperationutil::hk_algorithm_quick_sort_recursive_hkp_simulation_island(e, islands.wrapping_add((start as u32).wrapping_mul(4)), 0i32, count - 1, 0x00d0_2220u32));
    }
    let mut index = e.mem.i32(me + 0xb8);
    while index < e.mem.i32(e.mem.u32(me + SIM_WORLD) + 0x2c) {
        let world = e.mem.u32(me + SIM_WORLD);
        let island = e.mem.u32(e.mem.u32(world + 0x28) + index as u32 * 4);
        e.mem.set_u16(
            island + 0x20,
            u16::from_le_bytes([index.to_le_bytes()[0], index.to_le_bytes()[1]]),
        );
        index += 1;
    }
    let world = e.mem.u32(me + SIM_WORLD);
    typed_call!(
        FAMILY,
        0x00c9_10b0,
        crate::havok::hkpworld_a::check_determinism(e, Ptr::new(world))
    );
    let pairs = e
        .mem
        .i32(me + SIM_REMOVE_PAIRS + 4)
        .wrapping_add(e.mem.i32(me + SIM_ADD_PAIRS + 4));
    if pairs != 0 {
        finish_pairs(e, this);
    }
    e.mem.set_u8(me + SIM_IN_STEP, 0);
    let world = e.mem.u32(me + SIM_WORLD);
    let violations = e.mem.u32(world + 0x1b8);
    let mut reported = e.mem.i32(violations);
    if reported >= 0x80 {
        reported = 0x80;
    }
    for index in 0..reported.max(0) as u32 {
        let world = e.mem.u32(me + SIM_WORLD);
        let violation = e.mem.u32(e.mem.u32(world + 0x1b8) + index * 4 + 4);
        typed_call!(
            FAMILY,
            0x00d0_0aa0,
            crate::havok::callbacks::fire_constraint_violated(e, Ptr::new(world), violation)
        );
    }
    let time = load_float(e.mem.u32(me + 0x1c)) + load_float(e.mem.u32(me + 0x18));
    e.mem.set_f32(me + 0x18, crate::native::to_float(time));
    let world = e.mem.u32(me + SIM_WORLD);
    leave_world_scope(e, world);
    let world = e.mem.u32(me + SIM_WORLD);
    let mut result = 0u32;
    if e.global::<u32>(STOP_FLAG) == 1 {
        result = 2;
        let time = load_float(e.mem.u32(me + 0x18)) - load_float(e.mem.u32(me + 0x1c));
        e.mem.set_f32(me + 0x18, crate::native::to_float(time));
        typed_call!(
            FAMILY,
            0x00c9_1190,
            crate::havok::hkpworld_c::unlock_world(e, Ptr::new(world))
        );
        profile_record(e, PROFILE_END);
    } else {
        if e.mem.u32(world + 0x180) != 0 {
            profile_record(e, 0x010c_c530);
            let start = crate::native::to_float(
                load_float(e.mem.u32(me + 0x18)) - load_float(e.mem.u32(me + 0x1c)),
            )
            .to_bits();
            let info = step_info(start, e.mem.u32(me + 0x18));
            e.with_stack(0x10, |e, info_at| {
                let info_at = info_at.addr();
                for (lane, bits) in info.into_iter().enumerate() {
                    e.mem.set_u32(
                        info_at + 4 * u32::try_from(lane).expect("index fits in a game word"),
                        bits,
                    );
                }
                let world = e.mem.u32(me + SIM_WORLD);
                typed_call!(
                    FAMILY,
                    0x00d0_14f0,
                    crate::havok::callbacks::fire_post_collide_callback(
                        e,
                        Ptr::new(world),
                        info_at
                    )
                );
            });
            profile_record(e, PROFILE_END);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        typed_call!(
            FAMILY,
            0x00c9_10b0,
            crate::havok::hkpworld_a::check_determinism(e, Ptr::new(world))
        );
        profile_record(e, PROFILE_END);
        let world = e.mem.u32(me + SIM_WORLD);
        if e.mem.u8(world + 0xe4) != 0 {
            e.mem.set_u32(me + SIM_JOB_QUEUE, queue);
        }
        typed_call!(
            FAMILY,
            0x00c9_1190,
            crate::havok::hkpworld_c::unlock_world(e, Ptr::new(world))
        );
        e.vcall(me, 0x18, &args![]);
        e.mem.set_u32(me + SIM_JOB_QUEUE, 0);
        if e.global::<u32>(STOP_FLAG) == 1 {
            result = 3;
        }
    }
    if pool != 0 {
        profile_record(e, 0x010c_ccf4);
        typed_call!(
            FAMILY,
            0x00d0_49d0,
            crate::havok::service_ops::hkjobqueue::sets_the_flag_and_wakes_everyone_when_it_is_zero(
                e,
                Ptr::new(queue),
                0u32
            )
        );
        typed_call!(FAMILY,0x00d0_4450, crate::havok::service_ops::hkjobqueue::stores_the_mask_and_wakes_its_queue_when_a_thread_waits(e, Ptr::new(queue), remembered));
        e.vcall(pool, 0x10, &args![]);
        profile_record(e, PROFILE_END);
    }
    e.mem.set_u32(me + 0x28, result);
    if result != 0 {
        let world = e.mem.u32(me + SIM_WORLD);
        if typed_call!(
            FAMILY,
            0x00c9_3570,
            crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(world))
        )
        .addr()
            != 0
        {
            let world = e.mem.u32(me + SIM_WORLD);
            typed_call!(FAMILY,0x00d0_1df0, crate::havok::object_ops::hkpworldmemoryutil::hkp_world_memory_util_try_to_recover_from_memory_errors(e, Ptr::new(world)));
        }
    }
    e.mem.u32(me + 0x28)
}
fn profile_start_record(e: &mut Engine, first: u32, second: u32) {
    let slot: u32 = e.global(PROFILE_SLOT);
    let stream = e.call(TLS_GET_VALUE, &args![slot]).u32();
    let cursor = e.mem.u32(stream + 4);
    if cursor < e.mem.u32(stream + 0xc) {
        e.mem.set_u32(cursor, first);
        e.mem.set_u32(cursor + 0xc, second);
        e.mem.set_u32(cursor + 4, time_stamp_low());
        e.mem.set_u32(stream + 4, cursor + 0x10);
    }
}
fn load_float(bits: u32) -> f64 {
    f64::from(f32::from_bits(crate::havok::quiet_bits(bits)))
}
fn load_vec(e: &Engine, at: u32) -> [f32; 4] {
    [0, 4, 8, 12].map(|i| e.mem.f32(at + i))
}
fn store_vec(e: &mut Engine, at: u32, v: [f32; 4]) {
    for (i, x) in [0, 4, 8, 12].into_iter().zip(v) {
        e.mem.set_f32(at + i, x);
    }
}
