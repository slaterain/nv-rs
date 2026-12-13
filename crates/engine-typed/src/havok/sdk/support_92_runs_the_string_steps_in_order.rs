use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d2b360
pub fn runs_the_string_steps_in_order(e: &mut Engine, text: u32, buffer: u32) -> u32 {
    e.call(0x00d6_1c10, &args![buffer, text]);
    e.call(0x00d6_1840, &args![buffer, 0x5cu32, 0x2fu32, 1u32]);
    e.call(
        0x00d6_2190,
        &args![buffer, 0x010c_e598u32, 0x0106_3cbcu32, 1u32],
    );
    if typed_call!(FAMILY,0x00d6_1560, crate::havok::sdk::support_94_answers_minus_one_when_the_search_finds_nothing::tells_whether_the_other_string_starts_the_text(e, Ptr::new(buffer), 0x010c_e594u32)) != 0 {
        typed_call!(FAMILY,0x00d6_17d0, crate::havok::sdk::support_94_answers_minus_one_when_the_search_finds_nothing::removes_bytes_from_the_front(e, Ptr::new(buffer), 2u32 as i32));
    }
    e.mem.u32(buffer)
}
