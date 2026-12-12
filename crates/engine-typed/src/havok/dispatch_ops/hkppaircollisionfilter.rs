use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const EMPTY_CALL: u32 = 0x00a2_9680;
const FINAL_VTABLES: [(u32, u32); 5] = [
    (0x14, 0x010c_3b8c),
    (0x10, 0x010c_3bac),
    (0x0c, 0x010c_3b98),
    (0x08, 0x010c_3b80),
    (0x00, 0x0102_e388),
];
const MAP: u32 = 0x30;
const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1e40;
const REFERENCED: u32 = 0x3c;
const RELEASE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLES: [(u32, u32); 5] = [
    (0x00, 0x010d_a0c8),
    (0x08, 0x010d_a0bc),
    (0x0c, 0x010d_a0a8),
    (0x10, 0x010d_a09c),
    (0x14, 0x010d_a090),
];
// Typed from 00def160
pub fn a_null_object_is_neither_referenced_nor_released(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    let referenced = e.mem.u32(me + REFERENCED);
    for (offset, vtable) in VTABLES {
        e.mem.set_u32(me + offset, vtable);
    }
    if referenced != 0 {
        e.call(RELEASE_REFERENCE, &args![referenced]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.call(MAP_CLEAR_AND_DEALLOCATE, &args![me + MAP, allocator]);
    e.call(EMPTY_CALL, &args![me + MAP]);
    for (offset, vtable) in FINAL_VTABLES {
        e.mem.set_u32(me + offset, vtable);
    }
}
