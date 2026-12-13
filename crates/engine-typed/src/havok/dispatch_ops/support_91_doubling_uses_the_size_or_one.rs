use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
fn move_small_array(e: &mut Engine, array: Ptr, capacity: u32, element_size: u32) {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let block = e
        .vcall(allocator, 4, &args![capacity.wrapping_mul(element_size)])
        .u32();
    let data = e.mem.u32(array.addr());
    let size = u32::from(e.mem.u16(array.addr() + 4));
    e.call(
        MEM_COPY,
        &args![block, data, size.wrapping_mul(element_size)],
    );
    let old_capacity = u32::from(e.mem.u16(array.addr() + 6));
    if old_capacity & 0x8000 == 0 {
        let bytes = (old_capacity & 0x3fff).wrapping_mul(element_size);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        e.vcall(allocator, 8, &args![data, bytes]);
    }
    let flags = (e.mem.u16(array.addr() + 6) & 0x4000)
        | u16::from_le_bytes([capacity.to_le_bytes()[0], capacity.to_le_bytes()[1]]);
    e.mem.set_u32(array.addr(), block);
    e.mem.set_u16(array.addr() + 6, flags);
}
const MEM_COPY: u32 = 0x00ec_44d0;
// Typed from 00d06cb0
pub fn doubling_uses_the_size_or_one(e: &mut Engine, array: Ptr, element_size: u32) {
    let size = u32::from(e.mem.u16(array.addr() + 4));
    let capacity = if size == 0 { 1 } else { size + size };
    move_small_array(e, array, capacity, element_size);
}
