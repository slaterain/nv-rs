use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const VTABLE_FILTER: u32 = 0x010d_2300;
const VTABLE_LISTENER: u32 = 0x010d_22f0;
const VTABLE_LISTENER_BASE: u32 = 0x010c_cf7c;
const VTABLE_PROCESS: u32 = 0x010d_2310;
const VTABLE_VIEWER: u32 = 0x010d_2330;
// Typed from 00d6a280
pub fn stores_the_vtables_and_registers_with_each_world(
    e: &mut Engine,
    this: Ptr,
    contexts: Ptr,
) -> Ptr {
    let at = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(e, this, contexts)
    );
    e.mem.set_u32(at.wrapping_add(0x28), VTABLE_LISTENER_BASE);
    let listener = at.wrapping_add(0x28);
    e.mem.set_u32(at, VTABLE_VIEWER);
    e.mem.set_u32(at.wrapping_add(8), VTABLE_PROCESS);
    e.mem.set_u32(at.wrapping_add(0x20), VTABLE_FILTER);
    e.mem.set_u32(listener, VTABLE_LISTENER);
    e.mem.set_u32(at.wrapping_add(0x2c), 0);
    e.mem.set_u32(at.wrapping_add(0x30), 0);
    e.mem.set_u32(at.wrapping_add(0x34), 0x8000_0000);
    let world = e.mem.u32(at.wrapping_add(0x24));
    if world != 0 && e.mem.i32(world.wrapping_add(0x70)) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(at.wrapping_add(0x24));
            let worlds = e.mem.u32(world.wrapping_add(0x6c));
            let target = e.mem.u32(worlds.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00c9_3920,
                crate::havok::hkpworld_b::add_world_post_simulation_listener(
                    e,
                    Ptr::new(target),
                    listener
                )
            );
            let world = e.mem.u32(at.wrapping_add(0x24));
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(world.wrapping_add(0x70)) {
                break;
            }
        }
    }
    this
}
