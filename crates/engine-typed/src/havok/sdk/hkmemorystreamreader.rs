use engine_core::prelude::*;
const POSITION: u32 = 0x0c;
const SIZE: u32 = 0x10;
const MARK: u32 = 0x14;
const BUFFER: u32 = 0x08;
const MEM_COPY: u32 = 0x00cb_1260;
fn stream_is_ok(e: &mut Engine, this: Ptr) -> bool {
    e.with_stack(4, |e, local| {
        let answer = e.vcall(this.addr(), 0xc, &args![local.addr() + 3]).u32();
        e.mem.u8(answer) != 0
    })
}
// Typed from 00e059a0
pub fn hk_memory_stream_reader_is_ok(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let position = e.mem.u32(this.addr() + POSITION);
    let past_the_end = e.mem.u32(this.addr() + SIZE).wrapping_add(1);
    e.mem.set_u8(out.addr(), u8::from(position != past_the_end));
    out
}

// Typed from 00e059c0
pub fn hk_memory_stream_reader_mark_supported(e: &mut Engine, this: Ptr, out: Ptr) -> Ptr {
    let size = e.mem.u32(this.addr() + SIZE);
    e.mem.set_u8(out.addr(), u8::from(size != 0));
    out
}

// Typed from 00e059e0
pub fn hk_memory_stream_reader_rewind_to_mark(e: &mut Engine, this: Ptr) -> u32 {
    let mark = e.mem.i32(this.addr() + MARK);
    if mark < 0 {
        return 1;
    }
    e.mem.set_i32(this.addr() + POSITION, mark);
    0
}

// Typed from 00e05a10
pub fn hk_memory_stream_reader_seek(e: &mut Engine, this: Ptr, offset: i32, whence: i32) -> u32 {
    let target = match whence {
        0 => offset,
        1 => e.mem.i32(this.addr() + POSITION).wrapping_add(offset),
        2 => e.mem.i32(this.addr() + SIZE).wrapping_sub(offset),
        _ => -1,
    };
    if target < 0 {
        e.mem.set_u32(this.addr() + POSITION, 0);
        return 1;
    }
    let size = e.mem.i32(this.addr() + SIZE);
    if target > size {
        e.mem.set_i32(this.addr() + POSITION, size);
        return 1;
    }
    e.mem.set_i32(this.addr() + POSITION, target);
    0
}

// Typed from 00e05a80
pub fn hk_memory_stream_reader_read(e: &mut Engine, this: Ptr, buffer: Ptr, count: i32) -> i32 {
    if !stream_is_ok(e, this) {
        return 0;
    }
    let position = e.mem.u32(this.addr() + POSITION);
    let left = e.mem.i32(this.addr() + SIZE).wrapping_sub(position as i32);
    let amount = count.min(left);
    let source = e.mem.u32(this.addr() + BUFFER).wrapping_add(position);
    e.call(MEM_COPY, &args![buffer, source, amount]);
    let advanced = e
        .mem
        .u32(this.addr() + POSITION)
        .wrapping_add(amount as u32);
    e.mem.set_u32(this.addr() + POSITION, advanced);
    if amount == 0 && count != 0 {
        let past_the_end = e.mem.u32(this.addr() + SIZE).wrapping_add(1);
        e.mem.set_u32(this.addr() + POSITION, past_the_end);
    }
    amount
}
