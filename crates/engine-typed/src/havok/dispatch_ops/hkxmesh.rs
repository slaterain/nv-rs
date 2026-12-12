use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const MESH_VTABLE: u32 = 0x010e_c1dc;
fn clear_array(
    e: &mut Engine,
    allocator: u32,
    data_field: u32,
    size_field: u32,
    capacity_field: u32,
    entry_size: u32,
) {
    let capacity = e.mem.u32(capacity_field);
    e.mem.set_u32(size_field, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(data_field);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(entry_size)],
        );
    }
    e.mem.set_u32(data_field, 0);
    e.mem.set_u32(capacity_field, 0x8000_0000);
}
fn release_references(e: &mut Engine, data: u32, count: i32) {
    let mut index = 0i32;
    while index < count {
        let slot = data.wrapping_add((index as u32).wrapping_mul(4));
        let object = e.mem.u32(slot);
        if object != 0 {
            e.call(REMOVE_REFERENCE, &args![object]);
        }
        e.mem.set_u32(slot, 0);
        index += 1;
    }
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e4ad10
pub fn the_two_reference_arrays_are_cleared_in_order(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, MESH_VTABLE);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x18);
    let data = e.mem.u32(base + 0x14);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x14, base + 0x18, base + 0x1c, 4);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0xc);
    let data = e.mem.u32(base + 8);
    release_references(e, data, count);
    clear_array(e, allocator, base + 8, base + 0xc, base + 0x10, 4);
    e.mem.set_u32(base, BASE_VTABLE);
}
