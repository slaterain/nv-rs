use engine_core::prelude::*;
const BASE_VTABLE: u32 = 0x0102_e388;
const OARCHIVE_VTABLE: u32 = 0x010d_14f8;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
const MEMORY_COPY: u32 = 0x00cb_1260;
const TAIL_MASK: i32 = 0x8000_01ff_u32 as i32;
fn swap_elements(e: &mut Engine, buffer: u32, size: i32, count: i32) {
    if !matches!(size, 2 | 4 | 8) {
        return;
    }
    let size = size as u32;
    for element in 0..count.max(0) as u32 {
        let base = buffer + element * size;
        for lane in 0..size / 2 {
            let low = e.mem.u8(base + lane);
            let high = e.mem.u8(base + size - 1 - lane);
            e.mem.set_u8(base + lane, high);
            e.mem.set_u8(base + size - 1 - lane, low);
        }
    }
}
const ADD_REFERENCE: u32 = 0x00c9_0510;
// Typed from 00d60590
pub fn hk_oarchive_destructor(e: &mut Engine, this: Ptr) {
    let writer = e.mem.u32(this.addr() + 8);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.call(REMOVE_REFERENCE, &args![writer]);
    e.mem.set_u32(this.addr(), BASE_VTABLE);
}

// Typed from 00d60600
pub fn hk_oarchive_write_array_generic(
    e: &mut Engine,
    this: Ptr,
    data: Ptr,
    size: i32,
    count: i32,
) {
    let writer = e.mem.u32(this.addr() + 8);
    if e.mem.u8(this.addr() + 0xc) == 0 {
        e.vcall(writer, 0x10, &args![data, size.wrapping_mul(count)]);
        return;
    }
    let mut chunk_bytes: i32 = 0x200;
    let mut chunk_count: i32 = 0x200 / size;
    let mut remaining = size.wrapping_mul(count);
    let mut tail_bytes = remaining & TAIL_MASK;
    if tail_bytes < 0 {
        tail_bytes = ((tail_bytes - 1) | 0xffff_fe00_u32 as i32).wrapping_add(1);
    }
    let tail_count = tail_bytes / size;
    let mut source = data.addr();
    while remaining > 0 {
        if remaining < 0x200 {
            chunk_count = tail_count;
            chunk_bytes = tail_bytes;
        }
        e.with_stack(0x200, |e, buffer| {
            e.call(MEMORY_COPY, &args![buffer, source, chunk_bytes]);
            swap_elements(e, buffer.addr(), size, chunk_count);
            e.vcall(writer, 0x10, &args![buffer, chunk_bytes]);
        });
        source = source.wrapping_add(chunk_bytes as u32);
        remaining = remaining.wrapping_sub(chunk_bytes);
    }
}

// Typed from 00d607b0
pub fn hk_oarchive_write_raw(e: &mut Engine, this: Ptr, buffer: Ptr, length: u32) -> u32 {
    let writer = e.mem.u32(this.addr() + 8);
    e.vcall(writer, 0x10, &args![buffer, length]).u32()
}

// Typed from 00d60830
pub fn hk_oarchive_constructor(e: &mut Engine, this: Ptr, writer: Ptr, swap: u8) -> Ptr {
    e.mem.set_u16(this.addr() + 6, 1);
    e.mem.set_u32(this.addr(), OARCHIVE_VTABLE);
    e.mem.set_u32(this.addr() + 8, writer.addr());
    e.mem.set_u8(this.addr() + 0xc, swap);
    e.call(ADD_REFERENCE, &args![writer]);
    this
}
