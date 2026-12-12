use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ACTION_BASE_VTABLE_A: u32 = 0x010c_c2fc;
const ACTION_BASE_VTABLE_B: u32 = 0x0102_e388;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const CHAIN_ACTION_VTABLE: u32 = 0x010d_79c4;
const CHAIN_INSTANCE_VTABLE: u32 = 0x010d_79e8;
// Typed from 00cf4eb0
pub fn hkp_constraint_chain_instance_action_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), ACTION_BASE_VTABLE_A);
    e.call(0x00cb_0c00, &args![this.addr() + 0x14]);
    e.mem.set_u32(this.addr(), ACTION_BASE_VTABLE_B);
    if flags & 1 != 0 {
        let allocator = memory_allocator(e);
        let size = u32::from(e.mem.u16(this.addr() + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}

// Typed from 00dd0460
pub fn hkp_constraint_chain_instance_entity_removed_callback(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    let world = e.mem.u32(entity.addr() + 8);
    let counter = e.mem.u32(world + 0x94);
    e.mem.set_u32(world + 0x94, counter.wrapping_add(1));
    let action = e.mem.u32(this.addr() + 0x44);
    typed_call!(
        FAMILY,
        0x00c9_7510,
        crate::havok::hkpworld_i::remove_action_immediately(e, Ptr::new(world), action)
    );
    e.call(0x00cb_3da0, &args![world, this]);
    let counter = e.mem.u32(world + 0x94).wrapping_sub(1);
    e.mem.set_u32(world + 0x94, counter);
    if counter == 0 && e.mem.u8(world + 0x9c) == 0 {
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
}

// Typed from 00dd04d0
pub fn adding_an_entity_also_fills_a_free_base_slot_while_the_chain_is_short(
    e: &mut Engine,
    this: Ptr,
    entity: Ptr,
) {
    let this = this.addr();
    let size = e.mem.i32(this + 0x3c);
    let slot = this
        .wrapping_add((size as u32).wrapping_mul(4))
        .wrapping_add(0x14);
    if size < 2 && e.mem.u32(slot) == 0 {
        e.mem.set_u32(slot, entity.addr());
        e.call(ADD_REFERENCE, &args![entity]);
    }
    let array = this + 0x38;
    let allocator = memory_allocator(e);
    let capacity = e.mem.u32(array + 8) & 0x3fff_ffff;
    if e.mem.u32(array + 4) == capacity {
        typed_call!(
            FAMILY,
            0x00c9_0940,
            crate::havok::world::reserve_more(e, Ptr::new(allocator), Ptr::new(array), 4u32 as i32)
        );
    }
    let at = e
        .mem
        .u32(array)
        .wrapping_add(e.mem.u32(array + 4).wrapping_mul(4));
    e.mem.set_u32(at, entity.addr());
    let size = e.mem.u32(array + 4);
    e.mem.set_u32(array + 4, size.wrapping_add(1));
    e.call(ADD_REFERENCE, &args![entity]);
}

// Typed from 00dd0530
pub fn the_constructor_makes_the_action(e: &mut Engine, this: Ptr, data: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00cf_3f40,
        crate::havok::sdk::hkpconstraintinstance::construct_empty_instance(e, this, 1u8)
    );
    e.mem.set_u32(at, CHAIN_INSTANCE_VTABLE);
    e.mem.set_u32(at + 0x38, 0);
    e.mem.set_u32(at + 0x3c, 0);
    e.mem.set_u32(at + 0x40, 0x8000_0000);
    e.mem.set_u32(at + 0xc, data.addr());
    e.call(ADD_REFERENCE, &args![data]);
    e.mem.set_u32(at + 0x14, 0);
    e.mem.set_u32(at + 0x18, 0);
    let allocator = memory_allocator(e);
    let action = e.vcall(allocator, 4, &args![0x1cu32]).u32();
    e.mem.set_u16(action + 6, 1);
    e.mem.set_u16(action + 4, 0x1c);
    e.mem.set_u32(action, ACTION_BASE_VTABLE_A);
    e.mem.set_u32(action + 8, 0);
    e.mem.set_u32(action + 0xc, 0);
    e.mem.set_u32(action + 0x10, 0);
    e.call(0x00cb_0a60, &args![action + 0x14]);
    e.mem.set_u32(action + 0x18, at);
    e.mem.set_u32(action, CHAIN_ACTION_VTABLE);
    e.mem.set_u32(at + 0x44, action);
    this
}
