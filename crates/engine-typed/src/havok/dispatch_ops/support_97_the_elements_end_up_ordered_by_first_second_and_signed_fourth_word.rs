use engine_core::prelude::*;
fn element_below(e: &Engine, address: u32, pivot_keys: (u32, u32), pivot_word: u32) -> bool {
    let object = e.mem.u32(address);
    let (first, second) = key_words(e, object);
    if first != pivot_keys.0 {
        return first < pivot_keys.0;
    }
    if second != pivot_keys.1 {
        return second < pivot_keys.1;
    }
    (e.mem.u32(address + 0xc) as i32) < (pivot_word as i32)
}
fn key_words(e: &Engine, object: u32) -> (u32, u32) {
    let first = e.mem.u32(e.mem.u32(object + 0x58) + 0xd4);
    let second = e.mem.u32(e.mem.u32(object + 0x5c) + 0xd4);
    (first, second)
}
fn pivot_below(e: &Engine, address: u32, pivot_keys: (u32, u32), pivot_word: u32) -> bool {
    let object = e.mem.u32(address);
    let (first, second) = key_words(e, object);
    if first != pivot_keys.0 {
        return pivot_keys.0 < first;
    }
    if second != pivot_keys.1 {
        return pivot_keys.1 < second;
    }
    (pivot_word as i32) < (e.mem.u32(address + 0xc) as i32)
}
// Typed from 00d9ec40
pub fn the_elements_end_up_ordered_by_first_second_and_signed_fourth_word(
    e: &mut Engine,
    data: u32,
    first: i32,
    last: i32,
    extra: u32,
) {
    visit_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word(
        e, data, first, last, extra,
    )
}

#[allow(clippy::only_used_in_recursion)] // Forward the complete argument list to child calls.
fn visit_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word(
    e: &mut Engine,
    data: u32,
    first: i32,
    last: i32,
    extra: u32,
) {
    let mut first = first;
    loop {
        let mut left = first;
        let mut right = last;
        let middle = (first.wrapping_add(last) >> 1).wrapping_shl(4) as u32;
        let pivot_at = middle.wrapping_add(data);
        let pivot_words: [u32; 4] = std::array::from_fn(|i| {
            e.mem
                .u32(pivot_at + 4 * u32::try_from(i).expect("index fits in a game word"))
        });
        loop {
            let pivot_keys = key_words(e, pivot_words[0]);
            let mut element = (left as u32).wrapping_shl(4).wrapping_add(data);
            while element_below(e, element, pivot_keys, pivot_words[3]) {
                left = left.wrapping_add(1);
                element = element.wrapping_add(0x10);
            }
            let mut element = (right as u32).wrapping_shl(4).wrapping_add(data);
            while pivot_below(e, element, pivot_keys, pivot_words[3]) {
                right = right.wrapping_sub(1);
                element = element.wrapping_sub(0x10);
            }
            if right < left {
                break;
            }
            if right != left {
                let high = (right as u32).wrapping_shl(4).wrapping_add(data);
                let low = (left as u32).wrapping_shl(4).wrapping_add(data);
                let held: [u32; 4] = std::array::from_fn(|i| {
                    e.mem
                        .u32(high + 4 * u32::try_from(i).expect("index fits in a game word"))
                });
                for i in 0..4u32 {
                    let word = e.mem.u32(low + 4 * i);
                    e.mem.set_u32(high + 4 * i, word);
                }
                for (i, word) in held.iter().enumerate() {
                    e.mem.set_u32(
                        low + 4 * u32::try_from(i).expect("index fits in a game word"),
                        *word,
                    );
                }
            }
            right = right.wrapping_sub(1);
            left = left.wrapping_add(1);
            if left > right {
                break;
            }
        }
        if first < right {
            visit_the_elements_end_up_ordered_by_first_second_and_signed_fourth_word(
                e, data, first, right, extra,
            );
        }
        if left < last {
            first = left;
        } else {
            return;
        }
    }
}
