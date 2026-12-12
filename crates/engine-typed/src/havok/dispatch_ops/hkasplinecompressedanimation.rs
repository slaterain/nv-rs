use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const ANIMATION_DESTRUCTOR: u32 = 0x00df_b720;
const VTABLE: u32 = 0x010d_e0ec;
// Typed from 00e345a0
pub fn hka_spline_compressed_animation_destructor(e: &mut Engine, this: Ptr) {
    let this = this.addr();
    e.mem.set_u32(this, VTABLE);
    for (data_at, size_at, flags_at, multiplier) in [
        (0x74, 0x78, 0x7c, 1u32),
        (0x68, 0x6c, 0x70, 4),
        (0x5c, 0x60, 0x64, 4),
        (0x50, 0x54, 0x58, 4),
        (0x44, 0x48, 0x4c, 4),
    ] {
        let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
        let allocator = e.mem.u32(router + 0x10);
        let flags = e.mem.u32(this + flags_at);
        e.mem.set_u32(this + size_at, 0);
        if flags & 0x8000_0000 == 0 {
            let data = e.mem.u32(this + data_at);
            let bytes = (flags & 0x3fff_ffff).wrapping_mul(multiplier);
            e.vcall(allocator, 0x10, &args![data, bytes]);
        }
        e.mem.set_u32(this + data_at, 0);
        e.mem.set_u32(this + flags_at, 0x8000_0000);
    }
    e.call(ANIMATION_DESTRUCTOR, &args![this]);
}
