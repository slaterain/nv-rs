use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;
const FIRE_CONSTRAINT_DELETED: u32 = 0x00d8_5ef0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
fn memory_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cf3040
pub fn detaching_clears_the_slots_that_hold_the_fixed_body(e: &mut Engine, this: Ptr, world: Ptr) {
    for slot in 0..2 {
        let at = this.addr() + 0x14 + 4 * slot;
        let entity = e.mem.u32(at);
        if entity == e.mem.u32(world.addr() + 0x24) {
            e.call(REMOVE_REFERENCE, &args![entity]);
            e.mem.set_u32(at, 0);
        }
    }
}

// Typed from 00cf3e60
pub fn attaching_fills_a_missing_entity_with_the_fixed_body_of_the_other_world(
    e: &mut Engine,
    this: Ptr,
) {
    for slot in 0..2 {
        let at = this.addr() + 0x14 + 4 * slot;
        if e.mem.u32(at) == 0 {
            let other = e.mem.u32(this.addr() + 0x18) ^ e.mem.u32(this.addr() + 0x14);
            if other != 0 {
                let world = e.mem.u32(other + 8);
                if world != 0 {
                    let fixed = e.mem.u32(world + 0x24);
                    e.mem.set_u32(at, fixed);
                    e.call(ADD_REFERENCE, &args![fixed]);
                }
            }
        }
    }
}

// Typed from 00cf3ea0
pub fn construct_instance(
    e: &mut Engine,
    this: Ptr,
    entity_a: u32,
    entity_b: u32,
    data: u32,
    priority: u8,
) -> Ptr {
    let at = this.addr();
    e.mem.set_u32(at + 0xc, data);
    e.mem.set_u32(at, 0x010c_c040);
    e.mem.set_u16(at + 6, 1);
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u8(at + 0x1c, priority);
    e.mem.set_u8(at + 0x1d, 1);
    e.mem.set_u8(at + 0x1e, 0);
    e.mem.set_u16(at + 0x26, 0x8000);
    e.mem.set_u32(at + 0x20, 0);
    e.mem.set_u16(at + 0x24, 0);
    e.call(STRING_PTR_CONSTRUCT, &args![at + 0x28]);
    e.mem.set_u32(at + 0x2c, 0);
    e.mem.set_u32(at + 0x30, 0);
    e.mem.set_u32(at + 0x34, 0xffff_fff0);
    e.mem.set_u32(at + 0x14, entity_a);
    e.mem.set_u32(at + 0x18, entity_b);
    e.mem.set_u32(at + 0x10, 0);
    typed_call!(FAMILY,0x00c9_0490, crate::havok::dispatch_ops::hkreferencedobject::lock_enter_takes_the_critical_section_once_and_recurses(e));
    e.call(ADD_REFERENCE, &args![entity_a]);
    if entity_b != 0 {
        e.call(ADD_REFERENCE, &args![entity_b]);
    }
    e.call(ADD_REFERENCE, &args![data]);
    typed_call!(
        FAMILY,
        0x00c9_04e0,
        crate::havok::dispatch_ops::hkreferencedobject::lock_leave_releases_at_depth_zero(e)
    );
    this
}

// Typed from 00cf40b0
pub fn destruct_instance(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    e.mem.set_u32(at, 0x010c_c040);
    e.call(FIRE_CONSTRAINT_DELETED, &args![this]);
    for slot in [0x14, 0x18] {
        let entity = e.mem.u32(at + slot);
        if entity != 0 {
            e.call(REMOVE_REFERENCE, &args![entity]);
        }
    }
    let mut block = e.mem.u32(at + 0x10);
    if block != 0 && e.mem.u16(block) >= 0x17 {
        loop {
            let current = block;
            block = e.mem.u32(current + 0x14);
            let size = u32::from(e.mem.u16(current + 0x10));
            let allocator = memory_allocator(e);
            e.vcall(allocator, 8, &args![current, size]);
            if e.mem.u16(block) < 0x17 {
                break;
            }
        }
    }
    let data = e.mem.u32(at + 0xc);
    if data != 0 {
        e.call(REMOVE_REFERENCE, &args![data]);
    }
    e.call(STRING_PTR_DESTRUCT, &args![at + 0x28]);
    let capacity = u32::from(e.mem.u16(at + 0x26));
    if capacity & 0x8000 == 0 {
        let array = e.mem.u32(at + 0x20);
        let allocator = memory_allocator(e);
        e.vcall(allocator, 8, &args![array, (capacity & 0x3fff) * 4]);
    }
    e.mem.set_u32(at, 0x0102_e388);
}
