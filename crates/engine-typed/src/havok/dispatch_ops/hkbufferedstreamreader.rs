use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_MOVE: u32 = 0x00cb_1270;
// Typed from 00d2b900
pub fn hk_buffered_stream_reader_prepare_buffer_for_refill(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    let mark = e.mem.u32(t + 0x1c) as i32;
    if mark < 0 {
        e.mem.set_u32(t + 0x10, 0);
        e.mem.set_u32(t + 0x14, 0);
        return;
    }
    let since_mark = (e.mem.u32(t + 0x10) as i32).wrapping_sub(mark);
    if since_mark > e.mem.u32(t + 0x20) as i32 {
        e.mem.set_u32(t + 0x10, 0);
        e.mem.set_u32(t + 0x14, 0);
        e.mem.set_u32(t + 0x1c, 0xffff_ffff);
        e.mem.set_u32(t + 0x20, 0xffff_ffff);
        return;
    }
    if mark > 0 {
        let remainder = since_mark % 0x200;
        let padding = if remainder != 0 { 0x200 - remainder } else { 0 };
        let buffer = e.mem.u32(t + 0xc);
        e.call(
            MEM_MOVE,
            &args![
                buffer.wrapping_add(padding as u32),
                (mark as u32).wrapping_add(buffer),
                since_mark as u32
            ],
        );
        let blocks = since_mark / 0x200 + i32::from(remainder != 0);
        let end = (blocks << 9) as u32;
        e.mem.set_u32(t + 0x1c, padding as u32);
        e.mem.set_u32(t + 0x10, end);
        e.mem.set_u32(t + 0x14, end);
    }
}

// Typed from 00d2bbd0
pub fn construct_buffer(e: &mut Engine, this: Ptr, size: u32) -> Ptr {
    let t = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = typed_call!(
        FAMILY,
        0x00c8_5620,
        crate::havok::sdk::hkmemoryrouter::hk_memory_router_aligned_alloc(
            e, allocator, size, 0x40u32
        )
    );
    e.mem.set_u32(t, block);
    e.mem.set_u32(t + 4, 0);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, size);
    e.mem.set_u32(t + 0x10, 0xffff_ffff);
    e.mem.set_u32(t + 0x14, 0xffff_ffff);
    this
}

// Typed from 00d2bc10
pub fn destruct_buffer(e: &mut Engine, this: Ptr) {
    let block = e.mem.u32(this.addr());
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    typed_call!(
        FAMILY,
        0x00c8_5660,
        crate::havok::state_ops::hkmemoryrouter::hk_memory_router_aligned_free(e, allocator, block)
    );
}
