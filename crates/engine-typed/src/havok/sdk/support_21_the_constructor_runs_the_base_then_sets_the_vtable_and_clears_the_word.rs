use engine_core::prelude::*;
const BASE_CONSTRUCT: u32 = 0x00a5_d3a0;
const VTABLE: u32 = 0x010c_5b54;
// Typed from 00c87c30
pub fn the_constructor_runs_the_base_then_sets_the_vtable_and_clears_the_word(
    e: &mut Engine,
    this: Ptr,
) -> u32 {
    let me = this.addr();
    e.call(BASE_CONSTRUCT, &args![this]);
    e.mem.set_u32(me, VTABLE);
    e.mem.set_u32(me + 8, 0);
    me
}
