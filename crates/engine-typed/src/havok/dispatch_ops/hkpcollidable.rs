use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d01a80
pub fn hkp_collidable_bounding_volume_data_deallocate(e: &mut Engine, this: Ptr) {
    let entries = e.mem.u32(this.addr() + 0x24);
    let count = u32::from(e.mem.u16(this.addr() + 0x22));
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![entries, count << 5]);
    let count = u32::from(e.mem.u16(this.addr() + 0x22));
    let words = e.mem.u32(this.addr() + 0x28);
    let rounded = count.wrapping_add(3) & 0xffff_fffc;
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    e.vcall(allocator, 8, &args![words, rounded.wrapping_mul(4)]);
    e.mem.set_u32(this.addr() + 0x24, 0);
    e.mem.set_u32(this.addr() + 0x28, 0);
    e.mem.set_u16(this.addr() + 0x20, 0);
    e.mem.set_u16(this.addr() + 0x22, 0);
}
