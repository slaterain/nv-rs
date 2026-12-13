use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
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
fn release_field(e: &mut Engine, field: u32) {
    let object = e.mem.u32(field);
    if object != 0 {
        e.call(REMOVE_REFERENCE, &args![object]);
    }
    e.mem.set_u32(field, 0);
}
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
// Typed from 00e01b30
pub fn hkx_skin_binding_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let allocator = router_allocator(e);
    clear_array(e, allocator, base + 0x18, base + 0x1c, base + 0x20, 64);
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x10);
    let mut entry = e.mem.u32(base + 0xc);
    let mut left = count;
    while left > 0 {
        e.call(STRING_PTR_DESTRUCT, &args![entry]);
        entry = entry.wrapping_add(4);
        left -= 1;
    }
    clear_array(e, allocator, base + 0xc, base + 0x10, base + 0x14, 4);
    release_field(e, base + 8);
    e.mem.set_u32(base, BASE_VTABLE);
}
