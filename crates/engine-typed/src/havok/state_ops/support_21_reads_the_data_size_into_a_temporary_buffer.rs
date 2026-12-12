use engine_core::prelude::*;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const READ_FUNCTION: u32 = 8;
const SIZE_SLOT: u32 = 0xa8;
const STREAM_READER: u32 = 0x24c;
const MEMORY_MANAGER: u32 = 0x011f_6238;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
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
// Typed from 00ccc2f0
pub fn reads_the_data_size_into_a_temporary_buffer(e: &mut Engine, this: u32, stream: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let size = e.vcall(this, SIZE_SLOT, &args![]).u32();
    let buffer = e
        .call(MEMORY_MANAGER_ALLOCATE, &args![MEMORY_MANAGER, size])
        .u32();
    let reader = e.mem.u32(stream + STREAM_READER);
    stream_transfer(e, reader, READ_FUNCTION, buffer, size, None, 0);
    e.call(MEMORY_DEALLOCATE, &args![MEMORY_MANAGER, buffer]);
    e.mem.set_u32(word, saved);
    size
}
