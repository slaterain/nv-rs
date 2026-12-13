use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VISUAL_DEBUGGER_VTABLE: u32 = 0x010c_b100;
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
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00cd1970
pub fn hk_visual_debugger_destructor(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, VISUAL_DEBUGGER_VTABLE);
    e.call(0x00cd_11a0, &args![this]);
    let mut index = 0i32;
    while index < e.mem.i32(base + 0x20) {
        let process = e.mem.u32(
            e.mem
                .u32(base + 0x1c)
                .wrapping_add((index as u32).wrapping_mul(4)),
        );
        e.vcall(process, 8, &args![0u32]);
        index += 1;
    }
    let count = e.mem.i32(base + 0x54);
    let mut name = e.mem.u32(base + 0x50);
    let mut left = count;
    while left > 0 {
        typed_call!(
            FAMILY,
            0x00cb_0c00,
            crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(name))
        );
        name = name.wrapping_add(4);
        left -= 1;
    }
    e.mem.set_u32(base + 0x54, 0);
    let reference = e.mem.u32(base + 0x4c);
    if reference != 0 {
        e.call(REMOVE_REFERENCE, &args![reference]);
    }
    let allocator = router_allocator(e);
    let count = e.mem.i32(base + 0x54);
    let mut name = e.mem.u32(base + 0x50);
    let mut left = count;
    while left > 0 {
        typed_call!(
            FAMILY,
            0x00cb_0c00,
            crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(name))
        );
        name = name.wrapping_add(4);
        left -= 1;
    }
    clear_array(e, allocator, base + 0x50, base + 0x54, base + 0x58, 4);
    for (data, size, capacity, entry) in [
        (0x40u32, 0x44u32, 0x48u32, 4u32),
        (0x34, 0x38, 0x3c, 4),
        (0x28, 0x2c, 0x30, 12),
        (0x1c, 0x20, 0x24, 4),
        (0x10, 0x14, 0x18, 8),
    ] {
        let allocator = router_allocator(e);
        clear_array(
            e,
            allocator,
            base + data,
            base + size,
            base + capacity,
            entry,
        );
    }
    e.mem.set_u32(base, BASE_VTABLE);
}
