use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const BSD_SOCKET_CONSTRUCTOR: u32 = 0x00da_30a0;
// Typed from 00d2b820
pub fn makes_a_socket_with_descriptor_minus_one(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e.vcall(allocator, 4, &args![0x24u32]).u32();
    e.mem.set_u16(block + 4, 0x24);
    e.call(BSD_SOCKET_CONSTRUCTOR, &args![block, 0xffff_ffffu32])
        .u32()
}
