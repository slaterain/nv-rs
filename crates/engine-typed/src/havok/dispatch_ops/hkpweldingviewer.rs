use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE_28: u32 = 0x010c_cf7c;
const VIEWER_VTABLE: u32 = 0x010d_1634;
const VIEWER_VTABLE_20: u32 = 0x010d_1604;
const VIEWER_VTABLE_28: u32 = 0x010d_15f4;
const VIEWER_VTABLE_8: u32 = 0x010d_1614;
// Typed from 00d62720
pub fn releases_every_entity_and_chains_to_the_base(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, VIEWER_VTABLE);
    e.mem.set_u32(t + 8, VIEWER_VTABLE_8);
    e.mem.set_u32(t + 0x20, VIEWER_VTABLE_20);
    e.mem.set_u32(t + 0x28, VIEWER_VTABLE_28);
    let world = e.mem.u32(t + 0x24);
    if world != 0 && e.mem.i32(world + 0x70) > 0 {
        let mut index = 0u32;
        loop {
            let world = e.mem.u32(t + 0x24);
            let entities = e.mem.u32(world + 0x6c);
            let entity = e.mem.u32(entities.wrapping_add(index.wrapping_mul(4)));
            typed_call!(
                FAMILY,
                0x00c9_18e0,
                crate::havok::hkpworld_b::remove_world_post_simulation_listener(
                    e,
                    Ptr::new(entity),
                    t + 0x28
                )
            );
            let world = e.mem.u32(t + 0x24);
            index += 1;
            if index as i32 >= e.mem.i32(world + 0x70) {
                break;
            }
        }
    }
    e.mem.set_u32(t + 0x28, BASE_VTABLE_28);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e,
            Ptr::new(t)
        )
    );
}
