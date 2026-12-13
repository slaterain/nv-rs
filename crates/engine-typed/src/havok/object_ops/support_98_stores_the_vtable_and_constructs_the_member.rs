use engine_core::prelude::*;

// Typed from 00db7c20
pub fn stores_the_vtable_and_constructs_the_member(e: &mut Engine, object: Ptr, extra: u32) {
    if object.is_null() {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010c_ce28);
    e.call(0x00cb_0a70, &args![object.addr() + 0x38, extra]);
}
