use super::stream_transfer;
use engine_core::prelude::*;
fn write_to_stream(e: &mut Engine, stream: u32, buffer: u32, size: u32, counted: bool) {
    let io = e.mem.u32(stream + 0x250);
    stream_transfer(e, io, 0xc, buffer, size, counted);
}

// Typed from 00cf09a0
pub fn writes_ten_words_skipping_the_fourth(e: &mut Engine, stream: u32, data: u32) {
    for offset in [0, 4, 8, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x24, 0x28] {
        write_to_stream(e, stream, data + offset, 4, true);
    }
}

// Typed from 00cf0cf0
pub fn bhk_stream_save_binary(e: &mut Engine, stream: u32, array: Ptr) -> u32 {
    e.with_stack(0x20, |e, cells| {
        let count_cell = cells.addr();
        let element = cells.addr() + 0x10;
        let count = e.mem.u32(array.addr() + 4);
        e.mem.set_u32(count_cell, count);
        write_to_stream(e, stream, count_cell, 4, true);
        let result = e.mem.u32(count_cell) << 4;
        let mut index = 0i32;
        while index < e.mem.i32(count_cell) {
            let data = e.mem.u32(array.addr());
            let bytes = e.mem.bytes(data + 0x10 * index as u32, 0x10);
            e.mem.write(element, &bytes);
            write_to_stream(e, stream, element, 0x10, true);
            index += 1;
        }
        result
    })
}

// Typed from 00cf0dc0
pub fn bhk_stream_save_binary_ov2(e: &mut Engine, stream: u32, object: u32) -> u32 {
    if object == 0 {
        return 0;
    }
    e.with_stack(0x20, |e, cells| {
        let size_cell = cells.addr();
        let offset_buffer = cells.addr() + 0x10;
        let size = e.mem.u32(object + 0x24);
        e.mem.set_u32(size_cell, size);
        write_to_stream(e, stream, size_cell, 4, true);
        let bytes = e.mem.bytes(object + 0x10, 0x10);
        e.mem.write(offset_buffer, &bytes);
        write_to_stream(e, stream, offset_buffer, 0x10, true);
        let size = e.mem.u32(size_cell);
        if size != 0 {
            let data = e.mem.u32(object + 0x20);
            let io = e.mem.u32(stream + 0x250);
            let function = e.mem.u32(io + 0xc);
            let done = e.with_stack(4, |e, slot| {
                e.mem.set_u32(slot.addr(), 1);
                e.call(function, &args![io, data, size, slot, 1u32]).u32()
            });
            let position = e.mem.u32(io + 4);
            e.mem.set_u32(io + 4, position.wrapping_add(done));
        }
        e.mem.u32(size_cell)
    })
}

// Typed from 00cf0e90
pub fn bhk_stream_save_binary_ov3(e: &mut Engine, stream: u32, array: Ptr) -> u32 {
    e.with_stack(0x10, |e, cells| {
        let count_cell = cells.addr();
        let word_cell = cells.addr() + 4;
        let count = e.mem.u32(array.addr() + 4);
        e.mem.set_u32(count_cell, count);
        write_to_stream(e, stream, count_cell, 4, true);
        let result = e.mem.u32(count_cell) << 2;
        let mut index = 0u32;
        while (index as i32) < e.mem.i32(count_cell) {
            let data = e.mem.u32(array.addr());
            let mut word = e.mem.u32(data + 4 * index);
            if e.mem.u8(stream + 0x1e4) != 1 {
                word = word.swap_bytes();
            }
            e.mem.set_u32(word_cell, word);
            write_to_stream(e, stream, word_cell, 4, true);
            index += 1;
        }
        result
    })
}
