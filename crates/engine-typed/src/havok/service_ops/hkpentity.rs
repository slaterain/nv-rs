use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ENTITY_BOUNDING_CHILD_DATA: u32 = 0x54;
const ENTITY_BOUNDING_DATA: u32 = 0x30;
const ENTITY_MOTION_TYPE: u32 = 0xe8;
const ENTITY_SLAVES_DATA: u32 = 0xb4;
const ENTITY_SLAVES_SIZE: u32 = 0xb8;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn array_slot(array: u32, index: i32) -> u32 {
    array.wrapping_add((index as u32).wrapping_mul(4))
}
const ENTITY_EXTENDED_LISTENERS: u32 = 0x214;
fn big_array_release(e: &mut Engine, array: u32, element_shift: u32) {
    let allocator = router_allocator(e);
    e.mem.set_u32(array + 4, 0);
    let capacity = e.mem.u32(array + 8);
    if capacity & 0x8000_0000 == 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff) << element_shift],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
fn small_array_free_block(e: &mut Engine, array: u32, element_size: u32) {
    let capacity = u32::from(e.mem.u16(array + 6));
    if capacity & 0x8000 == 0 {
        let data = e.mem.u32(array);
        let allocator = router_allocator(e);
        e.vcall(
            allocator,
            8,
            &args![data, (capacity & 0x3fff) * element_size],
        );
    }
}
fn small_array_has_entry(e: &mut Engine, array: u32) -> bool {
    let size = u32::from(e.mem.u16(array + 4));
    if size != 0 {
        let data = e.mem.u32(array);
        for index in 0..size {
            if e.mem.u32(data + index * 4) != 0 {
                return true;
            }
        }
    }
    false
}
fn small_array_release(e: &mut Engine, array: u32, element_size: u32) {
    small_array_free_block(e, array, element_size);
    e.mem.set_u16(array + 4, 0);
    let capacity = e.mem.u16(array + 6);
    e.mem.set_u32(array, 0);
    e.mem.set_u16(array + 6, (capacity & 0xc000) | 0x8000);
}
const ENTITY_MOTION: u32 = 0xe0;
const ENTITY_VTABLE: u32 = 0x010c_6f7c;
const REFERENCED_OBJECT_RELEASE: u32 = 0x00c9_05b0;
// Typed from 00c9c040
pub fn hkp_entity_set_cached_shape_data(e: &mut Engine, this: Ptr, world: Ptr, shape: Ptr) {
    let me = this.addr();
    if e.mem.u32(me + ENTITY_BOUNDING_CHILD_DATA) != 0 {
        typed_call!(FAMILY,0x00d0_1a80, crate::havok::dispatch_ops::hkpcollidable::hkp_collidable_bounding_volume_data_deallocate(e, Ptr::new(me + ENTITY_BOUNDING_DATA)));
    }
    if world.is_null() || shape.is_null() {
        return;
    }
    let shape_type = e.mem.u32(shape.addr() + 0xc);
    let dispatcher = e.mem.u32(world.addr() + 0x80);
    let flags = e.mem.u32(dispatcher + 0x110 + shape_type * 4);
    let second_form = (flags.to_le_bytes()[0]) & 0x80 == 0;
    if second_form && flags & 0x100 == 0 {
        return;
    }
    let inner = e.vcall(shape.addr(), 0x10, &args![]).u32();
    let motion_type = e.mem.u8(me + ENTITY_MOTION_TYPE);
    if (motion_type == 5 || motion_type == 4) && second_form {
        return;
    }
    let size = e.vcall(inner, 4, &args![]).u32();
    typed_call!(
        FAMILY,
        0x00d0_1ae0,
        crate::havok::state_ops::hkpcollidable::hkp_collidable_bounding_volume_data_allocate(
            e,
            Ptr::new(me + ENTITY_BOUNDING_DATA),
            size
        )
    );
    e.mem.set_u32(me + ENTITY_BOUNDING_DATA, 1);
    e.mem.set_u32(me + 0x40, 0);
    if e.mem.u8(me + ENTITY_MOTION_TYPE) == 5 {
        typed_call!(
            FAMILY,
            0x00c9_bfa0,
            crate::havok::dispatch_ops::hkpentity::hkp_entity_update_cached_aabb(e, this)
        );
    }
}

