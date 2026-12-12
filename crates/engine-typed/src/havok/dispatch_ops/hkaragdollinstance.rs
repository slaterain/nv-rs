use engine_core::prelude::*;
const VTABLE: u32 = 0x010c_b830;
// Typed from 00ce25f0
pub fn the_small_constructor_only_sets_the_vtable(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), VTABLE);
    this
}
