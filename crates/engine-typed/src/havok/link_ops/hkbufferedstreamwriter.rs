use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const VTABLE: u32 = 0x010c_e448;
// Typed from 00d27520
pub fn hk_buffered_stream_writer_destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    e.mem.set_u32(t, VTABLE);
    typed_call!(
        FAMILY,
        0x00d2_72e0,
        crate::havok::service_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_flush(e, this)
    );
    let stream = e.mem.u32(t + 8);
    if stream != 0 {
        e.call(REMOVE_REFERENCE, &args![stream]);
    }
    if e.mem.u8(t + 0x18) != 0 {
        let buffer = e.mem.u32(t + 0xc);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c8_5660,
            crate::havok::state_ops::hkmemoryrouter::hk_memory_router_aligned_free(
                e, allocator, buffer
            )
        );
    }
    e.mem.set_u32(t, BASE_VTABLE);
}
