use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BASE_VTABLE: u32 = 0x0102_e388;
const BUFFER: u32 = 0x08;
const MEMORY_TYPE: u32 = 0x18;
const READER_VTABLE: u32 = 0x010e_a540;
// Typed from 00e05bb0
pub fn hk_memory_stream_reader_destructor(e: &mut Engine, this: Ptr) {
    let memory_type = e.mem.u32(this.addr() + MEMORY_TYPE);
    e.mem.set_u32(this.addr(), READER_VTABLE);
    if memory_type == 0 || memory_type == 1 {
        let block = e.mem.u32(this.addr() + BUFFER);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        typed_call!(
            FAMILY,
            0x00c8_56c0,
            crate::havok::object_ops::hkmemoryrouter::hk_memory_router_easy_free(
                e, allocator, block
            )
        );
    }
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}
