use crate::havok::solver_tasks_ops::hkpcpuintegratejob::profile_record;
use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLEANUP_DIRTY_ISLANDS: u32 = 0x00cb_55d0;
const INTEGRATE_FRAME: u32 = 0xb0;
const PROFILE_ACTIONS: u32 = 0x010c_c5b0;
const PROFILE_INTEGRATE_INIT: u32 = 0x010c_c5bc;
const PROFILE_INTEGRATE_INTERNAL: u32 = 0x010c_c5c4;
const PROFILE_INTEGRATE_ISLANDS: u32 = 0x010c_c5a4;
const PROFILE_ISLAND_POST_INTEGRATE: u32 = 0x010c_c58c;
const PROFILE_SINGLE_OBJECT: u32 = 0x010c_c55c;
const PROFILE_STAGE_END: u32 = 0x0107_6f38;
const PROFILE_WORLD_POST_INTEGRATE: u32 = 0x010c_c574;
const SOLVER_SETUP_SOLVE: u32 = 0x00d8_8b50;
fn add_to_word(e: &mut Engine, address: u32, delta: i32) {
    let value = e.mem.u32(address).wrapping_add(delta as u32);
    e.mem.set_u32(address, value);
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
fn mul(a: Vec4, b: Vec4) -> Vec4 {
    zip_with(a, b, |x, y| x * y)
}
fn splat(value: f32) -> Vec4 {
    [value; 4]
}
fn load_vec(e: &Engine, addr: u32) -> Vec4 {
    std::array::from_fn(|lane| {
        e.mem
            .f32(addr + 4 * u32::try_from(lane).expect("index fits in a game word"))
    })
}
type Vec4 = [f32; 4];
fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
    for (lane, value) in v.into_iter().enumerate() {
        e.mem.set_f32(
            addr + 4 * u32::try_from(lane).expect("index fits in a game word"),
            value,
        );
    }
}
const PROFILE_END: u32 = 0x010c_41f8;
fn zip_with(a: Vec4, b: Vec4, f: impl Fn(f32, f32) -> f32) -> Vec4 {
    std::array::from_fn(|lane| f(a[lane], b[lane]))
}
const PROFILE_ADD_AGENTS: u32 = 0x010c_c5d8;
const PROFILE_BROAD_PHASE: u32 = 0x010c_c624;
const PROFILE_CALC_AABBS: u32 = 0x010c_c60c;
const PROFILE_INIT_MEMORY: u32 = 0x010c_c618;
const PROFILE_REMOVE_AGENTS: u32 = 0x010c_c5e4;
const PROFILE_REMOVE_DUPLICATES: u32 = 0x010c_c5f0;
const PROFILE_SWEEP: u32 = 0x010c_c5fc;
fn release_local_pair_array(e: &mut Engine, array: u32) {
    let saved = e.mem.u32(array + 0xc);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    router_stack_restore(e, saved);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(8)],
        );
    }
}
fn router_stack_restore(e: &mut Engine, top: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}
fn router_stack_take(e: &mut Engine, bytes: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    e.mem.set_u32(
        router,
        (bytes.wrapping_add(0x7f) & 0xffff_ff80).wrapping_add(top),
    );
    top
}
// Typed from 00cf8da0
pub fn hkp_simulation_integrate_internal(e: &mut Engine, this: Ptr, step_info: Ptr) -> u32 {
    let base = this.addr();
    let step = step_info.addr();
    let world_of = |e: &Engine| e.mem.u32(base + 0xc);
    profile_start_record(e, PROFILE_INTEGRATE_INTERNAL, PROFILE_INTEGRATE_INIT);
    let world = world_of(e);
    for word in 0..4u32 {
        let value = e.mem.u32(step + 4 * word);
        e.mem.set_u32(world + 0x1d0 + 4 * word, value);
    }
    let world = world_of(e);
    let solver_info = world + 0x1e0;
    let scaled = rounded(x87_load32(e.mem.u32(world + 0x300)) * x87_m32(e.mem.u32(step + 8)));
    e.mem.set_u32(solver_info + 0x10c, store_float(scaled));
    let ticks = rounded(f64::from(e.mem.i32(solver_info + 0x114)) * x87_m32(e.mem.u32(step + 0xc)));
    e.mem.set_u32(solver_info + 0x110, store_float(ticks));
    let factor = f32::from_bits(e.mem.u32(solver_info + 0x10c));
    let gravity = load_vec(e, world_of(e) + 0x10);
    store_vec(e, solver_info + 0x10, mul(splat(factor), gravity));
    let delta = f32::from_bits(x87_quiet_bits(e.mem.u32(step + 8)));
    let gravity = load_vec(e, world_of(e) + 0x10);
    store_vec(e, solver_info + 0x20, mul(splat(delta), gravity));
    typed_call!(
        FAMILY,
        0x00d8_92d0,
        crate::havok::registry::hk_solve_upload(e)
    );
    e.call(CLEANUP_DIRTY_ISLANDS, &args![world_of(e)]);
    // The exe's frame from its lowest local: the three saved registers and `SUB ESP,0xa4`
    // (00cf8dab..00cf8db3), 0xb0 bytes. The query at +0x30 (`LEA EAX,[ESP+0x44]` under five
    // pushes, 00cf913a) is an `hkpConstraintQueryIn` of 0x80 bytes, whose words +0x6c..+0x77
    // the solver writes for each constraint (00d88f94..00d88fa9, 00d89114..00d89128).
    e.with_stack(INTEGRATE_FRAME, |e, frame| {
        let usage = frame.addr() + 0x18;
        let query = frame.addr() + 0x30;
        typed_call!(FAMILY,0x00c9_2b50, crate::havok::hkpworld_e::mem_usage_for_integration(e, Ptr::new(world_of(e)), usage));
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let guard = e.mem.u32(router + 0x18);
        let needed = e.mem.u32(usage);
        let enough = (e.vcall(guard, 0x20, &args![needed]).u32()).to_le_bytes()[0] != 0;
        if !enough {
            let watchdog = typed_call!(FAMILY,0x00c9_3570, crate::havok::hkpworld_a::memory_watch_dog(e, Ptr::new(world_of(e)))).addr();
            if watchdog == 0 {
                e.mem.set_u32(base + 0x28, 1);
                return 1;
            }
            release_world_lock(e, world_of(e));
            typed_call!(FAMILY,0x00d0_1bc0, crate::havok::object_ops::hkpworldmemoryutil::hkp_world_memory_util_check_memory_for_integration(e, Ptr::new(world_of(e))));
            add_to_word(e, world_of(e) + 0x94, 1);
        }
        add_to_word(e, world_of(e) + 0x94, 1);
        add_to_word(e, world_of(e) + 0x98, -1);
        profile_record(e, PROFILE_ACTIONS);
        typed_call!(FAMILY,0x00cf_8b00, crate::havok::dispatch_ops::hkpsimulation::island_entities_are_each_asked_with_the_world_step_info(e, this));
        add_to_word(e, world_of(e) + 0x98, 1);
        release_world_lock(e, world_of(e));
        add_to_word(e, world_of(e) + 0x94, 1);
        let world = world_of(e);
        let counter = e.mem.u8(world + 0x307).wrapping_add(1);
        e.mem.set_u8(world + 0x307, counter);
        if counter.wrapping_sub(4) & 7 == 0 {
            let toggled = e.mem.u8(world + 0x305) ^ 1;
            e.mem.set_u8(world + 0x305, toggled);
        }
        if counter & 7 == 0 {
            let toggled = e.mem.u8(world + 0x305) ^ 2;
            e.mem.set_u8(world + 0x305, toggled);
        }
        if counter & 0xf == 0 {
            let flipped = 1u8.wrapping_sub(e.mem.u8(world + 0x306));
            e.mem.set_u8(world + 0x307, 0);
            e.mem.set_u8(world + 0x306, flipped);
        }
        let world = world_of(e);
        let word = e.mem.u32(world + 0x1b8);
        typed_call!(FAMILY,0x00cf_a6e0, crate::havok::link_ops::hkpsimulation::hkp_constraint_query_in_set(e, Ptr::new(query), Ptr::<()>::new(world + 0x1e0), step_info, word));
        profile_record(e, PROFILE_INTEGRATE_ISLANDS);
        let islands = world_of(e) + 0x28;
        let mut index = e.mem.i32(islands + 4).wrapping_sub(1);
        while index >= 0 {
            let data = e.mem.u32(islands);
            let info = world_of(e) + 0x1d0;
            let island = e.mem.u32(data.wrapping_add((index as u32).wrapping_mul(4)));
            let entities = e.mem.u32(island + 0x48);
            let count = e.mem.u32(island + 0x4c);
            let result = if e.mem.u32(island + 0xc) == 0 {
                profile_record(e, PROFILE_SINGLE_OBJECT);
                let result = typed_call!(FAMILY,0x00d2_8a30, crate::havok::motion::apply_forces_and_step(e, Ptr::new(info + 0x10), Ptr::new(info), Ptr::new(info + 0x30), Ptr::new(entities), count as i32, 0xe0u32));
                let island_world = e.mem.u32(island + 0x18);
                let collision_input = e.mem.u32(island_world + 0x78);
                let entities = e.mem.u32(island + 0x48);
                let count = e.mem.u32(island + 0x4c);
                typed_call!(FAMILY,0x00d1_a330, crate::havok::group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(e, Ptr::new(collision_input), Ptr::new(entities), count as i32));
                profile_record(e, PROFILE_END);
                result
            } else {
                e.call(
                    SOLVER_SETUP_SOLVE,
                    &args![
                        info,
                        info + 0x10,
                        query,
                        island,
                        0u32,
                        0u32,
                        entities,
                        count
                    ],
                )
                .i32()
            };
            if result > 5 && e.mem.u8(island + 0x26) & 0xc != 0 {
                let island_world = e.mem.u32(island + 0x18);
                if e.mem.u8(island_world + 0xd5) != 0 {
                    typed_call!(FAMILY,0x00cb_5420, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_mark_island_inactive(e, Ptr::new(island_world), Ptr::new(island)));
                }
            }
            if e.mem.u32(world_of(e) + 0x18c) != 0 {
                profile_record(e, PROFILE_ISLAND_POST_INTEGRATE);
                typed_call!(FAMILY,0x00d0_15a0, crate::havok::callbacks::fire_island_post_integrate(e, Ptr::new(world_of(e)), island, step));
            }
            index = index.wrapping_sub(1);
        }
        release_world_lock(e, world_of(e));
        if e.mem.u32(world_of(e) + 0x174) != 0 {
            profile_record(e, PROFILE_WORLD_POST_INTEGRATE);
            typed_call!(FAMILY,0x00d0_1440, crate::havok::callbacks::fire_post_integrate(e, Ptr::new(world_of(e)), step));
            profile_record(e, PROFILE_END);
        }
        profile_record(e, PROFILE_STAGE_END);
        0
    })
}

