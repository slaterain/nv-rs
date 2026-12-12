use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn swap_bytes(e: &mut Engine, base: u32, first: i32, second: i32) {
    let first = first as u32;
    let second = second as u32;
    let held = e.mem.u8(base.wrapping_add(first));
    let other = e.mem.u8(base.wrapping_add(second));
    e.mem.set_u8(base.wrapping_add(first), other);
    e.mem.set_u8(base.wrapping_add(second), held);
}
// Typed from 00e05e20
pub fn the_first_swapper_hands_the_next_dwords_on(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    swap_bytes(e, block, 0x18, 0x1b);
    swap_bytes(e, block, 0x19, 0x1a);
    typed_call!(
        FAMILY,
        0x00e0_5de0,
        crate::havok::records::swap_four_words(e, Ptr::new(block.wrapping_add(0x20)))
    );
}

// Typed from 00e05e50
pub fn the_second_swapper_swaps_three_dwords_and_hands_the_next(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    for dword in [4, 8, 0xc] {
        swap_bytes(e, block, dword, dword + 3);
        swap_bytes(e, block, dword + 1, dword + 2);
    }
    typed_call!(
        FAMILY,
        0x00e0_5de0,
        crate::havok::records::swap_four_words(e, Ptr::new(block.wrapping_add(0x10)))
    );
}

// Typed from 00e05eb0
pub fn the_third_swapper_swaps_two_dwords(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    for dword in [4, 8] {
        swap_bytes(e, block, dword, dword + 3);
        swap_bytes(e, block, dword + 1, dword + 2);
    }
}

// Typed from 00e05ef0
pub fn the_word_and_dword_swapper_follows_the_word_count(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    if e.mem.u8(block + 0x21) != 0 {
        let mut index: i32 = 0;
        let mut at = block + 2;
        loop {
            swap_bytes(e, at, 0, 1);
            index += 1;
            at = at.wrapping_add(4);
            if index >= i32::from(e.mem.u8(block + 0x21)) {
                break;
            }
        }
    }
    let mut at = block + 0x33;
    for _ in 0..4 {
        swap_bytes(e, at, -3, 0);
        swap_bytes(e, at, -2, -1);
        at = at.wrapping_add(4);
    }
    swap_bytes(e, block, 0x24, 0x27);
    swap_bytes(e, block, 0x25, 0x26);
}

// Typed from 00e05f60
pub fn the_three_words_and_five_dwords_are_swapped(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    let mut at = block + 0xb;
    for index in 0..3 {
        swap_bytes(e, block, index * 2, index * 2 + 1);
        swap_bytes(e, at, -3, 0);
        swap_bytes(e, at, -2, -1);
        at = at.wrapping_add(4);
    }
    for dword in [0x14, 0x18] {
        swap_bytes(e, block, dword, dword + 3);
        swap_bytes(e, block, dword + 1, dword + 2);
    }
}

// Typed from 00e05fe0
pub fn four_words_are_swapped(e: &mut Engine, block: Ptr) {
    let block = block.addr();
    for index in 0..4 {
        swap_bytes(e, block, index * 2, index * 2 + 1);
    }
}
