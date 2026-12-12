use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00cb0e50
pub fn hk_monitor_stream_resize(e: &mut Engine, stream: Ptr, size: i32) {
    let start = e.mem.u32(stream.addr());
    let end = e.mem.u32(stream.addr() + 8);
    if size == end.wrapping_sub(start) as i32 {
        return;
    }
    if size <= 0 {
        typed_call!(
            FAMILY,
            0x00cb_0df0,
            crate::havok::dispatch_ops::hkmonitorstream::hk_monitor_stream_quit(e, stream)
        );
        return;
    }
    if start != 0 && e.mem.u8(stream.addr() + 0x10) != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x14);
        e.vcall(allocator, 0x10, &args![start, end.wrapping_sub(start)]);
    }
    e.mem.set_u8(stream.addr() + 0x10, 1);
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x14);
    let (block, granted) = e.with_stack(4, |e, requested| {
        e.mem.set_u32(requested.addr(), size as u32);
        let block = e.vcall(allocator, 0xc, &args![requested]).u32();
        (block, e.mem.u32(requested.addr()))
    });
    e.mem.set_u32(stream.addr(), block);
    e.mem.set_u32(stream.addr() + 4, block);
    let new_end = block.wrapping_add(granted);
    e.mem.set_u32(stream.addr() + 8, new_end);
    e.mem
        .set_u32(stream.addr() + 0xc, new_end.wrapping_sub(0x20));
}
