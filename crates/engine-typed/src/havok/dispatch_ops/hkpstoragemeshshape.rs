use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d4bc00
pub fn the_base_destructor_frees_the_arrays_that_own_their_storage(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    e.mem.set_u32(base, 0x010d_052c);
    for (size, element) in [
        (0x48u32, 2u32),
        (0x3c, 4),
        (0x30, 1),
        (0x24, 4),
        (0x18, 2),
        (0xc, 4),
    ] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let capacity = e.mem.u32(base + size + 4);
        e.mem.set_u32(base + size, 0);
        if capacity & 0x8000_0000 == 0 {
            let data = e.mem.u32(base + size - 4);
            e.vcall(
                allocator,
                0x10,
                &args![data, (capacity & 0x3fff_ffff).wrapping_mul(element)],
            );
        }
        e.mem.set_u32(base + size - 4, 0);
        e.mem.set_u32(base + size + 4, 0x8000_0000);
    }
    e.mem.set_u32(base, 0x0102_e388);
}
