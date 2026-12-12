use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_BYTE_2A: u32 = 0x2a;
const ENTITY_COLLIDABLE: u32 = 0x10;
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_MOTION_STATE: u32 = 0xf0;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const FREEZE_MOTION_STATE: u32 = 0x00cf_1d50;
const MEM_SET: u32 = 0x00cb_1280;
const MOTION_BYTES: u32 = 0x120;
const MOTION_COPY_VTABLE: u32 = 0x010c_6c64;
const MOTION_FIXED: u32 = 5;
const MOTION_FLOAT_TABLE: u32 = 0x010c_7948;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const RIGID_BODY_CREATE_DYNAMIC_MOTION: u32 = 0x00ca_8240;
fn with_aligned_stack<R>(e: &mut Engine, size: u32, f: impl FnOnce(&mut Engine, u32) -> R) -> R {
    e.with_stack(size + 0x10, |e, raw| f(e, (raw.addr() + 0xf) & !0xf))
}
const AGENT_APPEND_TRACK: u32 = 0x00cf_f290;
const CONSTRAINT_RECORD_BYTES: u32 = 0x30;
const ENTITY_INDEX_IN_ISLAND: u32 = 0xa8;
const ENTITY_ISLAND: u32 = 0xcc;
const ENTITY_MASTERS: u32 = 0xac;
const ENTITY_MASTERS_COUNT: u32 = 0xb0;
const ISLAND_AGENT_TRACK: u32 = 0x58;
const ISLAND_ARRAY_38: u32 = 0x38;
const ISLAND_CONSTRAINT_COUNT: u32 = 0x1c;
const ISLAND_DIRTY_INDEX: u32 = 0x22;
const ISLAND_ENTITIES: u32 = 0x48;
const ISLAND_ENTITY_COUNT: u32 = 0x4c;
const ISLAND_FLAGS_25: u32 = 0x25;
const ISLAND_FLAGS_26: u32 = 0x26;
const ISLAND_INDEX: u32 = 0x20;
const NOT_IN_DIRTY_LIST: u16 = 0xffff;
const WORLD_ACTIVE_ISLANDS: u32 = 0x28;
const WORLD_FIXED_ISLAND: u32 = 0x20;
const WORLD_INACTIVE_ISLANDS: u32 = 0x34;
const WORLD_LOCK_COUNT: u32 = 0x94;
fn add_word(e: &mut Engine, addr: u32, delta: u32) -> u32 {
    let value = e.mem.u32(addr).wrapping_add(delta);
    e.mem.set_u32(addr, value);
    value
}
fn mark_island_dirty(e: &mut Engine, world: u32, island: u32) {
    if e.mem.u16(island + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST {
        let dirty_count = e.mem.u16(world + WORLD_DIRTY_ISLANDS + 4);
        e.mem.set_u16(island + ISLAND_DIRTY_INDEX, dirty_count);
        push_word(e, world + WORLD_DIRTY_ISLANDS, island);
    }
}
fn release_critical_lock(e: &mut Engine, world: u32) {
    if add_word(e, world + WORLD_LOCK_COUNT, u32::MAX) == 0
        && e.mem.u8(world + WORLD_BLOCK_PENDING) == 0
    {
        run_pending_operations(e, world);
    }
}
fn reserve_for_count(e: &mut Engine, array: u32, count: i32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                4u32 as i32
            )
        );
    }
}
const WORLD_BLOCK_PENDING: u32 = 0x9c;
const WORLD_DIRTY_ISLANDS: u32 = 0x40;
fn push_word(e: &mut Engine, array: u32, value: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let size = e.mem.u32(array + 4);
    let data = e.mem.u32(array);
    e.mem
        .set_u32(data.wrapping_add(size.wrapping_mul(4)), value);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
}
fn run_pending_operations(e: &mut Engine, world: u32) {
    if e.mem.u32(world + WORLD_PENDING_OPERATIONS) != 0 {
        typed_call!(
            FAMILY,
            0x00c9_1120,
            crate::havok::hkpworld_c::flush_pending_operations(e, Ptr::new(world))
        );
    }
    if e.mem.u32(world + WORLD_PENDING_QUEUE_COUNT) == 1
        && e.mem.u32(world + WORLD_PENDING_BODY_OPERATIONS) != 0
    {
        typed_call!(
            FAMILY,
            0x00c9_1140,
            crate::havok::hkpworld_c::flush_body_operations(e, Ptr::new(world))
        );
    }
}
const WORLD_PENDING_BODY_OPERATIONS: u32 = 0x90;
const WORLD_PENDING_OPERATIONS: u32 = 0x8c;
const WORLD_PENDING_QUEUE_COUNT: u32 = 0xa4;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const ENTITY_RANK_WORD_FIRST: u32 = 0xea;
const ENTITY_RANK_WORD_SECOND: u32 = 0xec;
const ENTITY_TAG_BYTE_E9: u32 = 0xe9;
const ISLAND_TIME: u32 = 0x44;
const WORLD_COLLISION_INPUT: u32 = 0x78;
const WORLD_RANK_BYTE_FIRST: u32 = 0x305;
const WORLD_RANK_BYTE_SECOND: u32 = 0x306;
const WORLD_STEP_TIME: u32 = 0x1d0;
const WORLD_TAG_BYTE_307: u32 = 0x307;
fn update_entity_bp_in_frame(e: &mut Engine, world_addr: u32, entity_addr: u32, frame: u32) {
    e.mem.set_u32(frame + 0x68, world_addr);
    e.mem.set_u32(frame + 0x6c, entity_addr);
    if e.mem.u32(world_addr + WORLD_LOCK_COUNT) != 0 {
        let record = frame + 0x18;
        e.mem.set_u8(record, 3);
        e.mem.set_u32(record + 4, entity_addr);
        typed_call!(
            FAMILY,
            0x00c9_1160,
            crate::havok::hkpworld_c::enqueue_operation(e, Ptr::new(world_addr), Ptr::new(record))
        );
        return;
    }
    e.mem.set_u32(world_addr + WORLD_LOCK_COUNT, 1);
    let collidable = entity_addr + ENTITY_COLLIDABLE;
    if e.mem.u32(collidable) != 0 {
        let added = frame + 0x30;
        let removed = frame + 0x20;
        let handle_slot = frame + 0x18;
        let entity_slot = frame + 0x6c;
        let aabb = frame + 0x40;
        scratch_array_create(e, added, world_addr);
        scratch_array_create(e, removed, world_addr);
        if e.mem.u32(entity_addr + 0x30) > e.mem.u32(entity_addr + 0x40) {
            let input = e.mem.u32(world_addr + WORLD_COLLISION_INPUT);
            e.call(ENTITY_BATCH_RECALC_AABB, &args![input, entity_slot, 1u32]);
        }
        let shift = e.mem.u8(entity_addr + 0x3f) as u32;
        for lane in 0..3u32 {
            let low = e.mem.u32(entity_addr + 0x30 + lane * 4);
            let low_extent = (e.mem.u8(entity_addr + 0x3c + lane) as u32).wrapping_shl(shift);
            e.mem.set_u32(aabb + lane * 4, low.wrapping_sub(low_extent));
            let high = e.mem.u32(entity_addr + 0x40 + lane * 4);
            let high_extent = (e.mem.u8(entity_addr + 0x4c + lane) as u32).wrapping_shl(shift);
            e.mem
                .set_u32(aabb + 0x10 + lane * 4, high_extent.wrapping_add(high));
        }
        e.mem.set_u32(handle_slot, collidable + 0x14);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(
            broad_phase,
            0x2c,
            &args![handle_slot, aabb, 1u32, added, removed],
        );
        let total = e.mem.i32(removed + 4).wrapping_add(e.mem.i32(added + 4));
        if total > 0 {
            typed_call!(FAMILY,0x00cf_7130, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_duplicates(e, Ptr::new(added), Ptr::new(removed)));
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let removed_data = e.mem.u32(removed);
            let removed_size = e.mem.u32(removed + 4);
            typed_call!(FAMILY,0x00cf_70f0, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_remove_pairs(e, Ptr::new(dispatcher), Ptr::new(removed_data), removed_size as i32));
            let filter = collision_filter_interface(e, world_addr);
            let added_data = e.mem.u32(added);
            let added_size = e.mem.u32(added + 4);
            typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(added_data), added_size as i32, Ptr::new(filter)));
        }
        scratch_array_destroy(e, removed);
        scratch_array_destroy(e, added);
    }
    release_critical_lock(e, world_addr);
}
const ENTITY_BATCH_RECALC_AABB: u32 = 0x00d1_a330;
const WORLD_BROAD_PHASE: u32 = 0x58;
const WORLD_DISPATCHER: u32 = 0x64;
fn collision_filter_interface(e: &Engine, world: u32) -> u32 {
    let filter = e.mem.u32(world + WORLD_COLLISION_FILTER);
    if filter != 0 {
        filter + 8
    } else {
        0
    }
}
fn scratch_array_create(e: &mut Engine, array: u32, world: u32) {
    let capacity = e.mem.u32(world + WORLD_BROAD_PHASE_QUERY_SIZE);
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 4, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let saved = e.mem.u32(router);
    let bytes = capacity.wrapping_mul(8).wrapping_add(0x7f) & 0xffff_ff80;
    e.mem.set_u32(router, bytes.wrapping_add(saved));
    e.mem.set_u32(array, saved);
    e.mem.set_u32(array + 8, capacity | 0x8000_0000);
    e.mem.set_u32(array + 0xc, saved);
}
fn scratch_array_destroy(e: &mut Engine, array: u32) {
    let saved = e.mem.u32(array + 0xc);
    if saved == e.mem.u32(array) {
        e.mem.set_u32(array + 4, 0);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.set_u32(router, saved);
    array_free_storage(e, array, 8);
}
const WORLD_BROAD_PHASE_QUERY_SIZE: u32 = 0x338;
const WORLD_COLLISION_FILTER: u32 = 0x7c;
fn array_free_storage(e: &mut Engine, array: u32, element_bytes: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity & 0x3fff_ffff).wrapping_mul(element_bytes);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00cb4230
pub fn hkp_world_operation_util_replace_motion_object(
    e: &mut Engine,
    entity: Ptr,
    new_type: u32,
    new_is_dynamic: u32,
    old_is_dynamic: u32,
    world: Ptr,
) {
    let entity_addr = entity.addr();
    let world_addr = world.addr();
    let motion = entity_addr + ENTITY_MOTION;
    let new_is_dynamic = new_is_dynamic.to_le_bytes()[0] != 0;
    let old_is_dynamic = old_is_dynamic.to_le_bytes()[0] != 0;
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x164`, three pushes): 0x170 bytes from a
    // 16-byte boundary, the 0x120-byte motion copy at +0x20 (its vtable stored at 00cb4312)
    // followed by the inertia matrix at +0x140 (00cb434c).
    with_aligned_stack(e, 0x170, |e, frame| {
        let copy = frame + 0x20;
        let mut copied = false;
        if !new_is_dynamic {
            // The exe stores the copy's vtable pointer and a zero at +0x118 first.
            e.mem.set_u32(copy, MOTION_COPY_VTABLE);
            e.mem.set_u32(copy + 0x118, 0);
            let bytes = e.mem.bytes(motion, MOTION_BYTES);
            e.mem.write(copy, &bytes);
            copied = true;
            let new_motion;
            if new_type == MOTION_FIXED {
                new_motion = if motion != 0 {
                    typed_call!(
                        FAMILY,
                        0x00d1_e160,
                        crate::havok::sdk::hkpfixedrigidmotion::hkp_fixed_rigid_motion_construct(
                            e,
                            Ptr::new(motion),
                            Ptr::new(entity_addr + 0x120),
                            Ptr::new(entity_addr + 0x160)
                        )
                    )
                    .addr()
                } else {
                    0
                };
                typed_call!(
                    FAMILY,
                    0x00c8_6660,
                    crate::havok::dispatch_ops::hkpmotion::hk_motion_state_assign(
                        e,
                        Ptr::new(new_motion + 0x10),
                        Ptr::new(copy + 0x10)
                    )
                );
                let flag = e.mem.u8(copy + 9);
                e.mem.set_u8(new_motion + 9, flag);
                let rate = e.mem.f32(copy + 0x6c);
                if rate != 0.0 {
                    let time = if world_addr != 0 {
                        typed_call!(
                            FAMILY,
                            0x00c9_1020,
                            crate::havok::hkpworld_a::current_time(e, Ptr::new(world_addr))
                        )
                    } else {
                        let start = e.mem.f32(copy + 0x5c);
                        crate::native::to_float(1.0f64 / rate as f64 + start as f64)
                    };
                    e.call(
                        FREEZE_MOTION_STATE,
                        &args![time.to_bits(), new_motion + 0x10],
                    );
                }
            } else {
                new_motion = if motion != 0 {
                    typed_call!(FAMILY,0x00d1_dfa0, crate::havok::sdk::hkpkeyframedrigidmotion::hkp_keyframed_rigid_motion_construct(e, Ptr::new(motion), Ptr::new(entity_addr + 0x120), Ptr::new(entity_addr + 0x160))).addr()
                } else {
                    0
                };
                typed_call!(FAMILY,0x00c8_6610, crate::havok::service_ops::hkpmotion::hkp_motion_get_motion_state_and_velocities_and_deactivation_type(e, Ptr::new(copy), Ptr::new(new_motion)));
            }
            if old_is_dynamic {
                let router =
                    typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
                let allocator = e.mem.u32(router + 0x10);
                let block = e.vcall(allocator, 4, &args![MOTION_BYTES]).u32();
                // The exe's stores into the new block that the copy overwrites.
                e.mem.set_u16(
                    block + 4,
                    u16::from_le_bytes([
                        MOTION_BYTES.to_le_bytes()[0],
                        MOTION_BYTES.to_le_bytes()[1],
                    ]),
                );
                e.mem.set_u32(block + 0x118, 0);
                e.mem.set_u32(block, MOTION_COPY_VTABLE);
                let bytes = e.mem.bytes(copy, MOTION_BYTES);
                e.mem.write(block, &bytes);
                e.mem.set_u16(
                    block + 4,
                    u16::from_le_bytes([
                        MOTION_BYTES.to_le_bytes()[0],
                        MOTION_BYTES.to_le_bytes()[1],
                    ]),
                );
                e.mem.set_u16(block + 6, 1);
                e.mem.set_u32(new_motion + 0x118, block);
                let byte_2a = e.mem.i8(entity_addr + ENTITY_BYTE_2A);
                e.mem.set_i16(new_motion + 0x11c, byte_2a as i16);
                let shape = e.mem.u32(entity_addr + ENTITY_COLLIDABLE);
                typed_call!(
                    FAMILY,
                    0x00c9_c040,
                    crate::havok::service_ops::hkpentity::hkp_entity_set_cached_shape_data(
                        e,
                        Ptr::new(entity_addr),
                        Ptr::new(world_addr),
                        Ptr::new(shape)
                    )
                );
            } else {
                let saved = e.mem.u32(copy + 0x118);
                e.vcall(new_motion, 0x6c, &args![saved]);
                let word = e.mem.u16(copy + 0x11c);
                e.mem.set_u16(new_motion + 0x11c, word);
            }
            e.mem.set_u32(entity_addr + 0xa4, 0);
            e.mem.set_u8(
                entity_addr + ENTITY_BYTE_2A,
                (new_type != MOTION_FIXED) as u8,
            );
        } else {
            if !old_is_dynamic {
                let saved = e.mem.u32(entity_addr + 0x1f8);
                e.vcall(motion, 0x64, &args![saved]);
                e.mem.set_u16(saved + 0xa, 0);
                e.mem.set_u16(saved + 0xc, 0);
                let byte = e.mem.u8(motion + 0x11c);
                e.mem.set_u8(entity_addr + ENTITY_BYTE_2A, byte);
                let bytes = e.mem.bytes(saved, MOTION_BYTES);
                e.mem.write(motion, &bytes);
                e.call(MEM_SET, &args![entity_addr + 0x200, 0u32, 0u32]);
                e.call(REMOVE_REFERENCE, &args![saved]);
                let shape = e.mem.u32(entity_addr + ENTITY_COLLIDABLE);
                typed_call!(
                    FAMILY,
                    0x00c9_c040,
                    crate::havok::service_ops::hkpentity::hkp_entity_set_cached_shape_data(
                        e,
                        Ptr::new(entity_addr),
                        Ptr::new(world_addr),
                        Ptr::new(shape)
                    )
                );
            }
            let old_type = e.mem.u8(entity_addr + ENTITY_MOTION_TYPE) as u32;
            if old_type != new_type && new_type != 1 {
                e.mem.set_u32(copy, MOTION_COPY_VTABLE);
                e.mem.set_u32(copy + 0x118, 0);
                let bytes = e.mem.bytes(motion, MOTION_BYTES);
                e.mem.write(copy, &bytes);
                copied = true;
                e.vcall(motion, 0x14, &args![copy + 0x120]);
                let second = e.mem.u8(copy + 0xbd) as u32;
                let first = e.mem.u8(copy + 0xbc) as u32;
                let second_value = x87_quiet_bits(e.mem.u32(MOTION_FLOAT_TABLE + second * 4));
                let first_value = x87_quiet_bits(e.mem.u32(MOTION_FLOAT_TABLE + first * 4));
                // 00cb43a5: `getMass` takes no stack word (plain RET); the motion, the two
                // floats and the two addresses pushed before it are the last five words of
                // the cdecl `00ca8240` (ADD ESP,0x24).
                let mass = typed_call!(
                    FAMILY,
                    0x00c8_6430,
                    crate::havok::sdk::hkpmotion::hkp_motion_get_mass(e, Ptr::new(copy))
                );
                e.call(
                    RIGID_BODY_CREATE_DYNAMIC_MOTION,
                    &args![
                        new_type,
                        copy + 0x40,
                        copy + 0x80,
                        mass.to_bits(),
                        copy + 0x120,
                        copy + 0x90,
                        first_value,
                        second_value,
                        motion
                    ],
                );
                typed_call!(FAMILY,0x00c8_6610, crate::havok::service_ops::hkpmotion::hkp_motion_get_motion_state_and_velocities_and_deactivation_type(e, Ptr::new(copy), Ptr::new(motion)));
                let first_bits = x87_quiet_bits(e.mem.u32(copy + 0xb4));
                e.mem.set_u32(entity_addr + 0x194, first_bits);
                let second_bits = x87_quiet_bits(e.mem.u32(copy + 0xb8));
                e.mem.set_u32(entity_addr + 0x198, second_bits);
            }
        }
        if copied {
            typed_call!(FAMILY,0x00d1_dff0, crate::havok::dispatch_ops::hkpkeyframedrigidmotion::hkp_keyframed_rigid_motion_destruct(e, Ptr::new(copy)));
        }
    });
    e.mem
        .set_u32(entity_addr + 0x18, entity_addr + ENTITY_MOTION_STATE);
    if world_addr != 0 {
        let first = e.mem.u8(world_addr + 0x305) as u32;
        let second = e.mem.u8(world_addr + 0x306) as u32;
        let third = e.mem.u8(world_addr + 0x307) as u32;
        typed_call!(
            FAMILY,
            0x00c9_0ed0,
            crate::havok::hkpworld_d::motion_filter_bits(
                e,
                Ptr::new(motion),
                first,
                second,
                third as i32
            )
        );
    }
}

// Typed from 00cb4c60
pub fn hkp_world_operation_util_internal_merge_two_islands(
    e: &mut Engine,
    world: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let world = world.addr();
    let (mut kept, mut gone) = (first.addr(), second.addr());
    let kept_entities = e.mem.u32(kept + ISLAND_ENTITY_COUNT) as i32;
    let gone_entities = e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32;
    let keep_first = kept_entities > gone_entities
        || (kept_entities == gone_entities
            && e.mem.u16(kept + ISLAND_INDEX) <= e.mem.u16(gone + ISLAND_INDEX));
    if !keep_first {
        std::mem::swap(&mut kept, &mut gone);
    }
    add_word(e, world + WORLD_LOCK_COUNT, 1);
    let kept_flags = e.mem.u8(kept + ISLAND_FLAGS_26);
    let kept_state = kept_flags & 3;
    let either_active = kept_state != 0 || e.mem.u8(gone + ISLAND_FLAGS_26) & 3 != 0;
    let either_marked = kept_flags & 0xc != 0 || e.mem.u8(gone + ISLAND_FLAGS_26) & 0xc != 0;
    if either_active {
        if kept_state == 0 {
            e.mem
                .set_u8(kept + ISLAND_FLAGS_26, (kept_flags & 0xf7) | 4);
            typed_call!(FAMILY,0x00cb_5100, crate::havok::link_ops::hkpworldoperationutil::hkp_world_operation_util_internal_activate_island(e, Ptr::new(world), Ptr::new(kept), 0));
        } else {
            let gone_flags = e.mem.u8(gone + ISLAND_FLAGS_26);
            if gone_flags & 3 == 0 {
                e.mem
                    .set_u8(gone + ISLAND_FLAGS_26, (gone_flags & 0xf7) | 4);
                typed_call!(FAMILY,0x00cb_5100, crate::havok::link_ops::hkpworldoperationutil::hkp_world_operation_util_internal_activate_island(e, Ptr::new(world), Ptr::new(gone), 0));
            }
        }
    }
    let merged_bits = e.mem.u8(gone + ISLAND_FLAGS_25) & 0xc;
    let flags = e.mem.u8(kept + ISLAND_FLAGS_25);
    e.mem.set_u8(kept + ISLAND_FLAGS_25, flags | merged_bits);
    typed_call!(
        FAMILY,
        0x00d0_7120,
        crate::havok::registry::hkpsimulationisland_empty_callback(e, Ptr::new(kept))
    );
    typed_call!(
        FAMILY,
        0x00d0_7120,
        crate::havok::registry::hkpsimulationisland_empty_callback(e, Ptr::new(gone))
    );
    let fixed_island = e.mem.u32(world + WORLD_FIXED_ISLAND);
    typed_call!(
        FAMILY,
        0x00d0_7120,
        crate::havok::registry::hkpsimulationisland_empty_callback(e, Ptr::new(fixed_island))
    );
    e.call(
        AGENT_APPEND_TRACK,
        &args![kept + ISLAND_AGENT_TRACK, gone + ISLAND_AGENT_TRACK],
    );
    // The entities of the gone island follow those of the kept one.
    let kept_count = e.mem.u32(kept + ISLAND_ENTITY_COUNT);
    let total = (e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32).wrapping_add(kept_count as i32);
    let mut position = kept_count & 0xffff;
    let entities = kept + ISLAND_ENTITIES;
    reserve_for_count(e, entities, total);
    e.mem.set_u32(entities + 4, total as u32);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32) {
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        let kept_data = e.mem.u32(entities);
        e.mem
            .set_u32(kept_data.wrapping_add((position & 0xffff) * 4), entity);
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        e.mem.set_u32(entity + ENTITY_ISLAND, kept);
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        e.mem.set_u16(
            entity + ENTITY_INDEX_IN_ISLAND,
            u16::from_le_bytes([position.to_le_bytes()[0], position.to_le_bytes()[1]]),
        );
        index += 1;
        position = position.wrapping_add(1);
    }
    // The words of the array at +0x38.
    let mut at = e.mem.u32(kept + ISLAND_ARRAY_38 + 4) as i32;
    let total = (e.mem.u32(gone + ISLAND_ARRAY_38 + 4) as i32).wrapping_add(at);
    let list = kept + ISLAND_ARRAY_38;
    reserve_for_count(e, list, total);
    e.mem.set_u32(list + 4, total as u32);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(gone + ISLAND_ARRAY_38 + 4) as i32) {
        let gone_list = e.mem.u32(gone + ISLAND_ARRAY_38);
        let value = e.mem.u32(gone_list.wrapping_add(index * 4));
        if value != 0 {
            let kept_list = e.mem.u32(list);
            e.mem
                .set_u32(kept_list.wrapping_add((at as u32).wrapping_mul(4)), value);
            let kept_list = e.mem.u32(list);
            let stored = e
                .mem
                .u32(kept_list.wrapping_add((at as u32).wrapping_mul(4)));
            e.mem.set_u32(stored + 0xc, kept);
            at = at.wrapping_add(1);
        }
        index += 1;
    }
    reserve_for_count(e, list, at);
    e.mem.set_u32(list + 4, at as u32);
    // The master constraints now belong to the kept island.
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(gone + ISLAND_ENTITY_COUNT) as i32) {
        let gone_data = e.mem.u32(gone + ISLAND_ENTITIES);
        let entity = e.mem.u32(gone_data.wrapping_add(index * 4));
        let mut record = e.mem.u32(entity + ENTITY_MASTERS);
        let mut remaining = i32::from(e.mem.u16(entity + ENTITY_MASTERS_COUNT)) - 1;
        while remaining >= 0 {
            let instance = e.mem.u32(record);
            record = record.wrapping_add(CONSTRAINT_RECORD_BYTES);
            remaining -= 1;
            e.mem.set_u32(instance + 8, kept);
        }
        index += 1;
    }
    typed_call!(FAMILY,0x00d0_7180, crate::havok::record_ops::hkpsimulationisland::merge_constraint_info_takes_the_larger_schema_and_adds_the_rest(e, Ptr::new(kept), Ptr::new(gone)));
    let moved = e.mem.u32(gone + ISLAND_CONSTRAINT_COUNT);
    let total = e
        .mem
        .u32(kept + ISLAND_CONSTRAINT_COUNT)
        .wrapping_add(moved);
    e.mem.set_u32(kept + ISLAND_CONSTRAINT_COUNT, total);
    let gone_index = e.mem.u16(gone + ISLAND_INDEX);
    e.mem.set_u32(gone + ISLAND_CONSTRAINT_COUNT, 0);
    // Out of the list it is in.
    let gone_list = if e.mem.u8(gone + ISLAND_FLAGS_26) & 3 != 0 {
        world + WORLD_ACTIVE_ISLANDS
    } else {
        world + WORLD_INACTIVE_ISLANDS
    };
    let list_size = e.mem.u32(gone_list + 4) as i32;
    if i32::from(gone_index) < list_size.wrapping_sub(1) {
        let data = e.mem.u32(gone_list);
        let last = e.mem.u32(
            data.wrapping_add((list_size as u32).wrapping_mul(4))
                .wrapping_sub(4),
        );
        e.mem
            .set_u32(data.wrapping_add(u32::from(gone_index) * 4), last);
        let data = e.mem.u32(gone_list);
        let moved = e.mem.u32(data.wrapping_add(u32::from(gone_index) * 4));
        e.mem.set_u16(moved + ISLAND_INDEX, gone_index);
    }
    add_word(e, gone_list + 4, u32::MAX);
    // The flag bytes of the kept island.
    let any_bits_01 = (e.mem.u8(kept + ISLAND_FLAGS_25) & 3 != 0
        || e.mem.u8(gone + ISLAND_FLAGS_25) & 3 != 0) as u8;
    let flags = e.mem.u8(kept + ISLAND_FLAGS_25);
    e.mem
        .set_u8(kept + ISLAND_FLAGS_25, flags ^ ((flags ^ any_bits_01) & 3));
    let flags = e.mem.u8(kept + ISLAND_FLAGS_25);
    let any_bits_45 = (flags & 0x30 != 0 || e.mem.u8(gone + ISLAND_FLAGS_25) & 0x30 != 0) as u8;
    e.mem.set_u8(
        kept + ISLAND_FLAGS_25,
        (((any_bits_45 << 4) ^ flags) & 0x30) ^ flags,
    );
    let marked = (u8::from(either_marked)) << 2;
    let flags = e.mem.u8(kept + ISLAND_FLAGS_26);
    e.mem
        .set_u8(kept + ISLAND_FLAGS_26, flags ^ ((marked ^ flags) & 0xc));
    if e.mem.u16(gone + ISLAND_DIRTY_INDEX) != NOT_IN_DIRTY_LIST
        && e.mem.u16(kept + ISLAND_DIRTY_INDEX) == NOT_IN_DIRTY_LIST
    {
        mark_island_dirty(e, world, kept);
    }
    typed_call!(FAMILY,0x00cb_3fd0, crate::havok::dispatch_ops::hkpworldoperationutil::hkp_world_operation_util_remove_island_from_dirty_list(e, Ptr::new(world), Ptr::new(gone)));
    e.vcall(gone, 0, &args![1u32]);
    if e.mem.u8(kept + ISLAND_FLAGS_26) & 3 != 0 {
        let index = e.mem.u16(kept + ISLAND_INDEX);
        if index != 0 {
            let active = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
            let front = e.mem.u32(active);
            if (e.mem.u32(kept + ISLAND_ENTITY_COUNT) as i32)
                > (e.mem.u32(front + ISLAND_ENTITY_COUNT) as i32)
            {
                e.mem.set_u16(kept + ISLAND_INDEX, 0);
                e.mem.set_u16(front + ISLAND_INDEX, index);
                let active = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
                e.mem.set_u32(active, kept);
                let active = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
                e.mem
                    .set_u32(active.wrapping_add(u32::from(index) * 4), front);
            }
        }
    }
    typed_call!(
        FAMILY,
        0x00c9_10a0,
        crate::havok::hkpworld_a::nothing_10a0(e, Ptr::new(world), kept)
    );
    release_critical_lock(e, world);
}

// Typed from 00cb5100
pub fn hkp_world_operation_util_internal_activate_island(
    e: &mut Engine,
    world: Ptr,
    island: Ptr,
    flag: u32,
) {
    let (world, island) = (world.addr(), island.addr());
    // Out of the inactive list.
    let inactive_data = e.mem.u32(world + WORLD_INACTIVE_ISLANDS);
    let inactive_size = e.mem.u32(world + WORLD_INACTIVE_ISLANDS + 4);
    let last = e.mem.u32(
        inactive_data
            .wrapping_add(inactive_size.wrapping_mul(4))
            .wrapping_sub(4),
    );
    let slot = u32::from(e.mem.u16(island + ISLAND_INDEX));
    e.mem.set_u32(inactive_data.wrapping_add(slot * 4), last);
    let slot = e.mem.u16(island + ISLAND_INDEX);
    let inactive_data = e.mem.u32(world + WORLD_INACTIVE_ISLANDS);
    let moved = e.mem.u32(inactive_data.wrapping_add(u32::from(slot) * 4));
    e.mem.set_u16(moved + ISLAND_INDEX, slot);
    add_word(e, world + WORLD_INACTIVE_ISLANDS + 4, u32::MAX);
    // Onto the active list.
    push_word(e, world + WORLD_ACTIVE_ISLANDS, island);
    let active_size = e.mem.u16(world + WORLD_ACTIVE_ISLANDS + 4);
    e.mem.set_u32(island + 0x30, 0);
    e.mem.set_u32(island + 0x34, 0);
    let flags = e.mem.u8(island + ISLAND_FLAGS_26);
    e.mem
        .set_u16(island + ISLAND_INDEX, active_size.wrapping_sub(1));
    e.mem.set_u8(island + ISLAND_FLAGS_26, (flags & 0xfd) | 1);
    let mut index = 0u32;
    while (index as i32) < (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32) {
        let entities = e.mem.u32(island + ISLAND_ENTITIES);
        let entity = e.mem.u32(entities.wrapping_add(index * 4));
        typed_call!(FAMILY,0x00cf_1480, crate::havok::dispatch_ops::hkswepttransformutil::hk_swept_transform_util_set_time_information(e, f32::from_bits(0u32), f32::from_bits(0u32), Ptr::new(entity + ENTITY_MOTION_STATE)));
        e.mem.set_u16(entity + ENTITY_RANK_WORD_SECOND, 0);
        e.mem.set_u16(entity + ENTITY_RANK_WORD_FIRST, 0);
        let first_byte = u32::from(e.mem.u8(world + WORLD_RANK_BYTE_FIRST));
        let second_byte = u32::from(e.mem.u8(world + WORLD_RANK_BYTE_SECOND));
        let world_tag = e.mem.u8(world + WORLD_TAG_BYTE_307);
        let entity_tag = e.mem.u8(entity + ENTITY_TAG_BYTE_E9);
        let first = if (world_tag & 3) < (entity_tag & 3) {
            !first_byte
        } else {
            first_byte
        };
        let second = if world_tag < entity_tag {
            !second_byte
        } else {
            second_byte
        };
        e.mem.set_u16(
            entity + ENTITY_RANK_WORD_FIRST,
            u16::from_le_bytes((first << 14).to_le_bytes()[..2].try_into().unwrap()),
        );
        e.mem.set_u16(
            entity + ENTITY_RANK_WORD_SECOND,
            u16::from_le_bytes((second << 14).to_le_bytes()[..2].try_into().unwrap()),
        );
        index += 1;
    }
    let island_time = x87_quiet_bits(e.mem.u32(island + ISLAND_TIME));
    let step_time = x87_quiet_bits(e.mem.u32(world + WORLD_STEP_TIME));
    let collision_input = e.mem.u32(world + WORLD_COLLISION_INPUT);
    typed_call!(
        FAMILY,
        0x00cc_0ed0,
        crate::havok::sdk::hkpworldagentutil::hkp_world_agent_util_warp_time(
            e,
            Ptr::new(island),
            f32::from_bits(island_time),
            f32::from_bits(step_time),
            collision_input
        )
    );
    let entities = e.mem.u32(island + ISLAND_ENTITIES);
    let first_entity = e.mem.u32(entities);
    e.call(ADD_REFERENCE, &args![first_entity]);
    typed_call!(
        FAMILY,
        0x00d0_0fe0,
        crate::havok::callbacks::fire_island_activated(e, Ptr::new(world), Ptr::new(island))
    );
    if e.mem.u32(first_entity + ENTITY_ISLAND) != island {
        e.call(REMOVE_REFERENCE, &args![first_entity]);
        return;
    }
    e.call(REMOVE_REFERENCE, &args![first_entity]);
    if flag.to_le_bytes()[0] != 0 {
        let by_constraints = (e.mem.u32(island + ISLAND_CONSTRAINT_COUNT) as i32).wrapping_add(3);
        let by_entities = (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32).wrapping_add(1);
        let wanted = if by_entities > by_constraints {
            by_entities
        } else {
            by_constraints
        };
        let partner = typed_call!(
            FAMILY,
            0x00cb_3d10,
            crate::havok::dispatch_ops::hkpworldoperationutil::find_small_sparse_active_island(
                e,
                Ptr::new(world),
                Ptr::<()>::new(world + WORLD_ACTIVE_ISLANDS),
                wanted,
                Ptr::new(island)
            )
        )
        .cast::<()>();
        if !partner.is_null() {
            typed_call!(FAMILY,0x00cb_4c60, crate::havok::link_ops::hkpworldoperationutil::hkp_world_operation_util_internal_merge_two_islands(e, Ptr::new(world), partner, Ptr::new(island)));
            return;
        }
    }
    let index = e.mem.u16(island + ISLAND_INDEX);
    if index != 0 {
        let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
        let first_island = e.mem.u32(active_data);
        if (e.mem.u32(island + ISLAND_ENTITY_COUNT) as i32)
            > (e.mem.u32(first_island + ISLAND_ENTITY_COUNT) as i32)
        {
            e.mem.set_u16(island + ISLAND_INDEX, 0);
            e.mem.set_u16(first_island + ISLAND_INDEX, index);
            let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
            e.mem.set_u32(active_data, island);
            let active_data = e.mem.u32(world + WORLD_ACTIVE_ISLANDS);
            e.mem
                .set_u32(active_data.wrapping_add(u32::from(index) * 4), first_island);
        }
    }
}

// Typed from 00cb5750
pub fn hkp_world_operation_util_update_entity_bp(e: &mut Engine, world: Ptr, entity: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x54`, three pushes): 0x60 bytes from a
    // 16-byte boundary. The queued record at +0x18 (00cb576c); the handle slot at +0x18
    // (00cb5849), the removed pairs at +0x20 (00cb57e8), the added pairs at +0x30 (00cb57a9) and
    // the integer box at +0x40 (min x, y, z, spare, max x, y, z; 00cb5855..00cb5897). The entity
    // goes to the AABB update through its own argument slot (`LEA ECX,[EBP+0xc]`, 00cb582c);
    // `EBP` is taken on the boundary, so the slot is +0x6c.
    with_aligned_stack(e, 0x70, |e, frame| {
        update_entity_bp_in_frame(e, world_addr, entity_addr, frame)
    });
}

