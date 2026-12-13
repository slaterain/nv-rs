use engine_core::prelude::*;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
// Typed from 00dd51d0
pub fn the_word_is_cleared_and_the_base_vtable_stored(e: &mut Engine, this: u32) {
    e.mem.set_u32(this + 8, 0);
    e.mem.set_u32(this, BASE_OBJECT_VTABLE);
}
