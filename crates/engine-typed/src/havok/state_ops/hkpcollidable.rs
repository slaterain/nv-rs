use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d01ae0
pub fn hkp_collidable_bounding_volume_data_allocate(e: &mut Engine, this: Ptr, count: u32) {
    e.mem.set_u16(
        this.addr() + 0x20,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    e.mem.set_u16(
        this.addr() + 0x22,
        u16::from_le_bytes([count.to_le_bytes()[0], count.to_le_bytes()[1]]),
    );
    if count != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let entries = e
            .vcall(
                allocator,
                4,
                &args![
                    u32::from(u16::from_le_bytes([
                        count.to_le_bytes()[0],
                        count.to_le_bytes()[1]
                    ])) << 5
                ],
            )
            .u32();
        let rounded = (u32::from(e.mem.u16(this.addr() + 0x22)) + 3) & 0xffff_fffc;
        e.mem.set_u32(this.addr() + 0x24, entries);
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let words = e.vcall(allocator, 4, &args![rounded.wrapping_mul(4)]).u32();
        e.mem.set_u32(this.addr() + 0x28, words);
    }
}
