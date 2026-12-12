use engine_core::prelude::*;
const CRT_STRNCMP: u32 = 0x00ec_8a19;
const CRT_STRRCHR: u32 = 0x00ec_6e30;
// Typed from 00cb0fd0
pub fn the_runtime_wrappers_forward_their_words(
    e: &mut Engine,
    left: Ptr,
    right: Ptr,
    count: u32,
) -> i32 {
    e.call(CRT_STRNCMP, &args![left, right, count]).i32()
}

// Typed from 00cb1150
pub fn hk_string_str_rchr(e: &mut Engine, text: u32, character: u32) -> u32 {
    e.call(CRT_STRRCHR, &args![text, character]).u32()
}