// Typed from 00cf9c60
pub fn hkp_simulation_collide_entities_broad_phase_discrete(
    e: &mut Engine,
    entities: u32,
    count: i32,
    world: u32,
) {
    profile_start_record(e, PROFILE_BROAD_PHASE, PROFILE_INIT_MEMORY);
    e.with_stack(0x24, |e, frame| {
        let removed = frame.addr();
        let added = removed + 0x10;
        let entity_slot = removed + 0x20;
        for array in [added, removed] {
            let capacity = e.mem.u32(world + 0x33c);
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, 0x8000_0000);
            let top = router_stack_take(e, capacity.wrapping_mul(8));
            e.mem.set_u32(array + 8, capacity | 0x8000_0000);
            e.mem.set_u32(array, top);
            e.mem.set_u32(array + 0xc, top);
        }
        let aabbs = router_stack_take(e, (count as u32).wrapping_shl(5));
        let handles = router_stack_take(e, (count as u32).wrapping_mul(4));
        profile_record(e, PROFILE_CALC_AABBS);
        let mut remaining = count.wrapping_sub(1);
        let mut index = 0u32;
        while remaining >= 0 {
            let entity = e.mem.u32(entities.wrapping_add(index.wrapping_mul(4)));
            e.mem.set_u32(entity_slot, entity);
            e.mem.set_u32(
                handles.wrapping_add(index.wrapping_mul(4)),
                entity.wrapping_add(0x24),
            );
            let aabb = entity.wrapping_add(0x30);
            if e.mem.u32(aabb) > e.mem.u32(aabb.wrapping_add(0x10)) {
                let collision_input = e.mem.u32(world + 0x78);
                typed_call!(FAMILY,0x00d1_a330, crate::havok::group_ops::hkpentityaabbutil::hkp_entity_aabb_util_entity_batch_recalc_aabb(e, Ptr::new(collision_input), Ptr::new(entity_slot), 1u32 as i32));
            }
            let cursor = aabbs.wrapping_add(index.wrapping_mul(0x20));
            for word in 0..8u32 {
                let value = e.mem.u32(aabb.wrapping_add(4 * word));
                e.mem.set_u32(cursor.wrapping_add(4 * word), value);
            }
            index = index.wrapping_add(1);
            remaining = remaining.wrapping_sub(1);
        }
        profile_record(e, PROFILE_SWEEP);
        let broad_phase = e.mem.u32(world + 0x58);
        e.vcall(
            broad_phase,
            0x2c,
            &args![handles, aabbs, count, added, removed],
        );
        router_stack_restore(e, handles);
        router_stack_restore(e, aabbs);
        let total = e.mem.i32(added + 4).wrapping_add(e.mem.i32(removed + 4));
        if total > 0 {
            profile_record(e, PROFILE_REMOVE_DUPLICATES);
            typed_call!(FAMILY,0x00cf_7130, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_duplicates(e, Ptr::new(added), Ptr::new(removed)));
            profile_record(e, PROFILE_REMOVE_AGENTS);
            let dispatcher = e.mem.u32(world + 0x64);
            let (pairs, size) = (e.mem.u32(removed), e.mem.u32(removed + 4));
            typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(pairs), size as i32));
            let new_pairs = e.mem.u32(added + 4);
            let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
            let guard = e.mem.u32(router + 0x10);
            let available = (e
                .vcall(guard, 0x24, &args![new_pairs.wrapping_mul(0x280)])
                .u32()).to_le_bytes()[0]
                != 0;
            if available {
                profile_record(e, PROFILE_ADD_AGENTS);
                let filter = e.mem.u32(world + 0x7c);
                let filter = if filter == 0 { 0 } else { filter + 8 };
                let dispatcher = e.mem.u32(world + 0x64);
                let (pairs, size) = (e.mem.u32(added), e.mem.u32(added + 4));
                typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(pairs), size as i32, Ptr::new(filter)));
            } else {
                typed_call!(FAMILY,0x00d8_8040, crate::havok::sdk::hkmemoryexceptiontestingutil::hk_set_out_of_memory_state(e, 1u32));
            }
        }
        profile_record(e, PROFILE_STAGE_END);
        release_local_pair_array(e, removed);
        e.mem.set_u32(removed + 8, 0x8000_0000);
        e.mem.set_u32(removed, 0);
        release_local_pair_array(e, added);
    });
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