// Typed from 00c9c7c0
pub fn constraints_are_copied_into_the_array_masters_first(e: &mut Engine, this: Ptr, array: u32) {
    let me = this.addr();
    let count = typed_call!(
        FAMILY,
        0x00c9_c380,
        crate::havok::dispatch_ops::hkpentity::constraint_count_and_lookup_span_masters_then_slaves(
            e, this
        )
    );
    let allocator = router_allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let mut wanted = capacity.wrapping_mul(2);
        if count >= wanted {
            wanted = count;
        }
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
    e.mem.set_i32(array + 4, count);
    let mut out = 0u32;
    let mut entry = 0u32;
    if e.mem.u16(me + 0xb0) != 0 {
        let mut taken = 0i32;
        loop {
            let masters = e.mem.u32(me + 0xac);
            let constraint = e.mem.u32(masters.wrapping_add(entry));
            let data = e.mem.u32(array);
            e.mem
                .set_u32(data.wrapping_add(out.wrapping_mul(4)), constraint);
            taken += 1;
            out += 1;
            entry = entry.wrapping_add(0x30);
            if taken >= i32::from(e.mem.u16(me + 0xb0)) {
                break;
            }
        }
    }
    let mut slave = 0i32;
    if e.mem.i32(me + ENTITY_SLAVES_SIZE) > 0 {
        let mut offset = out.wrapping_mul(4);
        loop {
            let slaves = e.mem.u32(me + ENTITY_SLAVES_DATA);
            let constraint = e
                .mem
                .u32(slaves.wrapping_add((slave as u32).wrapping_mul(4)));
            let data = e.mem.u32(array);
            e.mem.set_u32(offset.wrapping_add(data), constraint);
            slave += 1;
            offset = offset.wrapping_add(4);
            if slave >= e.mem.i32(me + ENTITY_SLAVES_SIZE) {
                break;
            }
        }
    }
}

// Typed from 00c9c860
pub fn hkp_entity_sort_constraints_slaves_deterministically(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    if e.mem.u8(me + ENTITY_MOTION_TYPE) != 5 {
        return;
    }
    let count = e.mem.i32(me + ENTITY_SLAVES_SIZE);
    if count > 1 {
        let data = e.mem.u32(me + ENTITY_SLAVES_DATA);
        typed_call!(FAMILY,0x00c9_d250, crate::havok::dispatch_ops::hkpentity::hk_algorithm_quick_sort_recursive_cmp_less_constraint(e, data, 0_i32, count - 1_i32, me));
    }
    let mut position = 0i32;
    while position < e.mem.i32(me + ENTITY_SLAVES_SIZE) {
        let data = e.mem.u32(me + ENTITY_SLAVES_DATA);
        let constraint = e.mem.u32(array_slot(data, position));
        let other = e.mem.u32(constraint + 0x18) ^ e.mem.u32(constraint + 0x14) ^ me;
        let entries = u32::from(e.mem.u16(other + 0xb0));
        let masters = e.mem.u32(other + 0xac);
        for entry in 0..entries {
            if e.mem.u32(masters + entry * 0x30) == constraint {
                e.mem.set_u16(
                    masters + entry * 0x30 + 0x22,
                    u16::from_le_bytes([position.to_le_bytes()[0], position.to_le_bytes()[1]]),
                );
                break;
            }
        }
        position += 1;
    }
}

