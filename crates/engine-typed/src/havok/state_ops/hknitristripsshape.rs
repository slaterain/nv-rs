use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x010c_6fb0;
const OPERATOR_DELETE: u32 = 0x0040_1030;
// Typed from 00c9d890
pub fn hkp_shape_container_scalar_deleting_destructor(
    e: &mut Engine,
    this: u32,
    flags: u32,
) -> u32 {
    e.mem.set_u32(this, BASE_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
