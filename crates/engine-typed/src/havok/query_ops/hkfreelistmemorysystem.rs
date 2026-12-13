use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const DELETE_CRITICAL_SECTION: u32 = 0x00fd_f058;
const BLOCK_SERVER_VTABLE: u32 = 0x010c_ad0c;
// Typed from 00cd0c50
pub fn hk_leak_detect_allocator_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    e.call(DELETE_CRITICAL_SECTION, &args![this.addr() + 0x18]);
    typed_call!(
        FAMILY,
        0x00cb_f1a0,
        crate::havok::fields::object_reset_word(e, this)
    );
    this
}

// Typed from 00d60540
pub fn hk_memory_block_server_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    _unused_1: u32,
) -> Ptr {
    e.mem.set_u32(this.addr(), BLOCK_SERVER_VTABLE);
    this
}
