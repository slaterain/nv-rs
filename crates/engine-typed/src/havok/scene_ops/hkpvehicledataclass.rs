use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_OBJECT_VTABLE: u32 = 0x0102_e388;
fn release_array(e: &mut Engine, array: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element_size)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
// Typed from 00dfc150
pub fn both_arrays_are_freed_in_order_and_reset(e: &mut Engine, this: Ptr) {
    release_array(e, this.addr() + 0x98, 1);
    release_array(e, this.addr() + 0x8c, 40);
    e.mem.set_u32(this.addr(), BASE_OBJECT_VTABLE);
}
