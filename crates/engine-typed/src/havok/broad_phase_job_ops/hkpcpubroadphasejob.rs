use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const INTERLOCKED_EXCHANGE_ADD: u32 = 0x00fd_f1ec;
const LABEL_TT_BROADPHASE: u32 = 0x010d_3e68;
const LABEL_TT_WAIT_FOR_EXPORT: u32 = 0x010c_d3d8;
const LABEL_TT_WAIT_FOR_SOLVER_CALLBACKS: u32 = 0x010d_3e4c;
fn fire_impulse_limit_breached(e: &mut Engine, world: u32, group: u32) {
    let mut node = e.mem.u32(group + 0x24);
    if node == 0 {
        return;
    }
    let mut total = 0u32;
    while node != 0 {
        total = total.wrapping_add(e.mem.u32(node));
        node = e.mem.u32(node + 4);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let block = e.mem.u32(router);
    let used = (total.wrapping_shl(4).wrapping_add(0x7f)) & 0xffff_ff80;
    e.mem.set_u32(router, used.wrapping_add(block));
    let mut records = 0u32;
    node = e.mem.u32(group + 0x24);
    while node != 0 {
        let count = e.mem.u32(node);
        let to = block.wrapping_add(records.wrapping_shl(4));
        for word in 0..(count.wrapping_mul(4) as i32).max(0) as u32 {
            let value = e.mem.u32(node + 0x10 + 4 * word);
            e.mem.set_u32(to + 4 * word, value);
        }
        records = records.wrapping_add(count);
        node = e.mem.u32(node + 4);
    }
    typed_call!(
        FAMILY,
        0x00d0_1700,
        crate::havok::callbacks::fire_contact_impulse_limit_breached(
            e,
            Ptr::new(world),
            block,
            total
        )
    );
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, block);
}
fn free_group(e: &mut Engine, group: u32) {
    free_list(e, group + 0x68, 0x1000);
    free_list(e, group + 0x78, 0x30);
    let buffer = e.mem.u32(group + 0x14);
    if buffer != 0 {
        let size = e.mem.u32(group + 0x1c);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let buffer_allocator = e.mem.u32(router + 0x18);
        e.vcall(buffer_allocator, 0x10, &args![buffer, size]);
        e.mem.set_u32(group + 0x14, 0);
    }
    if e.mem.i32(group + 0x10) > 1 {
        let count = u32::from(e.mem.u16(group + 0x56));
        let data = e.mem.u32(group + 0x50);
        let allocator = allocator_of_router(e);
        e.vcall(allocator, 0x10, &args![data, count * 4]);
        e.mem.set_u32(group + 0x50, 0);
    }
    let allocator = allocator_of_router(e);
    let capacity = e.mem.u32(group + 0x64);
    e.mem.set_u32(group + 0x60, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(group + 0x5c);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(group + 0x5c, 0);
    e.mem.set_u32(group + 0x64, EMPTY_CAPACITY);
    let allocator = allocator_of_router(e);
    e.vcall(allocator, 8, &args![group, 0x80u32]);
}
fn give_back_array(e: &mut Engine, array: u32) {
    let top = e.mem.u32(array + 0xc);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, top);
    let allocator = allocator_of_router(e);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(8)],
        );
    }
}
fn take_array_from_stack_allocator(e: &mut Engine, owner: u32, array: u32) {
    let count = e.mem.u32(e.mem.u32(owner) + 0x33c);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let top = e.mem.u32(router);
    let used = (count.wrapping_mul(8).wrapping_add(0x7f)) & 0xffff_ff80;
    e.mem.set_u32(router, used.wrapping_add(top));
    e.mem.set_u32(array, top);
    e.mem.set_u32(array + 8, count | 0x8000_0000);
    e.mem.set_u32(array + 0xc, top);
}
fn update_pairs(e: &mut Engine, world: u32, entity: u32, removed: u32, added: u32) {
    profile_start_record(e, LABEL_LT_ADD_REMOVE_AGENTS, LABEL_ST_INIT);
    let hub = e.mem.u32(entity + 0x48);
    if e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4)) > 0 {
        profile_record(e, LABEL_ST_REMOVE_AGENT);
        let island = e.mem.u32(e.mem.u32(hub) + 0xcc);
        typed_call!(
            FAMILY,
            0x00c9_11d0,
            crate::havok::hkpworld_b::lock_island_for_constraint_update(e, Ptr::new(world), island)
        );
        let dispatcher = e.mem.u32(world + 0x64);
        let (pairs, count) = (e.mem.u32(removed), e.mem.u32(removed + 4));
        typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(pairs), count as i32));
        let added_count = e.mem.u32(added + 4);
        let allocator = allocator_of_router(e);
        let granted = e
            .vcall(allocator, 0x24, &args![added_count.wrapping_shl(10)])
            .bool();
        if granted {
            profile_record(e, LABEL_ST_ADD_AGENT);
            let extra = match e.mem.u32(world + 0x7c) {
                0 => 0,
                pointer => pointer.wrapping_add(8),
            };
            let (pairs, count) = (e.mem.u32(added), e.mem.u32(added + 4));
            typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(pairs), count as i32, Ptr::new(extra)));
        }
        let island = e.mem.u32(e.mem.u32(hub) + 0xcc);
        typed_call!(
            FAMILY,
            0x00c9_1210,
            crate::havok::hkpworld_b::unlock_island_for_constraint_update(
                e,
                Ptr::new(world),
                island
            )
        );
    }
    profile_record(e, LABEL_JOB_END);
}
fn wait_for_flag(e: &mut Engine, flag: u32, accept_one: bool) {
    for _ in 0..SPIN_LIMIT {
        let value = e.mem.u8(flag);
        if value == 2 || (accept_one && value == 1) {
            return;
        }
    }
    panic!("00d93ba0: the flag at {flag:#x} is waited on for ever");
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const LABEL_LT_ADD_REMOVE_AGENTS: u32 = 0x010d_3e38;
const LABEL_ST_ADD_AGENT: u32 = 0x010c_c5d8;
const LABEL_ST_INIT: u32 = 0x010c_c5bc;
const LABEL_ST_REMOVE_AGENT: u32 = 0x010c_c5e4;
const SPIN_LIMIT: u32 = 1 << 20;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn free_list(e: &mut Engine, head: u32, size: u32) {
    while e.mem.u32(head) != 0 {
        let node = e.mem.u32(head);
        let next = e.mem.u32(node);
        e.mem.set_u32(head, next);
        let allocator = allocator_of_router(e);
        e.vcall(allocator, 8, &args![node, size]);
    }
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
const LABEL_JOB_END: u32 = 0x0107_6f38;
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
// Typed from 00d93ba0
pub fn hk_cpu_broad_phase_job(e: &mut Engine, owner: Ptr, second: u32, job: Ptr) -> u32 {
    let owner = owner.addr();
    let job = job.addr();
    let entity = e.mem.u32(job + 0x14);
    profile_record(e, LABEL_TT_BROADPHASE);
    let world = e.mem.u32(owner);
    let group = e.mem.u32(job + 0x18);
    if e.mem.u32(group + 8) != 0
        && e.mem.u8(world + 0xd5) != 0
        && e.mem.u8(entity + 0x26) & 0xc != 0
        && e.mem.u8(entity + 0x25) & 0xc == 0
    {
        typed_call!(FAMILY,0x00cb_5480, crate::havok::sdk::hkpworldoperationutil::island_goes_into_the_dirty_list_once_inside_the_critical_section(e, Ptr::new(world), Ptr::new(entity)));
    }
    let flag = e.mem.u32(job + 0x18).wrapping_add(0x20);
    e.with_stack(0x20, |e, arrays| {
        // The array of pairs to remove is first on the stack, the other 0x10 bytes up.
        let removed = arrays.addr();
        let added = removed + 0x10;
        take_array_from_stack_allocator(e, owner, added);
        take_array_from_stack_allocator(e, owner, removed);
        let group = e.mem.u32(job + 0x18);
        let search_this = e.mem.u32(owner + 0x110);
        let (first, second_word) = (e.mem.u32(entity + 0x48), e.mem.u32(entity + 0x4c));
        let world = e.mem.u32(owner);
        // 00d93cbd: `00d0c030` is stdcall (RET 0x14) and does not read ECX.
        let _ = search_this;
        typed_call!(FAMILY,0x00d0_c030, crate::havok::patching_ops::hkpcontinuoussimulation::hkp_continuous_simulation_collide_entities_broad_phase_continuous_find_pairs(e, first, second_word as i32, world, added, removed));
        let threads = e.mem.i32(group + 0x10);
        let expected = 1i32.wrapping_sub(threads);
        let mut finish = 0i32;
        let counter = group + 0xc;
        let old = if threads == 1 {
            let old = e.mem.u32(counter);
            e.mem.set_u32(counter, old.wrapping_sub(1));
            old
        } else {
            e.call(INTERLOCKED_EXCHANGE_ADD, &args![counter, -1i32])
                .u32()
        };
        if old == e.mem.u32(group + 0x10) {
            if flag != 0 {
                profile_record(e, LABEL_TT_WAIT_FOR_EXPORT);
                wait_for_flag(e, flag, true);
                profile_record(e, PROFILE_END);
            }
            let world = e.mem.u32(owner);
            fire_impulse_limit_breached(e, world, group);
            e.mem.set_u8(flag, 2);
        } else {
            if e.mem.u8(flag) != 2 {
                profile_record(e, LABEL_TT_WAIT_FOR_SOLVER_CALLBACKS);
                wait_for_flag(e, flag, false);
                profile_record(e, PROFILE_END);
            }
            finish = if e.mem.i32(group + 0x10) <= 2 {
                -1
            } else {
                let old = e
                    .call(INTERLOCKED_EXCHANGE_ADD, &args![counter, -1i32])
                    .u32();
                (old as i32).wrapping_sub(1)
            };
        }
        if e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4)) > 0 {
            let world = e.mem.u32(owner);
            update_pairs(e, world, entity, removed, added);
        }
        if finish == expected {
            free_group(e, group);
        }
        let count = e.mem.i32(entity + 0x60);
        let result = if count <= 0 {
            profile_record(e, PROFILE_END);
            typed_call!(FAMILY,0x00d0_4e80, crate::havok::link_ops::hkjobqueue::get_next_job_with_a_finished_job_feeds_it_and_finds_the_next(e, Ptr::new(second), job, Ptr::new(job), 0u32))
        } else {
            let world = e.mem.u32(owner);
            let limit = e.mem.i32(world + 0xe0);
            let word_0x5c = e.mem.u32(entity + 0x5c);
            let word_0x58 = e.mem.u32(entity + 0x58);
            e.mem.set_u8(job, 0xd);
            e.mem.set_u8(job + 1, 0);
            e.mem.set_u8(job + 2, 1);
            e.mem.set_u16(job + 4, 0x50);
            e.mem.set_u16(job + 6, 0xffff);
            for word in 0..4 {
                let value = e.mem.u32(world + 0x1d0 + 4 * word);
                e.mem.set_u32(job + 0x30 + 4 * word, value);
            }
            e.mem.set_u16(job + 0x24, 0);
            e.mem.set_u32(job + 0x2c, word_0x5c);
            e.mem.set_u16(job + 0x28, u16::from_le_bytes([count.to_le_bytes()[0],count.to_le_bytes()[1]]));
            e.mem.set_u16(job + 0x2a, u16::from_le_bytes([limit.to_le_bytes()[0],limit.to_le_bytes()[1]]));
            e.mem.set_u32(job + 0x20, 0);
            e.mem.set_u8(job + 1, 1);
            e.mem.set_u32(job + 0x40, 0);
            e.mem.set_u16(job + 0x44, u16::from_le_bytes([word_0x58.to_le_bytes()[0],word_0x58.to_le_bytes()[1]]));
            if count > limit {
                assert!(limit != 0, "00d93ba0: integer divide error");
                let sectors = (count - 1) / limit + 1;
                let header = typed_call!(FAMILY,0x00d9_6530, crate::havok::scene_ops::hkpdynamicsjobqueueutils::hkp_agent_sector_header_allocate(e, sectors, 0x10u32)).addr();
                e.mem.set_u32(job + 0x20, header);
                e.mem.set_u16(job + 0x26, u16::from_le_bytes([sectors.to_le_bytes()[0],sectors.to_le_bytes()[1]]));
            }
            profile_record(e, PROFILE_END);
            typed_call!(FAMILY,0x00d0_5020, crate::havok::link_ops::hkjobqueue::hk_job_queue_finish_add_and_get_next_job(e, Ptr::new(second), 0u32, 1u32, Ptr::new(job), 0u32))
        };
        give_back_array(e, removed);
        e.mem.set_u32(removed + 8, EMPTY_CAPACITY);
        e.mem.set_u32(removed, 0);
        give_back_array(e, added);
        result
    })
}
