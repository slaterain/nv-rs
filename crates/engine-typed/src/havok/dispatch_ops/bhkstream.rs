use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const FOURTH_LANE: u32 = 0x0101_1d78;
fn read_from_stream(e: &mut Engine, stream: u32, buffer: u32, size: u32, counted: bool) {
    let io = e.mem.u32(stream + 0x24c);
    stream_transfer(e, io, 8, buffer, size, counted);
}
fn stream_transfer(e: &mut Engine, io: u32, offset: u32, buffer: u32, size: u32, counted: bool) {
    let function = e.mem.u32(io + offset);
    let done = if counted {
        e.with_stack(4, |e, slot| {
            e.mem.set_u32(slot.addr(), size);
            e.call(function, &args![io, buffer, size, slot, 1u32]).u32()
        })
    } else {
        e.call(function, &args![io, buffer, size, 0u32, 0u32]).u32()
    };
    let position = e.mem.u32(io + 4);
    e.mem.set_u32(io + 4, position.wrapping_add(done));
}
fn reset_array(e: &mut Engine, array: u32, count: i32, size_shift: u32, element_size: u32) {
    let heap = allocator(e);
    let capacity_word = e.mem.u32(array + 8);
    e.mem.set_u32(array + 4, 0);
    if (capacity_word as i32) >= 0 {
        let data = e.mem.u32(array);
        let bytes = (capacity_word & 0x3fff_ffff) << size_shift;
        e.vcall(heap, 0x10, &args![data, bytes]);
    }
    e.mem.set_u32(array, 0);
    e.mem.set_u32(array + 8, 0x8000_0000);
    let heap = allocator(e);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < count {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if count < doubled { doubled } else { count };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(heap),
                Ptr::new(array),
                wanted,
                element_size as i32
            )
        );
    }
    e.mem.set_u32(array + 4, count as u32);
}
fn swap_four_words(e: &mut Engine, address: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(address + 4 * lane);
        e.mem.set_u32(address + 4 * lane, word.swap_bytes());
    }
}
fn allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
fn enter_scope(e: &mut Engine) -> (u32, u32) {
    let word = e.tls() + SCOPE_WORD;
    let saved = e.mem.u32(word);
    e.mem.set_u32(word, 0x10);
    (word, saved)
}
const SCOPE_WORD: u32 = 0x2b4;
// Typed from 00cf0b00
pub fn reads_three_vectors_and_stores_each_after_its_words(e: &mut Engine, stream: u32, dest: u32) {
    e.with_stack(0x10, |e, cells| {
        let cell = cells.addr();
        for (target, words) in [(dest, 3), (dest + 0x10, 4), (dest + 0x20, 3)] {
            for lane in 0..words {
                read_from_stream(e, stream, cell + 4 * lane, 4, true);
            }
            for lane in 0..words {
                let word = e.mem.u32(cell + 4 * lane);
                e.mem.set_u32(target + 4 * lane, word);
            }
            if words == 3 {
                let fourth = e.mem.u32(FOURTH_LANE);
                e.mem.set_u32(target + 0xc, fourth);
            }
        }
    });
}

// Typed from 00cf0f40
pub fn bhk_stream_load_binary(e: &mut Engine, stream: u32, array: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let count = e.with_stack(4, |e, cell| {
        read_from_stream(e, stream, cell.addr(), 4, true);
        e.mem.u32(cell.addr())
    });
    reset_array(e, array, count as i32, 4, 0x10);
    let result = count << 4;
    let mut offset = 0u32;
    for _ in 0..count {
        let data = e.mem.u32(array);
        read_from_stream(e, stream, data + offset, 0x10, false);
        if e.mem.u8(stream + 0x1e5) != 1 {
            let data = e.mem.u32(array);
            swap_four_words(e, data + offset);
        }
        offset = offset.wrapping_add(0x10);
    }
    e.mem.set_u32(word, saved);
    result
}

// Typed from 00cf10f0
pub fn bhk_stream_load_binary_ov2(e: &mut Engine, stream: u32, array: u32) -> u32 {
    let (word, saved) = enter_scope(e);
    let count = e.with_stack(4, |e, cell| {
        read_from_stream(e, stream, cell.addr(), 4, true);
        e.mem.i32(cell.addr())
    });
    reset_array(e, array, count, 2, 4);
    let result = (count as u32) << 2;
    let mut index = 0u32;
    while (index as i32) < count {
        let data = e.mem.u32(array);
        read_from_stream(e, stream, data + 4 * index, 4, true);
        index += 1;
    }
    e.mem.set_u32(word, saved);
    result
}
