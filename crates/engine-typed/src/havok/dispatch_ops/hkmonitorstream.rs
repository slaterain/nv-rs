use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MONITOR_STREAM_TLS_INDEX: u32 = 0x0126_835c;
const TLS_GET_VALUE: u32 = 0x00fd_f044;
const TLS_SET_VALUE: u32 = 0x00fd_f04c;
// Typed from 00cb0df0
pub fn hk_monitor_stream_quit(e: &mut Engine, stream: Ptr) {
    let index = e.global::<u32>(MONITOR_STREAM_TLS_INDEX);
    let block = e.call(TLS_GET_VALUE, &args![index]).u32();
    let start = e.mem.u32(stream.addr());
    if start != 0 && e.mem.u8(stream.addr() + 0x10) != 0 {
        let end = e.mem.u32(stream.addr() + 8);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x14);
        e.vcall(allocator, 0x10, &args![start, end.wrapping_sub(start)]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x14);
    e.vcall(allocator, 8, &args![block, 0x14u32]);
    let index = e.global::<u32>(MONITOR_STREAM_TLS_INDEX);
    e.call(TLS_SET_VALUE, &args![index, 0u32]);
}
