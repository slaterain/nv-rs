use engine_core::prelude::*;
const CONVEX_VTABLE: u32 = 0x010d_80e8;
fn reset_transform(e: &mut Engine, this: u32) {
    for row in [0x10, 0x20, 0x30, 0x40] {
        for lane in 0..4 {
            e.mem.set_u32(this + row + 4 * lane, 0);
        }
    }
    for diagonal in [0x10, 0x24, 0x38] {
        e.mem.set_f32(this + diagonal, 1.0);
    }
}
// Typed from 00de1d20
pub fn hk_display_convex_constructor(e: &mut Engine, this: Ptr, geometry: Ptr) -> Ptr {
    let me = this.addr();
    e.mem.set_u32(me + 0x50, 6);
    e.mem.set_u16(me + 6, 1);
    reset_transform(e, me);
    e.mem.set_u32(me, CONVEX_VTABLE);
    e.mem.set_u32(me + 8, geometry.addr());
    this
}
