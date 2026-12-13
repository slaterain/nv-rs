use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const VTABLE: u32 = 0x010c_e448;
const MEM_SET: u32 = 0x00cb_1280;
// Typed from 00d27300
pub fn hk_buffered_stream_writer_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    if stream != 0 {
        // The local byte is at +3 of the exe's one-word frame.
        let byte = e.with_stack(4, |e, local| {
            let result = e.vcall(stream, 0xc, &args![local.addr() + 3]).u32();
            e.mem.u8(result)
        });
        e.mem.set_u8(out, byte);
        return out;
    }
    let differs = e.mem.u32(t + 0x10) != e.mem.u32(t + 0x14);
    e.mem.set_u8(out, u8::from(differs));
    out
}

// Typed from 00d27340
pub fn hk_buffered_stream_writer_seek_tell_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let stream = e.mem.u32(this.addr() + 8);
    if stream != 0 {
        // The local byte is at +3 of the exe's one-word frame.
        let byte = e.with_stack(4, |e, local| {
            let result = e.vcall(stream, 0x18, &args![local.addr() + 3]).u32();
            e.mem.u8(result)
        });
        e.mem.set_u8(out, byte);
        return out;
    }
    e.mem.set_u8(out, 1);
    out
}

// Typed from 00d273f0
pub fn hk_buffered_stream_writer_tell(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    if stream == 0 {
        return e.mem.u32(t + 0x10) as i32;
    }
    let inner = e.vcall(stream, 0x20, &args![]).i32();
    if inner < 0 {
        return -1;
    }
    e.mem.u32(t + 0x10).wrapping_add(inner as u32) as i32
}

// Typed from 00d27420
pub fn hk_buffered_stream_writer_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    visitor: u32,
    _unused_2: u32,
) {
    let t = this.addr();
    let buffer = e.mem.u32(t + 0xc);
    let limit = e.mem.u32(t + 0x14);
    e.vcall(
        visitor,
        0x14,
        &args![1u32, 0x0108_0668u32, buffer, limit, 0u32],
    );
    let stream = e.mem.u32(t + 8);
    e.vcall(visitor, 0xc, &args![0x010c_e43cu32, stream, 0u32]);
}

// Typed from 00d27460
pub fn hk_buffered_stream_writer_hk_buffered_stream_writer(
    e: &mut Engine,
    this: Ptr,
    stream: u32,
    size: u32,
) -> Ptr {
    let t = this.addr();
    e.mem.set_u32(t + 8, stream);
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t, VTABLE);
    e.mem.set_u8(t + 0x18, 1);
    let stream = e.mem.u32(t + 8);
    if stream != 0 {
        e.call(ADD_REFERENCE, &args![stream]);
    }
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let buffer = typed_call!(
        FAMILY,
        0x00c8_5620,
        crate::havok::sdk::hkmemoryrouter::hk_memory_router_aligned_alloc(
            e, allocator, size, 0x40u32
        )
    );
    e.mem.set_u32(t + 0x14, size);
    e.mem.set_u32(t + 0xc, buffer);
    e.mem.set_u32(t + 0x10, 0);
    this
}

// Typed from 00d274c0
pub fn hk_buffered_stream_writer_hk_buffered_stream_writer_ov2(
    e: &mut Engine,
    this: Ptr,
    buffer: u32,
    size: u32,
    clear: u8,
) -> Ptr {
    let t = this.addr();
    e.mem.set_u16(t + 6, 1);
    e.mem.set_u32(t, 0x010c_e448);
    e.mem.set_u32(t + 8, 0);
    e.mem.set_u32(t + 0xc, buffer);
    e.mem.set_u32(t + 0x10, 0);
    let limit = if clear != 0 {
        size.wrapping_sub(1)
    } else {
        size
    };
    e.mem.set_u32(t + 0x14, limit);
    e.mem.set_u8(t + 0x18, 0);
    if clear != 0 {
        e.call(MEM_SET, &args![buffer, 0u32, size]);
    }
    this
}
