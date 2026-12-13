use engine_core::prelude::*;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
// Typed from 00d47fa0
pub fn releases_the_object_and_destructs_both_strings(e: &mut Engine, object: Ptr) -> u32 {
    let this = object.addr();
    let referenced = e.mem.u32(this + 8);
    if referenced != 0 {
        e.call(RELEASE_REFERENCE, &args![referenced]);
    }
    e.mem.set_u32(this + 8, 0);
    e.call(STRING_PTR_DESTRUCT, &args![this + 4]);
    e.call(STRING_PTR_DESTRUCT, &args![this]).u32()
}
