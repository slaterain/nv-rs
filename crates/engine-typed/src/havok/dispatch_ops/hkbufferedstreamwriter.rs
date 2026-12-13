use engine_core::prelude::*;

// Typed from 00d27210
pub fn hk_buffered_stream_writer_flush_buffer(e: &mut Engine, this: Ptr) -> u32 {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    if stream == 0 {
        return 0;
    }
    let total = e.mem.u32(t + 0x10) as i32;
    let mut written: u32 = 0;
    if total > 0 {
        loop {
            let stream = e.mem.u32(t + 8);
            let buffer = e.mem.u32(t + 0xc).wrapping_add(written);
            let remaining = (total as u32).wrapping_sub(written);
            let count = e.vcall(stream, 0x10, &args![buffer, remaining]).u32();
            written = written.wrapping_add(count);
            if count == 0 {
                return written;
            }
            if written as i32 >= total {
                break;
            }
        }
    }
    e.mem.set_u32(t + 0x10, 0);
    written
}
