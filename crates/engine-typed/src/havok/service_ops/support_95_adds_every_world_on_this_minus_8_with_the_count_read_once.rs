use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const ENTITY_LISTENER_BASE_VTABLE: u32 = 0x0102_f13c;
const INERTIA_VTABLE_ENTITY_LISTENER: u32 = 0x010d_1d34;
const INERTIA_VTABLE_FILTER: u32 = 0x010d_1d50;
const INERTIA_VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1d24;
const INERTIA_VTABLE_PROCESS: u32 = 0x010d_1d60;
const INERTIA_VTABLE_VIEWER: u32 = 0x010d_1d80;
const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
// Typed from 00d67110
pub fn adds_every_world_on_this_minus_8_with_the_count_read_once(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let container = e.mem.u32(at.wrapping_add(0x1c));
    if container == 0 {
        return;
    }
    let count = e.mem.i32(container.wrapping_add(0x70));
    let mut index = 0i32;
    if count <= index {
        return;
    }
    loop {
        let container = e.mem.u32(at.wrapping_add(0x1c));
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e
            .mem
            .u32(worlds.wrapping_add((index as u32).wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_7020, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity::adds_the_listeners_and_notifies_slot_4_and_skips_a_null_island(e, Ptr::<()>::new(at.wrapping_sub(8)), Ptr::new(world)));
        index = index.wrapping_add(1);
        if index >= count {
            break;
        }
    }
}

// Typed from 00d67250
pub fn removes_the_worlds_destroys_the_elements_and_frees_both_arrays(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let at = this.addr();
    let container = e.mem.u32(at.wrapping_add(0x24));
    e.mem.set_u32(at, INERTIA_VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), INERTIA_VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), INERTIA_VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(0x28), INERTIA_VTABLE_ENTITY_LISTENER);
    e.mem.set_u32(
        at.wrapping_add(0x2c),
        INERTIA_VTABLE_POST_SIMULATION_LISTENER,
    );
    if container != 0 {
        let count = e.mem.i32(container.wrapping_add(0x70));
        let mut index = 0i32;
        if count > 0 {
            loop {
                let container = e.mem.u32(at.wrapping_add(0x24));
                let worlds = e.mem.u32(container.wrapping_add(0x6c));
                let world = e
                    .mem
                    .u32(worlds.wrapping_add((index as u32).wrapping_mul(4)));
                typed_call!(FAMILY,0x00d6_6f30, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8_for_every_entity::removes_the_listeners_and_notifies_slot_8_for_every_entity(e, this, Ptr::new(world)));
                index = index.wrapping_add(1);
                if index >= count {
                    break;
                }
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let elements = e.mem.i32(at.wrapping_add(0x40));
    let mut element = e.mem.u32(at.wrapping_add(0x3c));
    if elements > 0 {
        for _ in 0..elements {
            e.vcall(element, 0, &args![0u32]);
            element = element.wrapping_add(0x70);
        }
    }
    let capacity = e.mem.u32(at.wrapping_add(0x44));
    e.mem.set_u32(at.wrapping_add(0x40), 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at.wrapping_add(0x3c));
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(0x70);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at.wrapping_add(0x3c), 0);
    e.mem.set_u32(at.wrapping_add(0x44), 0x8000_0000);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let capacity = e.mem.u32(at.wrapping_add(0x38));
    e.mem.set_u32(at.wrapping_add(0x34), 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at.wrapping_add(0x30));
        let bytes = (capacity & CAPACITY_MASK).wrapping_mul(4);
        e.vcall(allocator, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x38), 0x8000_0000);
    e.mem
        .set_u32(at.wrapping_add(0x2c), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x28), ENTITY_LISTENER_BASE_VTABLE);
    e.call(WORLD_VIEWER_DESTRUCT, &args![this]).u32()
}
