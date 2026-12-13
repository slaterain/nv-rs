use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const WRITER_VTABLE: u32 = 0x010c_f734;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d46c30
pub fn destructor(e: &mut Engine, this: Ptr) {
    let w = this.addr();
    e.mem.set_u32(w, WRITER_VTABLE);
    if e.mem.u32(w + 0x10) == 1 {
        let track = e.mem.u32(w + 8);
        if track != 0 {
            typed_call!(
                FAMILY,
                0x00d4_6be0,
                crate::havok::manifold_ops::hkarraystreamwriter::destructor(e, Ptr::new(track))
            );
            let allocator = router_allocator(e);
            e.vcall(allocator, 8, &args![track, 0x14u32]);
        }
    }
    e.mem.set_u32(w, BASE_VTABLE);
}
