use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const SIM_JOB_QUEUE: u32 = 0xc0;
const SIM_WORLD: u32 = 0x0c;
fn run_post_collide_job(e: &mut Engine, simulation: u32, state: u32, job: u32) {
    let world = e.mem.u32(simulation + SIM_WORLD);
    e.mem.set_u32(state + 0x114, world + 0x1d0);
    e.mem.set_u32(state + 0x94, 0);
    e.mem.set_u32(state + 0xf4, 0);
    let integrator = e.mem.u32(world + 0x78);
    typed_call!(FAMILY,0x00cf_a7d0, crate::havok::sdk::support_91_copies_the_listed_fields_and_nothing_else::copies_the_listed_fields_and_nothing_else(e, Ptr::new(state + 0x90), Ptr::new(integrator)));
    let query = e.mem.u32(world + 0x1b8);
    typed_call!(
        FAMILY,
        0x00cf_a6e0,
        crate::havok::link_ops::hkpsimulation::hkp_constraint_query_in_set(
            e,
            Ptr::new(state + 0x10),
            Ptr::new(world + 0x1e0),
            Ptr::new(world + 0x1d0),
            query
        )
    );
    e.mem.set_u32(state + 0x110, simulation);
    let world = e.mem.u32(simulation + SIM_WORLD);
    let integrator = e.mem.u32(world + 0x78);
    let time = x87_quiet_bits(e.mem.u32(integrator + 8));
    e.mem.set_u32(state + 0x11c, POST_COLLIDE_STATE_TABLE);
    e.mem.set_u32(state + 0x118, time);
    e.mem.set_u32(state, world);
    typed_call!(
        FAMILY,
        0x00d9_31a0,
        crate::havok::scene_ops::hkpcpupostcollidejob::hk_cpu_post_collide_job(
            e,
            Ptr::new(state),
            0u32,
            Ptr::new(job)
        )
    );
    let block = e.mem.u32(state + 0xf4);
    if block != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![block, 0x200u32]);
    }
}
const POST_COLLIDE_STATE_TABLE: u32 = 0x0126_9210;
const DONT_DEALLOCATE_FLAG: u32 = 0x8000_0000;
fn release_block(e: &mut Engine, data: u32, capacity: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const MAP_INSERT: u32 = 0x00cb_1870;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
fn add_to_word(e: &mut Engine, addr: u32, amount: i32) {
    let value = e.mem.u32(addr).wrapping_add(amount as u32);
    e.mem.set_u32(addr, value);
}
fn empty_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity & DONT_DEALLOCATE_FLAG == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, DONT_DEALLOCATE_FLAG);
}
fn island_group(e: &mut Engine, groups: u32, island: u32) -> u32 {
    let size = e.mem.i32(groups + 4);
    for index in 0..size.max(0) as u32 {
        let record = e.mem.u32(groups) + index * 0x18;
        if island == e.mem.u32(record) {
            return record;
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    if e.mem.u32(groups + 4) == e.mem.u32(groups + 8) & CAPACITY_MASK {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(
                e,
                Ptr::new(allocator),
                Ptr::new(groups),
                0x18u32 as i32
            )
        );
    }
    let size = e.mem.u32(groups + 4);
    let record = e.mem.u32(groups).wrapping_add(size.wrapping_mul(0x18));
    if record != 0 {
        for word in 0..6 {
            e.mem.set_u32(record + 4 * word, 0);
        }
    }
    e.mem.set_u32(groups + 4, size.wrapping_add(1));
    let record = e.mem.u32(groups).wrapping_add(size.wrapping_mul(0x18));
    if record != 0 {
        for word in 0..6 {
            e.mem.set_u32(record + 4 * word, 0);
        }
    }
    e.mem.set_u32(record, island);
    record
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
fn signed_byte(e: &Engine, addr: u32) -> u32 {
    i32::from(e.mem.i8(addr)) as u32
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
// Typed from 00d02930
#[allow(clippy::too_many_arguments)] // Registered argument list.
pub fn process_agent_nn_entries_from_multiple_islands(
    e: &mut Engine,
    this: Ptr,
    base: u32,
    total: i32,
    records: u32,
    record_count: i32,
    input: u32,
    use_toi_quality: u32,
) {
    let me = this.addr();
    let queue = e.mem.u32(me + SIM_JOB_QUEUE);
    let world = e.mem.u32(me + SIM_WORLD);
    if queue == 0 || total <= e.mem.i32(world + 0xec) {
        for index in 0..record_count.max(0) as u32 {
            let record = records + index * 0x18;
            let first = e.mem.u32(record + 8);
            let entries = base.wrapping_add(first.wrapping_mul(4));
            let (count, island) = (e.mem.u32(record + 4), e.mem.u32(record));
            typed_call!(FAMILY,0x00d0_c9c0, crate::havok::sdk::hkpcontinuoussimulation::hkp_continuous_simulation_process_agent_nn_entries(e, me, entries, count as i32, input, island, use_toi_quality));
        }
        return;
    }
    let sector_size = e.mem.i32(world + 0xe8);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let rounded = (record_count as u32).wrapping_mul(0x50).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, top.wrapping_add(rounded));
    let mut remembered = 0u32;
    for index in 0..record_count.max(0) as u32 {
        let record = records + index * 0x18;
        let world = e.mem.u32(me + SIM_WORLD);
        if e.mem.u32(record) == e.mem.u32(world + 0x20) {
            remembered = record;
            continue;
        }
        let first = e.mem.u32(record + 8);
        let count = e.mem.i32(record + 4);
        let job = top.wrapping_add(index.wrapping_mul(0x50));
        if job != 0 {
            e.mem.set_u8(job, 0xf);
            e.mem.set_u8(job + 1, 1);
            e.mem.set_u8(job + 2, 1);
            e.mem.set_u16(job + 4, 0x50);
            e.mem.set_u16(job + 6, 0xffff);
            e.mem.set_u32(job + 0x14, 0);
            e.mem.set_u32(job + 0x18, 0);
            for lane in 0..4 {
                let word = e.mem.u32(input + 0x50 + 4 * lane);
                e.mem.set_u32(job + 0x30 + 4 * lane, word);
            }
            e.mem
                .set_u32(job + 0x2c, base.wrapping_add(first.wrapping_mul(4)));
            e.mem.set_u16(job + 0x10, 0);
            e.mem.set_u16(job + 0x24, 0);
            e.mem.set_u32(job + 0x20, 0);
            e.mem.set_u16(
                job + 0x28,
                u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
            );
            e.mem.set_u16(
                job + 0x2a,
                u16::from_le_bytes([sector_size.to_le_bytes()[0], sector_size.to_le_bytes()[1]]),
            );
            e.mem.set_u8(job + 0x40, use_toi_quality.to_le_bytes()[0]);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let world_state = e.mem.u32(world + 0x74);
        e.mem.set_u32(job.wrapping_add(0x1c), world_state);
        if count > 0 {
            let sectors = (count - 1) / sector_size + 1;
            let header = typed_call!(
                FAMILY,
                0x00d9_6530,
                crate::havok::scene_ops::hkpdynamicsjobqueueutils::hkp_agent_sector_header_allocate(
                    e,
                    sectors,
                    sector_size as u32
                )
            )
            .addr();
            e.mem.set_u32(job + 0x20, header);
            e.mem.set_u8(job + 2, 2);
            let island = e.mem.u32(record);
            let flags = e.mem.u16(island + 0x20);
            e.mem.set_u16(job + 0x10, flags);
            let queue = e.mem.u32(me + SIM_JOB_QUEUE);
            typed_call!(
                FAMILY,
                0x00d0_4b90,
                crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_ov2(
                    e,
                    Ptr::new(queue),
                    Ptr::new(job),
                    1u32
                )
            );
            e.mem.set_u32(record + 0x10, job);
        }
    }
    let queue = e.mem.u32(me + SIM_JOB_QUEUE);
    typed_call!(
        FAMILY,
        0x00d0_51b0,
        crate::havok::link_ops::hkjobqueue::hk_job_queue_process_all_jobs(e, Ptr::new(queue))
    );
    e.with_stack(0x150, |e, frame| {
        let post = frame.addr();
        let state = post + 0x30;
        for index in 0..record_count.max(0) as u32 {
            let record = records + index * 0x18;
            let job = e.mem.u32(record + 0x10);
            if job == 0 {
                continue;
            }
            e.mem.set_u8(post, 0xe);
            e.mem.set_u8(post + 1, 0);
            e.mem.set_u8(post + 2, 2);
            e.mem.set_u16(post + 6, 0xffff);
            e.mem.set_u16(post + 4, 0x30);
            let flags = e.mem.u16(job + 0x10);
            e.mem.set_u16(post + 0x10, flags);
            let word = e.mem.u32(job + 0x18);
            e.mem.set_u32(post + 0x18, word);
            let word = e.mem.u32(job + 0x1c);
            e.mem.set_u32(post + 0x1c, word);
            let word = e.mem.u32(job + 0x20);
            e.mem.set_u32(post + 0x20, word);
            let island = e.mem.u32(record);
            e.mem.set_u32(post + 0x14, island);
            run_post_collide_job(e, me, state, post);
        }
    });
    if remembered != 0 {
        let first = e.mem.u32(remembered + 8);
        let entries = base.wrapping_add(first.wrapping_mul(4));
        let (count, island) = (e.mem.u32(remembered + 4), e.mem.u32(remembered));
        typed_call!(FAMILY,0x00d0_c9c0, crate::havok::sdk::hkpcontinuoussimulation::hkp_continuous_simulation_process_agent_nn_entries(e, me, entries, count as i32, input, island, 0u32));
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
}

// Typed from 00d03030
pub fn process_agent_nn_entries(
    e: &mut Engine,
    this: Ptr,
    entries: u32,
    count: i32,
    input: u32,
    owner: u32,
    use_toi_quality: u32,
) {
    let me = this.addr();
    let queue = e.mem.u32(me + SIM_JOB_QUEUE);
    let world = e.mem.u32(me + SIM_WORLD);
    if queue == 0 || count <= e.mem.i32(world + 0xec) {
        typed_call!(FAMILY,0x00d0_c9c0, crate::havok::sdk::hkpcontinuoussimulation::hkp_continuous_simulation_process_agent_nn_entries(e, me, entries, count, input, owner, use_toi_quality));
        return;
    }
    e.with_stack(0x1a0, |e, frame| {
        let job = frame.addr();
        let post = job + 0x50;
        let state = job + 0x80;
        let sector_size = e.mem.i32(world + 0xe8);
        e.mem.set_u16(job + 4, 0x50);
        e.mem.set_u16(job + 6, 0xffff);
        e.mem.set_u32(job + 0x14, 0);
        e.mem.set_u32(job + 0x18, 0);
        for lane in 0..4 {
            let word = e.mem.u32(input + 0x50 + 4 * lane);
            e.mem.set_u32(job + 0x30 + 4 * lane, word);
        }
        e.mem.set_u16(job + 0x24, 0);
        e.mem.set_u32(job + 0x20, 0);
        e.mem.set_u16(job + 0x10, 0);
        e.mem.set_u8(job + 0x40, use_toi_quality.to_le_bytes()[0]);
        e.mem.set_u8(job, 0xf);
        e.mem.set_u8(job + 2, 1);
        e.mem.set_u32(job + 0x2c, entries);
        e.mem.set_u16(
            job + 0x28,
            u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
        );
        e.mem.set_u16(
            job + 0x2a,
            u16::from_le_bytes([sector_size.to_le_bytes()[0], sector_size.to_le_bytes()[1]]),
        );
        e.mem.set_u8(job + 1, 1);
        let world_state = e.mem.u32(world + 0x74);
        e.mem.set_u32(job + 0x1c, world_state);
        if count > 0 {
            let sectors = (count - 1) / sector_size + 1;
            let header = typed_call!(
                FAMILY,
                0x00d9_6530,
                crate::havok::scene_ops::hkpdynamicsjobqueueutils::hkp_agent_sector_header_allocate(
                    e,
                    sectors,
                    sector_size as u32
                )
            )
            .addr();
            e.mem.set_u32(job + 0x20, header);
            let flags = e.mem.u16(owner + 0x20);
            e.mem.set_u16(job + 0x10, flags);
            e.mem.set_u8(job + 2, 2);
            let queue = e.mem.u32(me + SIM_JOB_QUEUE);
            typed_call!(
                FAMILY,
                0x00d0_4b90,
                crate::havok::link_ops::hkjobqueue::hk_job_queue_add_job_ov2(
                    e,
                    Ptr::new(queue),
                    Ptr::new(job),
                    1u32
                )
            );
        }
        let queue = e.mem.u32(me + SIM_JOB_QUEUE);
        typed_call!(
            FAMILY,
            0x00d0_51b0,
            crate::havok::link_ops::hkjobqueue::hk_job_queue_process_all_jobs(e, Ptr::new(queue))
        );
        if count > 0 {
            e.mem.set_u16(post + 6, 0xffff);
            e.mem.set_u16(post + 4, 0x30);
            let word = e.mem.u32(job + 0x18);
            e.mem.set_u32(post + 0x18, word);
            let word = e.mem.u32(job + 0x1c);
            e.mem.set_u32(post + 0x1c, word);
            e.mem.set_u8(post + 1, 0);
            let flags = e.mem.u16(job + 0x10);
            e.mem.set_u16(post + 0x10, flags);
            let word = e.mem.u32(job + 0x20);
            e.mem.set_u32(post + 0x20, word);
            e.mem.set_u32(post + 0x14, owner);
            e.mem.set_u8(post, 0xe);
            e.mem.set_u8(post + 2, 2);
            run_post_collide_job(e, me, state, post);
        }
        release_block(e, entries, count as u32 | DONT_DEALLOCATE_FLAG, 4);
    });
}

// Typed from 00d03c20
pub fn collide_entities_needing_psi_collision_detection_narrow_phase_toi_only(
    e: &mut Engine,
    this: Ptr,
    _unused: u32,
    entities: u32,
) {
    let me = this.addr();
    profile_record(e, 0x010c_cd50);
    let world = e.mem.u32(me + SIM_WORLD);
    add_to_word(e, world + 0x94, 1);
    e.with_stack(0x40, |e, frame| {
        let frame = frame.addr();
        let (map, pairs, groups, collisions) = (frame, frame + 0xc, frame + 0x18, frame + 0x24);
        e.mem.set_u32(map, 0);
        e.mem.set_u32(map + 4, 0);
        e.mem.set_u32(map + 8, 0xffff_ffff);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(FAMILY,0x00cb_1fe0, crate::havok::group_ops::hkmap::hk_map_base_u32_reserve(e, Ptr::new(map), Ptr::new(allocator), 0u32 as i32));
        for array in [pairs, groups] {
            e.mem.set_u32(array, 0);
            e.mem.set_u32(array + 4, 0);
            e.mem.set_u32(array + 8, DONT_DEALLOCATE_FLAG);
        }
        let mut total = 0u32;
        let mut slot = 0i32;
        let skip_empty = |e: &Engine, slot: &mut i32| {
            if *slot <= e.mem.i32(entities + 8) {
                loop {
                    let data = e.mem.u32(entities);
                    if e.mem.u32(data + *slot as u32 * 8) != 0xffff_ffff {
                        break;
                    }
                    *slot += 1;
                    if *slot > e.mem.i32(entities + 8) {
                        break;
                    }
                }
            }
        };
        skip_empty(e, &mut slot);
        while slot <= e.mem.i32(entities + 8) {
            let data = e.mem.u32(entities);
            let entity = e.mem.u32(data + slot as u32 * 8 + 4);
            e.mem.set_u32(collisions, 0);
            e.mem.set_u32(collisions + 4, 0);
            e.mem.set_u32(collisions + 8, DONT_DEALLOCATE_FLAG);
            typed_call!(FAMILY,0x00d0_8260, crate::havok::dispatch_ops::hkplinkedcollidable::hkp_linked_collidable_get_collision_entries_sorted(e, Ptr::new(entity + 0x10), Ptr::new(collisions)));
            let count = e.mem.i32(collisions + 4);
            for position in 0..count.max(0) as u32 {
                let entry = e.mem.u32(e.mem.u32(collisions) + position * 8);
                let present = typed_call!(FAMILY,0x00cb_1930, crate::havok::group_ops::hkmap::hk_map_base_u32_get_with_default(e, Ptr::new(map), entry, 0u32));
                if present != 0 {
                    continue;
                }
                let world = e.mem.u32(me + SIM_WORLD);
                let table = e.mem.u32(world + 0x80);
                let kind = signed_byte(e, entry + 0xc)
                    .wrapping_shl(6)
                    .wrapping_add(table);
                let unlimited = e.mem.u32(kind + 0x1c30) == 0;
                let flagged = e.mem.u8(kind + 0x1c34) != 0;
                let at_rest = e.mem.f32(entity + 0x14c) == 0.0;
                if !(unlimited || (flagged && at_rest)) {
                    continue;
                }
                let mut island = e.mem.u32(entity + 0xcc);
                if e.mem.u8(entity + 0xe8) == 5 {
                    let second = e.mem.u32(entry + 0x14);
                    let second = second.wrapping_add(signed_byte(e, second + 0x10));
                    let first = e.mem.u32(entry + 0x10);
                    let first = first.wrapping_add(signed_byte(e, first + 0x10));
                    island = e.mem.u32((second ^ first ^ entity).wrapping_add(0xcc));
                }
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                e.call(MAP_INSERT, &args![map, allocator, entry, 1u32]);
                let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
                if e.mem.u32(pairs + 4) == e.mem.u32(pairs + 8) & CAPACITY_MASK {
                    let allocator = e.mem.u32(router + 0x10);
                    typed_call!(FAMILY,0x00c9_0940, crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(pairs), 8u32 as i32));
                }
                let used = e.mem.u32(pairs + 4);
                let at = e.mem.u32(pairs).wrapping_add(used.wrapping_mul(8));
                e.mem.set_u32(pairs + 4, used.wrapping_add(1));
                e.mem.set_u32(at, entry);
                e.mem.set_u32(at + 4, island);
                let group = island_group(e, groups, island);
                let members = e.mem.u32(group + 4).wrapping_add(1);
                e.mem.set_u32(group + 4, members);
                total = total.wrapping_add(1);
            }
            e.call(RELEASE_REFERENCE, &args![entity]);
            slot += 1;
            skip_empty(e, &mut slot);
            empty_array(e, collisions, 8);
        }
        typed_call!(FAMILY,0x00cb_1a60, crate::havok::group_ops::hkmap::clear_empties_the_slots_and_keeps_the_ownership_flag(e, Ptr::new(entities)));
        let mut cursor = 0u32;
        for index in 0..e.mem.i32(groups + 4).max(0) as u32 {
            let group = e.mem.u32(groups) + index * 0x18;
            e.mem.set_u32(group + 8, cursor);
            e.mem.set_u32(group + 0xc, cursor);
            cursor = cursor.wrapping_add(e.mem.u32(group + 4));
        }
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let block = e.mem.u32(router);
        let rounded = total.wrapping_mul(4).wrapping_add(0x7f) & 0xffff_ff80;
        e.mem.set_u32(router, block.wrapping_add(rounded));
        for index in 0..e.mem.i32(pairs + 4).max(0) as u32 {
            let at = e.mem.u32(pairs) + index * 8;
            let (entry, island) = (e.mem.u32(at), e.mem.u32(at + 4));
            let group = island_group(e, groups, island);
            let place = e.mem.u32(group + 0xc);
            e.mem.set_u32(group + 0xc, place.wrapping_add(1));
            e.mem
                .set_u32(block.wrapping_add(place.wrapping_mul(4)), entry);
        }
        let world = e.mem.u32(me + SIM_WORLD);
        let integrator = e.mem.u32(world + 0x78);
        let record_data = e.mem.u32(groups);
        let record_count = e.mem.i32(groups + 4);
        typed_call!(FAMILY,0x00d0_2930, crate::havok::geometry_ops::hkpmultithreadedsimulation::process_agent_nn_entries_from_multiple_islands(e, this, block, total as i32, record_data, record_count, integrator, 0));
        let world = e.mem.u32(me + SIM_WORLD);
        leave_world_scope(e, world);
        profile_record(e, PROFILE_END);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        e.mem.set_u32(router, block);
        empty_array(e, groups, 0x18);
        empty_array(e, pairs, 8);
        let router = typed_call!(FAMILY,0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(FAMILY,0x00cb_1a90, crate::havok::group_ops::hkmap::hk_map_base_u32_clear_and_deallocate(e, Ptr::new(map), Ptr::new(allocator)));
        e.call(0x00a2_9680, &args![map]);
    });
}
