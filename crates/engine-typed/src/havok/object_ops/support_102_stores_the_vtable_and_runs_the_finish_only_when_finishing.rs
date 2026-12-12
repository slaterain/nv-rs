use engine_core::prelude::*;

// Typed from 00dfb8b0
pub fn stores_the_vtable_and_runs_the_finish_only_when_finishing(
    e: &mut Engine,
    object: Ptr,
    finishing: u32,
) {
    if object.addr() == 0 {
        return;
    }
    e.mem.set_u32(object.addr(), 0x010d_e0ec);
    if finishing != 0 {
        e.call(0x00e3_1900, &args![object.addr()]);
    }
}
