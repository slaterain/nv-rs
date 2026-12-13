use engine_core::prelude::*;

// Typed from 00dfb9d0
pub fn releases_the_held_pointer_and_clears_the_slot(e: &mut Engine, slot: Ptr) {
    let held = e.mem.u32(slot.addr());
    if held != 0 {
        e.call(0x00c9_05b0, &args![held]);
    }
    e.mem.set_u32(slot.addr(), 0);
}
