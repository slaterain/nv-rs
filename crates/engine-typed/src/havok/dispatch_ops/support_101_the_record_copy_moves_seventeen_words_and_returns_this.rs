use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const MEM_MOVE: u32 = 0x00d2_cc70;
// Typed from 00ddea00
pub fn the_record_copy_moves_seventeen_words_and_returns_this(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let words: Vec<u32> = (0..17)
        .map(|word| e.mem.u32(source.addr().wrapping_add(4 * word)))
        .collect();
    for (word, value) in words.iter().enumerate() {
        e.mem.set_u32(
            this.addr()
                .wrapping_add(4 * u32::try_from(word).expect("index fits in a game word")),
            *value,
        );
    }
    this
}

// Typed from 00ddeab0
pub fn splicing_replaces_elements_and_moves_the_tail(
    e: &mut Engine,
    this: Ptr,
    allocator: u32,
    index: i32,
    delete_count: i32,
    source: u32,
    insert_count: i32,
) {
    let array = this.addr();
    let size = e.mem.i32(array + 4);
    let new_size = size.wrapping_sub(delete_count).wrapping_add(insert_count);
    let tail = size.wrapping_sub(index).wrapping_sub(delete_count);
    let capacity = (e.mem.u32(array + 8) & 0x3fff_ffff) as i32;
    if capacity < new_size {
        let doubled = capacity.wrapping_add(capacity);
        let wanted = if new_size < doubled {
            doubled
        } else {
            new_size
        };
        typed_call!(
            FAMILY,
            0x00c9_08c0,
            crate::havok::world::reserve(
                e,
                Ptr::new(allocator),
                Ptr::new(array),
                wanted,
                0xcu32 as i32
            )
        );
    }
    let data = e.mem.u32(array);
    let bytes = (tail as u32).wrapping_mul(12);
    let destination = data.wrapping_add((index.wrapping_add(insert_count) as u32).wrapping_mul(12));
    let from = data.wrapping_add((index.wrapping_add(delete_count) as u32).wrapping_mul(12));
    e.call(MEM_MOVE, &args![destination, from, bytes]);
    let data = e.mem.u32(array);
    let mut slot = data.wrapping_add((index as u32).wrapping_mul(12));
    if insert_count > 0 {
        let distance = source.wrapping_sub(slot);
        for _ in 0..insert_count {
            if slot != 0 {
                for word in 0..3 {
                    let value = e
                        .mem
                        .u32(distance.wrapping_add(slot).wrapping_add(4 * word));
                    e.mem.set_u32(slot.wrapping_add(4 * word), value);
                }
            }
            slot = slot.wrapping_add(12);
        }
    }
    e.mem.set_i32(array + 4, new_size);
}
