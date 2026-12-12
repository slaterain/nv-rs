use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00dda850
pub fn classify_shape_list(e: &mut Engine, shape: u32) -> i32 {
    match e.mem.u32(shape + 0x50) {
        1 | 5 => 0x35,
        2 | 7 => 0x29,
        3 => 0x19,
        4 => 0x25,
        6 => {
            let lists = e.mem.u32(shape + 8);
            typed_call!(FAMILY,0x00dd_a830, crate::havok::group_ops::support_99_the_two_lists_are_written_as_vectors_then_as_three_words::the_sizes_depend_on_the_type(e, lists)).wrapping_add(0x1d)
        }
        8 | 9 => 0x41,
        _ => 1,
    }
}
