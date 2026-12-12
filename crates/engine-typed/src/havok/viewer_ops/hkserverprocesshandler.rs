use engine_core::prelude::*;
const PROCESS_VTABLE: u32 = 0x010d_1508;
fn small_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8, vtable: u32) -> Ptr {
    e.mem.set_u32(this.addr(), vtable);
    if flags & 1 != 0 {
        e.call(FREE, &args![this]);
    }
    this
}
const FREE: u32 = 0x0040_1030;
const PROCESS_HANDLER_VTABLE: u32 = 0x010d_1528;
// Typed from 00d60bb0
pub fn hk_process_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    small_deleting_destructor(e, this, flags, PROCESS_VTABLE)
}

// Typed from 00d60bd0
pub fn hk_process_handler_scalar_deleting_destructor(e: &mut Engine, this: Ptr, flags: u8) -> Ptr {
    small_deleting_destructor(e, this, flags, PROCESS_HANDLER_VTABLE)
}
