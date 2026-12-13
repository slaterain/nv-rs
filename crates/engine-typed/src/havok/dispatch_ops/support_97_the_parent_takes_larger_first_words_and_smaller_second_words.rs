use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn higher(first: u16, second: u16) -> u16 {
    if first > second {
        first
    } else {
        second
    }
}
fn lower(first: u16, second: u16) -> u16 {
    if first < second {
        first
    } else {
        second
    }
}
// Typed from 00d9b450
pub fn the_parent_takes_larger_first_words_and_smaller_second_words(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    tag: u32,
    last: u32,
) {
    visit_the_parent_takes_larger_first_words_and_smaller_second_words(e, this, node, tag, last)
}

fn visit_the_parent_takes_larger_first_words_and_smaller_second_words(
    e: &mut Engine,
    this: Ptr,
    node: u32,
    tag: u32,
    last: u32,
) {
    let this = this.addr();
    e.mem.set_u16(
        node + 0x12,
        u16::from_le_bytes([last.to_le_bytes()[0], last.to_le_bytes()[1]]),
    );
    if e.mem.u16(node + 0x10) & 0x8000 != 0 {
        return;
    }
    let manager = this.wrapping_add(0x1c);
    let first_index = u32::from(e.mem.u16(node + 0xc));
    let first = typed_call!(
        FAMILY,
        0x00d9_a4d0,
        crate::havok::scalar::packed_record_address(e, Ptr::new(manager), first_index)
    );
    let second_index = u32::from(e.mem.u16(node + 0xe));
    let second = typed_call!(
        FAMILY,
        0x00d9_a4d0,
        crate::havok::scalar::packed_record_address(e, Ptr::new(manager), second_index)
    );
    let word = (e.mem.u16(first + 0x10) & 0x8000)
        | (u16::from_le_bytes([tag.to_le_bytes()[0], tag.to_le_bytes()[1]]));
    e.mem.set_u16(first + 0x10, word);
    let word = (e.mem.u16(second + 0x10) & 0x8000)
        | (u16::from_le_bytes([tag.to_le_bytes()[0], tag.to_le_bytes()[1]]));
    e.mem.set_u16(second + 0x10, word);
    let first_index = u32::from(e.mem.u16(node + 0xc));
    let second_index = u32::from(e.mem.u16(node + 0xe));
    visit_the_parent_takes_larger_first_words_and_smaller_second_words(
        e,
        Ptr::new(this),
        first,
        first_index,
        second_index,
    );
    let second_index = u32::from(e.mem.u16(node + 0xe));
    visit_the_parent_takes_larger_first_words_and_smaller_second_words(
        e,
        Ptr::new(this),
        second,
        second_index,
        last,
    );
    for (offset, take_lower) in [
        (6u32, true),
        (0, false),
        (8, true),
        (2, false),
        (0xa, true),
        (4, false),
    ] {
        let from_second = e.mem.u16(second + offset);
        let from_first = e.mem.u16(first + offset);
        let value = if take_lower {
            lower(from_first, from_second)
        } else {
            higher(from_first, from_second)
        };
        e.mem.set_u16(node + offset, value);
    }
}