// Typed from 00c9c8f0
pub fn hkp_entity_deallocate_internal_arrays(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let listener_object = e.mem.u32(me + 0x98);
    if listener_object != 0 {
        typed_call!(FAMILY,0x00c9_c140, crate::havok::dispatch_ops::hkpentity::listener_removal_nulls_the_first_match_or_the_element_before_the_data(e, this, listener_object + 8));
        e.vcall(listener_object, 0, &args![1u32]);
        e.mem.set_u32(me + 0x98, 0);
    }
    if e.mem.u32(me + 0x64) == 0 {
        big_array_release(e, me + 0x60, 3);
    }
    if e.mem.u16(me + 0xb0) == 0 {
        small_array_release(e, me + 0xac, 0x30);
    }
    if e.mem.u32(me + ENTITY_SLAVES_SIZE) == 0 {
        big_array_release(e, me + ENTITY_SLAVES_DATA, 2);
    }
    if e.mem.u32(me + 0xc4) == 0 {
        big_array_release(e, me + 0xc0, 0);
    }
    if !small_array_has_entry(e, me + 0x200) {
        small_array_release(e, me + 0x200, 4);
    }
    let mut first_in_use = false;
    let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
    if block != 0 {
        if small_array_has_entry(e, block) {
            first_in_use = true;
        } else {
            small_array_release(e, block, 4);
        }
    }
    let mut second_in_use = false;
    let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
    if block != 0 {
        if small_array_has_entry(e, block + 8) {
            second_in_use = true;
        } else {
            small_array_release(e, block + 8, 4);
        }
    }
    if !first_in_use && !second_in_use {
        let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
        if block != 0 {
            small_array_free_block(e, block + 8, 4);
            small_array_free_block(e, block, 4);
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![block, 0x10u32]);
        }
        e.mem.set_u32(me + ENTITY_EXTENDED_LISTENERS, 0);
    }
    if e.mem.u16(me + 0x20c) == 0 {
        small_array_release(e, me + 0x208, 4);
    }
}

// Typed from 00c9cf60
pub fn entity_destructor_runs_each_step_in_order(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let listener_object = e.mem.u32(me + 0x98);
    e.mem.set_u32(me, ENTITY_VTABLE);
    if listener_object != 0 {
        typed_call!(FAMILY,0x00c9_c140, crate::havok::dispatch_ops::hkpentity::listener_removal_nulls_the_first_match_or_the_element_before_the_data(e, this, listener_object + 8));
        e.vcall(listener_object, 0, &args![1u32]);
        e.mem.set_u32(me + 0x98, 0);
    }
    typed_call!(
        FAMILY,
        0x00cf_fe50,
        crate::havok::scene_ops::hkpentitycallbackutil::entity_deleted(e, Ptr::new(me))
    );
    let block = e.mem.u32(me + ENTITY_EXTENDED_LISTENERS);
    if block != 0 {
        typed_call!(FAMILY,0x00c9_d340, crate::havok::dispatch_ops::hkpentity::listener_block_destructor_frees_the_second_array_then_the_first(e, Ptr::new(block)));
        let allocator = router_allocator(e);
        e.vcall(allocator, 8, &args![block, 0x10u32]);
    }
    let object = e.mem.u32(me + 0x210);
    if object != 0 {
        e.call(REFERENCED_OBJECT_RELEASE, &args![object]);
    }
    e.mem.set_u32(me + 0x210, 0);
    small_array_free_block(e, me + 0x208, 4);
    small_array_free_block(e, me + 0x200, 4);
    typed_call!(
        FAMILY,
        0x00d1_dff0,
        crate::havok::dispatch_ops::hkpkeyframedrigidmotion::hkp_keyframed_rigid_motion_destruct(
            e,
            Ptr::new(me + ENTITY_MOTION)
        )
    );
    big_array_release(e, me + 0xc0, 0);
    big_array_release(e, me + ENTITY_SLAVES_DATA, 2);
    small_array_free_block(e, me + 0xac, 0x30);
    typed_call!(
        FAMILY,
        0x00c9_d3b0,
        crate::havok::dispatch_ops::hkpentity::hkp_world_object_destruct(e, this)
    );
}
