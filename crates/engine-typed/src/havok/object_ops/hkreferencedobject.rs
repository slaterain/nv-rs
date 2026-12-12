use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00c903e0
pub fn allocates_and_hands_the_block_to_the_constructor(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(block + 4, 0x30);
    typed_call!(FAMILY,0x00c9_0830, crate::havok::sdk::support_90_constructor_builds_the_section_and_sets_the_words::constructor_builds_the_section_and_sets_the_words(e, Ptr::new(block))).addr()
}