// Typed from 00cb59f0
pub fn hkp_world_operation_util_add_entity_bp(e: &mut Engine, world: Ptr, entity: Ptr) {
    let world_addr = world.addr();
    let entity_addr = entity.addr();
    let collidable = entity_addr + ENTITY_COLLIDABLE;
    if e.mem.u32(collidable) == 0 {
        return;
    }
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x34`, three pushes): 0x40 bytes from a
    // 16-byte boundary, the pair array at +0x10 (00cb5a19), the AABB copy at +0x20 (00cb5a6a).
    // The entity goes to the AABB update through its own argument slot (`LEA EAX,[EBP+0xc]`,
    // 00cb5a40); `EBP` is taken on the boundary, so the slot is +0x4c.
    with_aligned_stack(e, 0x50, |e, frame| {
        let array = frame + 0x10;
        let entity_slot = frame + 0x4c;
        e.mem.set_u32(frame + 0x48, world_addr);
        e.mem.set_u32(entity_slot, entity_addr);
        scratch_array_create(e, array, world_addr);
        let input = e.mem.u32(world_addr + WORLD_COLLISION_INPUT);
        e.call(ENTITY_BATCH_RECALC_AABB, &args![input, entity_slot, 1u32]);
        let aabb = e.mem.bytes(entity_addr + 0x30, 32);
        e.mem.write(frame + 0x20, &aabb);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(
            broad_phase,
            0x14,
            &args![collidable + 0x14, frame + 0x20, array],
        );
        let count = e.mem.i32(array + 4);
        if count > 0 {
            let filter = collision_filter_interface(e, world_addr);
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(data), count, Ptr::new(filter)));
        }
        scratch_array_destroy(e, array);
    });
}

// Typed from 00cb5b10
pub fn hkp_world_operation_util_add_phantom_bp(e: &mut Engine, world: Ptr, phantom: Ptr) {
    let world_addr = world.addr();
    let phantom_addr = phantom.addr();
    // The exe's frame (`AND ESP,0xfffffff0`, `SUB ESP,0x34`, three pushes): 0x40 bytes from a
    // 16-byte boundary, the pair array at +0x10 (00cb5b27), the AABB buffer at +0x20 (00cb5b66).
    with_aligned_stack(e, 0x40, |e, frame| {
        let array = frame + 0x10;
        let aabb = frame + 0x20;
        scratch_array_create(e, array, world_addr);
        e.vcall(phantom_addr, 0x18, &args![aabb]);
        let broad_phase = e.mem.u32(world_addr + WORLD_BROAD_PHASE);
        e.vcall(broad_phase, 0x10, &args![phantom_addr + 0x24, aabb, array]);
        typed_call!(
            FAMILY,
            0x00d0_7950,
            crate::havok::dispatch_ops::hkpphantom::hkp_phantom_set_bounding_volume_data(
                e,
                Ptr::new(phantom_addr),
                Ptr::new(aabb)
            )
        );
        let count = e.mem.u32(array + 4);
        if count != 0 {
            let filter = collision_filter_interface(e, world_addr);
            let dispatcher = e.mem.u32(world_addr + WORLD_DISPATCHER);
            let data = e.mem.u32(array);
            typed_call!(FAMILY,0x00cf_7080, crate::havok::dispatch_ops::hkptypedbroadphasedispatcher::hkp_typed_broad_phase_dispatcher_add_pairs(e, Ptr::new(dispatcher), Ptr::new(data), count as i32, Ptr::new(filter)));
        }
        scratch_array_destroy(e, array);
    });
}
