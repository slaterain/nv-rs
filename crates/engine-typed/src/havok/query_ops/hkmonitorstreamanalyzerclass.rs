use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
// Typed from 00dfdfe0
pub fn hk_monitor_stream_color_table_destruct(e: &mut Engine, this: Ptr) {
    let at = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let count = e.mem.i32(at + 0xc);
    let mut entry = e.mem.u32(at + 8);
    for _ in 0..count.max(0) {
        typed_call!(
            FAMILY,
            0x00cb_0c00,
            crate::havok::link_ops::hkstringptr::hk_string_ptr_dtor(e, Ptr::new(entry))
        );
        entry = entry.wrapping_add(8);
    }
    e.mem.set_u32(at + 0xc, 0);
    let capacity = e.mem.u32(at + 0x10);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(at + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_shl(3)],
        );
    }
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u32(at + 0x10, 0x8000_0000);
    e.mem.set_u32(at, BASE_VTABLE);
}
