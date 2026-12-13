use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DISPLAY_SIZE: u32 = 0x80;
const VTABLE_LISTENER: u32 = 0x010d_22f0;
const VTABLE_LISTENER_BASE: u32 = 0x010c_cf7c;
const VTABLE_VIEWER: u32 = 0x010d_2330;
const VTABLE_VIEWER_B: u32 = 0x010d_2310;
const VTABLE_VIEWER_C: u32 = 0x010d_2300;
// Typed from 00d6a750
pub fn the_destructor_drops_the_listener_and_the_displays_and_resets_the_list(
    e: &mut Engine,
    this: Ptr,
) {
    let me = this.addr();
    let listener = me + 0x28;
    e.mem.set_u32(me, VTABLE_VIEWER);
    e.mem.set_u32(me + 8, VTABLE_VIEWER_B);
    e.mem.set_u32(me + 0x20, VTABLE_VIEWER_C);
    e.mem.set_u32(listener, VTABLE_LISTENER);
    let world = e.mem.u32(me + 0x24);
    if world != 0 && (e.mem.u32(world + 0x70) as i32) > 0 {
        let mut index = 0u32;
        loop {
            let lists = e.mem.u32(e.mem.u32(me + 0x24) + 0x6c);
            let list = e.mem.u32(lists + 4 * index);
            typed_call!(
                FAMILY,
                0x00c9_18e0,
                crate::havok::hkpworld_b::remove_world_post_simulation_listener(
                    e,
                    Ptr::new(list),
                    listener
                )
            );
            index += 1;
            // The loop test reads the world pointer again.
            let again = e.mem.u32(me + 0x24);
            if (index as i32) >= e.mem.u32(again + 0x70) as i32 {
                break;
            }
        }
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.u32(me + 0x30) as i32;
    let mut display = e.mem.u32(me + 0x2c);
    if count > 0 {
        for _ in 0..count {
            e.vcall(display, 0, &args![0u32]);
            display = display.wrapping_add(DISPLAY_SIZE);
        }
    }
    e.mem.set_u32(me + 0x30, 0);
    let capacity = e.mem.u32(me + 0x34);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(me + 0x2c);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_shl(7)],
        );
    }
    e.mem.set_u32(me + 0x2c, 0);
    e.mem.set_u32(me + 0x34, 0x8000_0000);
    e.mem.set_u32(listener, VTABLE_LISTENER_BASE);
    typed_call!(
        FAMILY,
        0x00dd_cc60,
        crate::havok::dispatch_ops::hkpworldviewerbase::destructor_detaches_from_the_context(
            e, this
        )
    );
}
