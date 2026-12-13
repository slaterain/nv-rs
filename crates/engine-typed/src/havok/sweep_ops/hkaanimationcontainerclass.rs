use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
fn release_reference_array(e: &mut Engine, array: u32) {
    let alloc = allocator(e);
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    for index in 0..count.max(0) as u32 {
        let slot = data.wrapping_add(4 * index);
        let object = e.mem.u32(slot);
        if object != 0 {
            e.call(REMOVE_REFERENCE, &args![object]);
        }
        e.mem.set_u32(slot, 0);
    }
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(array);
        e.vcall(
            alloc,
            0x10,
            &args![data, (capacity & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
// Typed from 00dfe720
pub fn container_destructor_releases_the_five_arrays_in_order(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    for offset in [0x38, 0x2c, 0x20, 0x14, 0x8] {
        release_reference_array(e, me + offset);
    }
    e.mem.set_u32(me, BASE_VTABLE);
}
