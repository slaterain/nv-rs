use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NODE_VTABLE: u32 = 0x010e_311c;
const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;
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
fn release_field_then_destroy_string(e: &mut Engine, reference_field: u32, string_field: u32) {
    release_field(e, reference_field);
    e.call(STRING_PTR_DESTRUCT, &args![string_field]);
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
fn release_field(e: &mut Engine, field: u32) {
    let object = e.mem.u32(field);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(field, 0);
}
// Typed from 00e3ed80
pub fn hkx_node_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, NODE_VTABLE);
    e.call(STRING_PTR_DESTRUCT, &args![base + 0x40]);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x38);
    let mut entry = e.mem.u32(base + 0x34).wrapping_add(4);
    let mut left = count;
    while left > 0 {
        e.call(STRING_PTR_DESTRUCT, &args![entry]);
        entry = entry.wrapping_add(8);
        left -= 1;
    }
    clear_array(e, allocator, base + 0x34, base + 0x38, base + 0x3c, 8);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x2c);
    let data = e.mem.u32(base + 0x28);
    release_references(e, data, count);
    clear_array(e, allocator, base + 0x28, base + 0x2c, base + 0x30, 4);
    let allocator = router_allocator(e);
    clear_array(e, allocator, base + 0x1c, base + 0x20, base + 0x24, 64);
    release_field_then_destroy_string(e, base + 0x18, base + 0x14);
    typed_call!(
        FAMILY,
        0x00e3_eaa0,
        crate::havok::dispatch_ops::hkxattributeholder::hkx_attribute_holder_destructor(e, this)
    );
}
