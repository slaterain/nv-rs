use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00e01180
pub fn hkp_compressed_sampled_height_field_shape_scalar_deleting_destructor(
    e: &mut Engine,
    this: Ptr,
    flags: u8,
) -> Ptr {
    let base = this.addr();
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    let allocator = e.mem.u32(router + 0x10);
    let capacity = e.mem.u32(base + 0x68);
    e.mem.set_u32(base + 0x64, 0);
    if (capacity as i32) >= 0 {
        let data = e.mem.u32(base + 0x60);
        e.vcall(
            allocator,
            0x10,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(2)],
        );
    }
    e.mem.set_u32(base + 0x60, 0);
    e.mem.set_u32(base + 0x68, 0x8000_0000);
    typed_call!(
        FAMILY,
        0x00d2_4660,
        crate::havok::fields::object_reset_word_ov4(e, this)
    );
    if flags & 1 != 0 {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let size = u32::from(e.mem.u16(base + 4));
        e.vcall(allocator, 8, &args![this, size]);
    }
    this
}
