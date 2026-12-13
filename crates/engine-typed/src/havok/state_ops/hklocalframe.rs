use engine_core::prelude::*;
fn copy_16(e: &mut Engine, destination: u32, source: u32) {
    for word in 0..4 {
        let value = e.mem.u32(source.wrapping_add(4 * word));
        e.mem.set_u32(destination.wrapping_add(4 * word), value);
    }
}
// Typed from 00df65b0
pub fn hk_simple_localframe_get_local_position(e: &mut Engine, this: Ptr, out: Ptr) {
    copy_16(e, out.addr(), this.addr() + 0x40);
}

// Typed from 00df67a0
pub fn hk_simple_localframe_get_local_transform(e: &mut Engine, this: Ptr, out: Ptr) {
    for column in 0..4 {
        copy_16(
            e,
            out.addr().wrapping_add(0x10 * column),
            this.addr() + 0x10 + 0x10 * column,
        );
    }
}
