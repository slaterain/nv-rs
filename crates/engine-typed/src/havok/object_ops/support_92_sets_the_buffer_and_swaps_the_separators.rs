use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00d2b330
pub fn sets_the_buffer_and_swaps_the_separators(e: &mut Engine, source: u32, buffer: Ptr) -> u32 {
    e.call(0x00d6_1c10, &args![buffer, source]);
    typed_call!(FAMILY,0x00d6_1840, crate::havok::object_ops::support_94_replaces_the_first_or_every_match::replaces_the_first_or_every_match(e, buffer, 0x2fu8, 0x5cu8, 1u32));
    e.mem.u32(buffer.addr())
}
