use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00dffca0
pub fn destruct(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    for array in [0x20, 0x14, 0x8] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(this + array + 8);
        e.mem.set_u32(this + array + 4, 0);
        if (capacity as i32) >= 0 {
            let data = e.mem.u32(this + array);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
            );
        }
        e.mem.set_u32(this + array, 0);
        e.mem.set_u32(this + array + 8, 0x8000_0000);
    }
    e.mem.set_u32(this, 0x0102_e388);
}
