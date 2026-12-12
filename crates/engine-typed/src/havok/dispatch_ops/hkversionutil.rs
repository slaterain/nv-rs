use engine_core::prelude::*;
const COPIER_CONSTRUCT: u32 = 0x00e0_3120;
const PACKFILE_COPIER_VTABLE: u32 = 0x010d_6acc;
// Typed from 00dc1040
pub fn the_copier_constructor_passes_a_zero_word_and_stores_its_vtable(
    e: &mut Engine,
    this: Ptr,
    first: u32,
    second: u32,
) -> Ptr {
    e.call(COPIER_CONSTRUCT, &args![this, first, second, 0u32]);
    e.mem.set_u32(this.addr(), PACKFILE_COPIER_VTABLE);
    this
}
