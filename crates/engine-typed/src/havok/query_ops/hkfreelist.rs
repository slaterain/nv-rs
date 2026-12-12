use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dd74b0
pub fn the_constructor_rounds_the_element_size_to_the_alignment(
    e: &mut Engine,
    this: Ptr,
    element_size: u32,
    alignment: u32,
    block_size: u32,
    allocator: u32,
) -> u32 {
    let base = this.addr();
    for offset in [0x00, 0x0c, 0x10, 0x20, 0x24, 0x28, 0x2c, 0x08] {
        e.mem.set_u32(base + offset, 0);
    }
    e.mem.set_u32(base + 0x14, block_size);
    e.mem.set_u32(base + 0x18, alignment);
    e.mem.set_u32(base + 0x30, allocator);
    let rounded = if element_size < alignment {
        alignment
    } else {
        element_size.wrapping_add(alignment).wrapping_sub(1) & !alignment.wrapping_sub(1)
    };
    e.mem.set_u32(base + 4, rounded);
    let first_offset = typed_call!(FAMILY,0x00dd_73d0, crate::havok::dispatch_ops::hkfreelist::the_offset_helper_adds_the_larger_of_0x10_and_the_second_word(e, 0xff0, alignment));
    e.mem.set_u32(base + 0x1c, first_offset);
    first_offset
}
