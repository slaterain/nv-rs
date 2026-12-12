use engine_core::prelude::*;
fn set_reference(e: &mut Engine, this: Ptr, offset: u32, value: Ptr) {
    if value.addr() != 0 {
        e.call(ADD_REFERENCE, &args![value]);
    }
    let old = e.mem.u32(this.addr() + offset);
    if old != 0 {
        e.call(REMOVE_REFERENCE, &args![old]);
    }
    e.mem.set_u32(this.addr() + offset, value.addr());
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e04eb0
pub fn setters_add_the_new_reference_before_removing_the_old_one_1(
    e: &mut Engine,
    this: Ptr,
    value: Ptr,
) {
    set_reference(e, this, 0x10, value);
}

// Typed from 00e04ee0
pub fn setters_add_the_new_reference_before_removing_the_old_one_2(
    e: &mut Engine,
    this: Ptr,
    value: Ptr,
) {
    set_reference(e, this, 0x14, value);
}
