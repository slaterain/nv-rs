use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn notify_phantoms(e: &mut Engine, listener: u32, world: u32, slot: u32) {
    if e.mem.i32(world.wrapping_add(0x114)) <= 0 {
        return;
    }
    let mut index = 0u32;
    loop {
        let list = e.mem.u32(world.wrapping_add(0x110));
        let phantom = e.mem.u32(list.wrapping_add(index.wrapping_mul(4)));
        e.vcall(listener, slot, &args![phantom]);
        index = index.wrapping_add(1);
        if (index as i32) >= e.mem.i32(world.wrapping_add(0x114)) {
            break;
        }
    }
}
const PHANTOM_LISTENER_BASE_VTABLE: u32 = 0x0104_e3d0;
const POST_SIMULATION_LISTENER_BASE_VTABLE: u32 = 0x010c_cf7c;
const VTABLE_FILTER: u32 = 0x010d_1bac;
const VTABLE_PHANTOM_LISTENER: u32 = 0x010d_1b94;
const VTABLE_POST_SIMULATION_LISTENER: u32 = 0x010d_1b84;
const VTABLE_PROCESS: u32 = 0x010d_1bbc;
const VTABLE_VIEWER: u32 = 0x010d_1bdc;
// Typed from 00d66250
pub fn removes_the_listeners_and_notifies_slot_8(e: &mut Engine, this: Ptr, world: Ptr) {
    let at = this.addr();
    let world = world.addr();
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_17f0,
        crate::havok::hkpworld_a::null_phantom_listener(e, Ptr::new(world), first)
    );
    let second = if at != 0 { at.wrapping_add(0x2c) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_18e0,
        crate::havok::hkpworld_b::remove_world_post_simulation_listener(e, Ptr::new(world), second)
    );
    notify_phantoms(e, at.wrapping_add(0x28), world, 8);
}

// Typed from 00d662c0
pub fn adds_the_listeners_and_notifies_slot_4(e: &mut Engine, this: Ptr, world: Ptr) {
    let at = this.addr();
    let world = world.addr();
    let first = if at != 0 { at.wrapping_add(0x28) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3860,
        crate::havok::hkpworld_b::push_phantom_listener(e, Ptr::new(world), first)
    );
    let second = if at != 0 { at.wrapping_add(0x2c) } else { 0 };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, Ptr::new(world), second)
    );
    notify_phantoms(e, at.wrapping_add(0x28), world, 4);
}

// Typed from 00d66430
pub fn sets_up_the_phantom_viewer(e: &mut Engine, this: Ptr, contexts: Ptr) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    e.mem
        .set_u32(at.wrapping_add(0x28), PHANTOM_LISTENER_BASE_VTABLE);
    e.mem
        .set_u32(at.wrapping_add(0x2c), POST_SIMULATION_LISTENER_BASE_VTABLE);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    e.mem
        .set_u32(at.wrapping_add(0x28), VTABLE_PHANTOM_LISTENER);
    e.mem
        .set_u32(at.wrapping_add(0x2c), VTABLE_POST_SIMULATION_LISTENER);
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x34), 0);
    e.mem.set_u32(at.wrapping_add(0x38), 0x8000_0000);
    this
}
