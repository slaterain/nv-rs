use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CAPACITY_MASK: u32 = 0x3fff_ffff;
const PHANTOM_LISTENER_BASE_VTABLE: u32 = 0x0104_e3d0;
const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
const VTABLE_FILTER: u32 = 0x010d_1bac;
const VTABLE_PHANTOM_LISTENER: u32 = 0x010d_1b94;
const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1b84;
const VTABLE_PROCESS: u32 = 0x010d_1bbc;
const VTABLE_VIEWER: u32 = 0x010d_1bdc;
const WORLD_VIEWER_DESTRUCT: u32 = 0x00dd_cc60;
// Typed from 00d66330
pub fn adds_every_world_on_this_minus_8(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let mut container = e.mem.u32(at.wrapping_add(0x1c));
    if container == 0 || e.mem.i32(container.wrapping_add(0x70)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let worlds = e.mem.u32(container.wrapping_add(0x6c));
        let world = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
        typed_call!(FAMILY,0x00d6_62c0, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8::adds_the_listeners_and_notifies_slot_4(e, Ptr::<()>::new(at.wrapping_sub(8)), Ptr::new(world)));
        container = e.mem.u32(at.wrapping_add(0x1c));
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
            break;
        }
    }
}

// Typed from 00d66490
pub fn removes_every_world_and_frees_the_array(e: &mut Engine, this: Ptr) -> u32 {
    let at = this.addr();
    let container = e.mem.u32(at.wrapping_add(0x24));
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(0x28), VTABLE_PHANTOM_LISTENER);
    e.mem
        .set_u32(at.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER);
    if container != 0 && e.mem.i32(container.wrapping_add(0x70)) > 0 {
        let mut index = 0u32;
        loop {
            let container = e.mem.u32(at.wrapping_add(0x24));
            let worlds = e.mem.u32(container.wrapping_add(0x6c));
            let world = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
            typed_call!(FAMILY,0x00d6_6250, crate::havok::dispatch_ops::support_95_removes_the_listeners_and_notifies_slot_8::removes_the_listeners_and_notifies_slot_8(e, this, Ptr::new(world)));
            let container = e.mem.u32(at.wrapping_add(0x24));
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(container.wrapping_add(0x70)) {
                break;
            }
        }
    }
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
        .set_u32(at.wrapping_add(0x28), PHANTOM_LISTENER_BASE_VTABLE);
    e.call(WORLD_VIEWER_DESTRUCT, &args![this]).u32()
}
