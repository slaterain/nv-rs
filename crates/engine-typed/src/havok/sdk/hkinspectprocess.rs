use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;

// Typed from 00ddb710
pub fn answers_zero_when_the_constructor_answers_null(e: &mut Engine, argument: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![0x30u32]).u32();
    e.mem.set_u16(block.wrapping_add(4), 0x30);
    let object = e.call(0x00dd_b600, &args![block, argument]).u32();
    if object == 0 {
        return 0;
    }
    object.wrapping_add(8)
}
