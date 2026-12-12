use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_CONTEXT_LISTENER: u32 = 0x010d_8154;
const VTABLE_POST_SIMULATION: u32 = 0x010d_8144;
const VTABLE_POST_SIMULATION_BASE: u32 = 0x010c_cf7c;
const VTABLE_PROCESS: u32 = 0x010d_8164;
const VTABLE_VIEWER: u32 = 0x010d_8184;
// Typed from 00de2950
pub fn world_added_adds_the_post_simulation_listener(e: &mut Engine, this: Ptr, world: u32) {
    let viewer = this.addr().wrapping_sub(0x20);
    let listener = if viewer != 0 {
        this.addr().wrapping_add(8)
    } else {
        0
    };
    typed_call!(
        FAMILY,
        0x00c9_3920,
        crate::havok::hkpworld_b::add_world_post_simulation_listener(e, Ptr::new(world), listener)
    );
}

// Typed from 00de29b0
pub fn the_constructor_runs_the_base_and_stores_the_vtables(
    e: &mut Engine,
    this: Ptr,
    contexts: u32,
    arg_2: u32,
) -> Ptr {
    let me = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            Ptr::new(me),
            Ptr::new(contexts)
        )
    );
    e.mem
        .set_u32(me.wrapping_add(0x28), VTABLE_POST_SIMULATION_BASE);
    e.mem.set_f32(me.wrapping_add(0x2c), 0.0);
    e.mem.set_u32(me, VTABLE_VIEWER);
    e.mem.set_u32(me.wrapping_add(8), VTABLE_PROCESS);
    e.mem
        .set_u32(me.wrapping_add(0x20), VTABLE_CONTEXT_LISTENER);
    e.mem.set_u32(me.wrapping_add(0x28), VTABLE_POST_SIMULATION);
    e.mem.set_u32(me.wrapping_add(0x30), arg_2);
    this
}

// Typed from 00de2a00
pub fn init_calls_the_listener_slot_for_every_world(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let mut index: i32 = 0;
    let mut context = e.mem.u32(me.wrapping_add(0x1c));
    while context != 0 {
        if index >= e.mem.i32(context.wrapping_add(0x70)) {
            break;
        }
        let worlds = e.mem.u32(context.wrapping_add(0x6c));
        let world = e
            .mem
            .u32(worlds.wrapping_add((index as u32).wrapping_mul(4)));
        e.vcall(me.wrapping_add(0x18), 4, &args![world]);
        index = index.wrapping_add(1);
        context = e.mem.u32(me.wrapping_add(0x1c));
    }
}
