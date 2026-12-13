use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00dee6f0
pub fn a_new_pointer_gains_a_reference_and_the_old_one_loses_one(
    e: &mut Engine,
    this: Ptr,
    object: u32,
) {
    if object != 0 {
        e.call(ADD_REFERENCE, &args![object]);
    }
    let old = e.mem.u32(this.addr().wrapping_add(0x18));
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(this.addr().wrapping_add(0x18), object);
}
