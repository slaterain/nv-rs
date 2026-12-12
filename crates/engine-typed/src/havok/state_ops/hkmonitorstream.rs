use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
// Typed from 00cb0db0
pub fn hk_monitor_stream_init(e: &mut Engine) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    // hkMemoryRouter +0x14: the object whose slot +4 allocates.
    let allocator = e.mem.u32(router + 0x14);
    let block = e.vcall(allocator, 4, &args![0x14u32]).u32();
    let index = e.global::<u32>(MONITOR_STREAM_TLS_INDEX);
    e.call(TLS_SET_VALUE, &args![index, block]);
    e.mem.set_u8(block + 0x10, 0);
    e.mem.set_u32(block, 0);
    e.mem.set_u32(block + 8, 0);
    e.mem.set_u32(block + 4, 0);
    e.mem.set_u32(block + 0xc, 0);
}
