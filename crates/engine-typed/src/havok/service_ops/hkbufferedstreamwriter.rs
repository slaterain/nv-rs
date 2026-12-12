use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_COPY: u32 = 0x00cb_1260;
// Typed from 00d27260
pub fn hk_buffered_stream_writer_write(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> u32 {
    let t = this.addr();
    let mut source = buffer;
    let mut remaining = count as i32;
    let mut space = (e.mem.u32(t + 0x14) as i32).wrapping_sub(e.mem.u32(t + 0x10) as i32);
    while remaining > space {
        let destination = e.mem.u32(t + 0x10).wrapping_add(e.mem.u32(t + 0xc));
        e.call(MEM_COPY, &args![destination, source, space as u32]);
        let position = e.mem.u32(t + 0x10).wrapping_add(space as u32);
        e.mem.set_u32(t + 0x10, position);
        source = source.wrapping_add(space as u32);
        remaining = remaining.wrapping_sub(space);
        if typed_call!(FAMILY,0x00d2_7210, crate::havok::dispatch_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_flush_buffer(e, this)) != position {
            return count.wrapping_sub(remaining as u32);
        }
        space = (e.mem.u32(t + 0x14) as i32).wrapping_sub(e.mem.u32(t + 0x10) as i32);
    }
    let destination = e.mem.u32(t + 0xc).wrapping_add(e.mem.u32(t + 0x10));
    e.call(MEM_COPY, &args![destination, source, remaining as u32]);
    let position = e.mem.u32(t + 0x10).wrapping_add(remaining as u32);
    e.mem.set_u32(t + 0x10, position);
    count
}

// Typed from 00d272e0
pub fn hk_buffered_stream_writer_flush(e: &mut Engine, this: Ptr) -> u32 {
    let flushed = typed_call!(
        FAMILY,
        0x00d2_7210,
        crate::havok::dispatch_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_flush_buffer(
            e, this
        )
    );
    let stream = e.mem.u32(this.addr() + 8);
    if stream == 0 {
        return flushed;
    }
    e.vcall(stream, 0x14, &args![]).u32()
}

// Typed from 00d27380
pub fn hk_buffered_stream_writer_seek(e: &mut Engine, this: Ptr, offset: u32, mode: u32) -> u32 {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    if stream != 0 {
        typed_call!(FAMILY,0x00d2_7210, crate::havok::dispatch_ops::hkbufferedstreamwriter::hk_buffered_stream_writer_flush_buffer(e, this));
        let stream = e.mem.u32(t + 8);
        return e.vcall(stream, 0x1c, &args![offset, mode]).u32();
    }
    let position = e.mem.u32(t + 0x10);
    let mut target: i32 = match mode {
        0 => offset as i32,
        1 => position.wrapping_add(offset) as i32,
        2 => position.wrapping_sub(offset) as i32,
        _ => -1,
    };
    if target < 0 {
        e.mem.set_u32(t + 0x10, 0);
        return 1;
    }
    let limit = e.mem.u32(t + 0x14) as i32;
    let mut answer = 0;
    if target > limit {
        target = limit;
        answer = 1;
    }
    e.mem.set_u32(t + 0x10, target as u32);
    answer
}
