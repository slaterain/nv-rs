use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d6a940
pub fn constructor_sets_the_vtables_and_registers_with_every_world(
    e: &mut Engine,
    this: Ptr,
    context: u32,
) -> Ptr {
    let this = this.addr();
    typed_call!(
        FAMILY,
        0x00dd_ccb0,
        crate::havok::sdk::hkpworldviewerbase::hkp_world_viewer_base_construct(
            e,
            Ptr::new(this),
            Ptr::new(context)
        )
    );
    // The scalar deleting destructor of the base listener, replaced two stores later.
    e.mem.set_u32(this + 0x28, 0x010c_cf7c);
    let listener = this + 0x28;
    e.mem.set_u32(this, 0x010d_23b4);
    e.mem.set_u32(this + 8, 0x010d_2394);
    e.mem.set_u32(this + 0x20, 0x010d_2384);
    e.mem.set_u32(listener, 0x010d_2374);
    e.mem.set_u32(this + 0x2c, 0);
    e.mem.set_u32(this + 0x30, 0);
    e.mem.set_u32(this + 0x34, 0x8000_0000);
    let worlds = e.mem.u32(this + 0x24);
    if worlds != 0 && e.mem.i32(worlds + 0x70) > 0 {
        let mut index = 0u32;
        loop {
            let worlds = e.mem.u32(this + 0x24);
            let data = e.mem.u32(worlds + 0x6c);
            let world = e.mem.u32(data + index * 4);
            typed_call!(
                FAMILY,
                0x00c9_3920,
                crate::havok::hkpworld_b::add_world_post_simulation_listener(
                    e,
                    Ptr::new(world),
                    listener
                )
            );
            let worlds = e.mem.u32(this + 0x24);
            index = index.wrapping_add(1);
            if (index as i32) >= e.mem.i32(worlds + 0x70) {
                break;
            }
        }
    }
    Ptr::new(this)
}
