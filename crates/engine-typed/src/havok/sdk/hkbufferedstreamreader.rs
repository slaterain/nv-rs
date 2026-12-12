use engine_core::prelude::*;
const MEM_COPY: u32 = 0x00cb_1260;
const SLOT_REFILL: u32 = 0x30;
// Typed from 00d2ba00
pub fn hk_buffered_stream_reader_read(e: &mut Engine, this: Ptr, buffer: u32, count: u32) -> u32 {
    let t = this.addr();
    let mut destination = buffer;
    let mut remaining = count as i32;
    let mut available = (e.mem.u32(t + 0x14) as i32).wrapping_sub(e.mem.u32(t + 0x10) as i32);
    while remaining > available {
        let source = e.mem.u32(t + 0xc).wrapping_add(e.mem.u32(t + 0x10));
        e.call(MEM_COPY, &args![destination, source, available as u32]);
        let position = e.mem.u32(t + 0x10).wrapping_add(available as u32);
        e.mem.set_u32(t + 0x10, position);
        destination = destination.wrapping_add(available as u32);
        remaining = remaining.wrapping_sub(available);
        if e.vcall(t, SLOT_REFILL, &args![]).u32() != 0 {
            return count.wrapping_sub(remaining as u32);
        }
        available = (e.mem.u32(t + 0x14) as i32).wrapping_sub(e.mem.u32(t + 0x10) as i32);
    }
    let source = e.mem.u32(t + 0xc).wrapping_add(e.mem.u32(t + 0x10));
    e.call(MEM_COPY, &args![destination, source, remaining as u32]);
    let position = e.mem.u32(t + 0x10).wrapping_add(remaining as u32);
    e.mem.set_u32(t + 0x10, position);
    count
}

// Typed from 00d2ba80
pub fn hk_buffered_stream_reader_skip(e: &mut Engine, this: Ptr, count: u32) -> u32 {
    let t = this.addr();
    let mut left = count as i32;
    let mut available = (e.mem.u32(t + 0x14) as i32).wrapping_sub(e.mem.u32(t + 0x10) as i32);
    if left > available {
        loop {
            left = left.wrapping_sub(available);
            if e.vcall(t, SLOT_REFILL, &args![]).u32() != 0 {
                return count.wrapping_sub(left as u32);
            }
            available = (e.mem.u32(t + 0x14) as i32).wrapping_sub(e.mem.u32(t + 0x10) as i32);
            if left <= available {
                break;
            }
        }
    }
    let position = e.mem.u32(t + 0x10).wrapping_add(left as u32);
    e.mem.set_u32(t + 0x10, position);
    count
}

// Typed from 00d2bad0
pub fn hk_buffered_stream_reader_is_ok(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let t = this.addr();
    let buffered = e.mem.u32(t + 0x10) != e.mem.u32(t + 0x14);
    let ok = buffered || {
        let stream = e.mem.u32(t + 8);
        // The local byte is at +3 of the exe's one-word frame.
        let byte = e.with_stack(4, |e, local| {
            let result = e.vcall(stream, 0xc, &args![local.addr() + 3]).u32();
            e.mem.u8(result)
        });
        byte != 0
    };
    e.mem.set_u8(out, u8::from(ok));
    out
}

// Typed from 00d2bb60
pub fn hk_buffered_stream_reader_seek_tell_supported(e: &mut Engine, this: Ptr, out: u32) -> u32 {
    let stream = e.mem.u32(this.addr() + 8);
    e.vcall(stream, 0x24, &args![out]);
    out
}

// Typed from 00d2bb80
pub fn hk_buffered_stream_reader_seek(e: &mut Engine, this: Ptr, offset: u32, whence: u32) -> u32 {
    let t = this.addr();
    e.mem.set_u32(t + 0x1c, 0xffff_ffff);
    e.mem.set_u32(t + 0x20, 0xffff_ffff);
    e.mem.set_u32(t + 0x10, 0);
    e.mem.set_u32(t + 0x14, 0);
    let stream = e.mem.u32(t + 8);
    e.vcall(stream, 0x28, &args![offset, whence]).u32()
}

// Typed from 00d2bba0
pub fn hk_buffered_stream_reader_tell(e: &mut Engine, this: Ptr) -> i32 {
    let t = this.addr();
    let stream = e.mem.u32(t + 8);
    let inner = e.vcall(stream, 0x2c, &args![]).i32();
    if inner < 0 {
        return -1;
    }
    (e.mem.u32(t + 0x10).wrapping_sub(e.mem.u32(t + 0x14)) as i32).wrapping_add(inner)
}
