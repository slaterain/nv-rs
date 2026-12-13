use engine_core::prelude::*;
fn raise_end(e: &mut Engine, this: Ptr) {
    let position = e.mem.u32(this.addr() + 8) as i32;
    let end = e.mem.u32(this.addr() + 0xc) as i32;
    let larger = if position > end { position } else { end };
    e.mem.set_u32(this.addr() + 0xc, larger as u32);
}
const OFFSET_ONLY_WRITER_VTABLE: u32 = 0x010e_a388;
// Typed from 00e02e70
pub fn hk_offset_only_stream_writer_write(
    e: &mut Engine,
    this: Ptr,
    _unused_1: Ptr,
    length: u32,
) -> u32 {
    let position = e.mem.u32(this.addr() + 8).wrapping_add(length);
    e.mem.set_u32(this.addr() + 8, position);
    raise_end(e, this);
    length
}

// Typed from 00e02e90
pub fn hk_offset_only_stream_writer_seek(e: &mut Engine, this: Ptr, offset: u32, mode: u32) -> u32 {
    match mode {
        0 => e.mem.set_u32(this.addr() + 8, offset),
        1 => {
            let position = e.mem.u32(this.addr() + 8);
            e.mem
                .set_u32(this.addr() + 8, position.wrapping_add(offset));
        }
        2 => {
            let end = e.mem.u32(this.addr() + 0xc);
            e.mem.set_u32(this.addr() + 8, end.wrapping_sub(offset));
        }
        _ => {}
    }
    raise_end(e, this);
    0
}

// Typed from 00e02ef0
pub fn hk_offset_only_stream_writer_constructor(e: &mut Engine, this: Ptr) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OFFSET_ONLY_WRITER_VTABLE);
    e.mem.set_u32(this.addr() + 8, 0);
    e.mem.set_u32(this.addr() + 0xc, 0);
    this
}
