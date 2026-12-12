use engine_core::prelude::*;
const LISTENER_BASE_VTABLE: u32 = 0x010c_63bc;
const OPERATOR_DELETE: u32 = 0x0040_1030;
// Typed from 00d04300
pub fn mt_entity_entity_broad_phase_listener_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    e.mem.set_u32(this.addr(), LISTENER_BASE_VTABLE);
    if flags & 1 != 0 {
        e.call(OPERATOR_DELETE, &args![this]);
    }
    this
}
