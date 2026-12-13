use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e00000
pub fn frees_owned_arrays_and_resets_both(e: &mut Engine, this: Ptr) {
    let me = this.addr();
    for (data_at, element_shift) in [(0x2cu32, 2u32), (0x20, 4)] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(me + data_at + 8);
        e.mem.set_u32(me + data_at + 4, 0);
        if (flags as i32) >= 0 {
            let data = e.mem.u32(me + data_at);
            let bytes = (flags & 0x3fff_ffff) << element_shift;
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(me + data_at, 0);
        e.mem.set_u32(me + data_at + 8, 0x8000_0000);
    }
    e.mem.set_u32(me, 0x0102_e388);
}
