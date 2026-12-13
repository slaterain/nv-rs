use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn allocate_sized_block(e: &mut Engine, size: u32) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router.wrapping_add(0x10));
    let block = e.vcall(allocator, 4, &args![size]).u32();
    e.mem.set_u16(
        block.wrapping_add(4),
        u16::from_le_bytes([size.to_le_bytes()[0], size.to_le_bytes()[1]]),
    );
    block
}
// Typed from 00db79c0
pub fn builds_the_object_and_constructs_its_member(e: &mut Engine) -> u32 {
    let object = allocate_sized_block(e, 0x20);
    e.mem.set_u16(object.wrapping_add(6), 1);
    e.mem.set_u32(object, 0x010c_f7d4);
    e.mem.set_u32(object.wrapping_add(8), 0x010c_f830);
    e.call(0x00d8_7790, &args![object.wrapping_add(0xc), 0u32]);
    e.mem.set_u32(object, 0x010c_f804);
    object
}
