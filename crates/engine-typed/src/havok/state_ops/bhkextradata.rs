use engine_core::prelude::*;
const BASE_SAVE_BINARY: u32 = 0x00a7_b2c0;
fn stream_transfer(
    e: &mut Engine,
    object: u32,
    function_offset: u32,
    buffer: u32,
    size: u32,
    length: Option<u32>,
    flag: u32,
) {
    let function = e.mem.u32(object + function_offset);
    let moved = match length {
        Some(initial) => e.with_stack(4, |e, cell| {
            e.mem.set_u32(cell.addr(), initial);
            e.call(function, &args![object, buffer, size, cell, flag])
                .u32()
        }),
        None => e
            .call(function, &args![object, buffer, size, 0u32, flag])
            .u32(),
    };
    let position = e.mem.u32(object + 4);
    e.mem.set_u32(object + 4, position.wrapping_add(moved));
}
// Typed from 00cc1ad0
pub fn bhk_extra_data_save_binary(e: &mut Engine, this: Ptr, stream: u32) {
    e.call(BASE_SAVE_BINARY, &args![this, stream]);
    let count = e.mem.u32(this.addr() + 0x1c);
    let writer = e.mem.u32(stream + 0x250);
    e.with_stack(4, |e, buffer| {
        e.mem.set_u32(buffer.addr(), count);
        stream_transfer(e, writer, 0xc, buffer.addr(), 4, Some(4), 1);
    });
    let mut index = 0;
    while index < count {
        let data = e.mem.u32(this.addr() + 0x10);
        let object = e.mem.u32(data.wrapping_add(index * 4));
        if object != 0 {
            e.vcall(stream, 0x30, &args![object]);
        }
        index += 1;
    }
}
