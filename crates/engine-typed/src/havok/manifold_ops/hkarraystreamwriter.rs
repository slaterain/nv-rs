use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const NOT_OWNED: u32 = 0x8000_0000;
fn release_block_array(e: &mut Engine, track: u32) {
    let allocator = router_allocator(e);
    let flags = e.mem.u32(track + 0x10);
    e.mem.set_u32(track + 0xc, 0);
    if (flags as i32) >= 0 {
        let data = e.mem.u32(track + 8);
        e.vcall(
            allocator,
            0x10,
            &args![data, (flags & CAPACITY_MASK).wrapping_mul(4)],
        );
    }
}
const CAPACITY_MASK: u32 = 0x3fff_ffff;
fn router_allocator(e: &mut Engine) -> u32 {
    let router = typed_call!(FAMILY, 0x00c8_5750, crate::havok::agents::memory_router(e));
    e.mem.u32(router + 0x10)
}
// Typed from 00d46be0
pub fn destructor(e: &mut Engine, this: Ptr) {
    let t = this.addr();
    typed_call!(
        FAMILY,
        0x00d4_69e0,
        crate::havok::dispatch_ops::hkarraystreamwriter::memory_track_clear(e, this)
    );
    release_block_array(e, t);
    e.mem.set_u32(t + 0x10, NOT_OWNED);
    e.mem.set_u32(t + 8, 0);
}
