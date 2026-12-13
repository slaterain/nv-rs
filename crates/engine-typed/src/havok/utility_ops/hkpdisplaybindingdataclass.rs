use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
fn release_pointer_array(e: &mut Engine, array: u32) {
    let allocator = allocator_of_router(e);
    let count = e.mem.i32(array + 4);
    let data = e.mem.u32(array);
    for index in 0..count.max(0) as u32 {
        release_slot(e, data + 4 * index);
    }
    let capacity = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if capacity as i32 >= 0 {
        let storage = e.mem.u32(array);
        e.vcall(
            allocator,
            0x10,
            &args![storage, (capacity & 0x3fff_ffff) * 4],
        );
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, EMPTY_CAPACITY);
}
fn release_slot(e: &mut Engine, address: u32) {
    let object = e.mem.u32(address);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(address, 0);
}
const EMPTY_CAPACITY: u32 = 0x8000_0000;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn allocator_of_router(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00dff6a0
pub fn destructor_releases_the_reference_and_the_array(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    release_slot(e, me + 0x14);
    release_pointer_array(e, me + 8);
    e.mem.set_u32(me, BASE_VTABLE);
}

// Typed from 00dff730
pub fn destructor_empties_both_arrays_and_keeps_borrowed_storage(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    release_pointer_array(e, me + 0x14);
    release_pointer_array(e, me + 8);
    e.mem.set_u32(me, BASE_VTABLE);
}
