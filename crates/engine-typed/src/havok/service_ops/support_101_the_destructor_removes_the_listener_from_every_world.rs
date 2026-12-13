use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_CONTEXT_LISTENER: u32 = 0x010d_8154;
const VTABLE_POST_SIMULATION: u32 = 0x010d_8144;
const VTABLE_POST_SIMULATION_BASE: u32 = 0x010c_cf7c;
const VTABLE_PROCESS: u32 = 0x010d_8164;
const VTABLE_VIEWER: u32 = 0x010d_8184;
// Typed from 00de2a40
pub fn the_destructor_removes_the_listener_from_every_world(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let listener = me.wrapping_add(0x20);
    e.mem.set_u32(me, VTABLE_VIEWER);
    e.mem.set_u32(me.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(listener, VTABLE_CONTEXT_LISTENER);
    e.mem.set_u32(me.wrapping_add(0x28), VTABLE_POST_SIMULATION);
    if e.mem.u32(me.wrapping_add(0x24)) != 0 {
        let mut index: i32 = 0;
        loop {
            let context = e.mem.u32(me.wrapping_add(0x24));
            if index >= e.mem.i32(context.wrapping_add(0x70)) {
                break;
            }
            let worlds = e.mem.u32(context.wrapping_add(0x6c));
            let world = e
                .mem
                .u32(worlds.wrapping_add((index as u32).wrapping_mul(4)));
            typed_call!(FAMILY,0x00de_2980, crate::havok::dispatch_ops::support_101_world_removed_removes_the_post_simulation_listener::world_removed_removes_the_post_simulation_listener(e, Ptr::new(listener), world));
            index = index.wrapping_add(1);
            if e.mem.u32(me.wrapping_add(0x24)) == 0 {
                break;
            }
        }
    }
    e.mem
        .set_u32(me.wrapping_add(0x28), VTABLE_POST_SIMULATION_BASE);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e,
            Ptr::new(me)
        )
    );
}
