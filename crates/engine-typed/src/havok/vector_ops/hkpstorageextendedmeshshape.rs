use engine_core::prelude::*;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d4abf0
pub fn the_subpart_header_copy_skips_the_middle_words(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let (dest, src) = (this.addr(), source.addr());
    for offset in [
        0u32, 4, 8, 0xc, 0x10, 0x14, 0x18, 0x1c, 0x20, 0x40, 0x44, 0x4c, 0x50,
    ] {
        let word = e.mem.u32(src + offset);
        e.mem.set_u32(dest + offset, word);
    }
    copy_vec(e, src + 0x30, dest + 0x30);
    for offset in [0x48, 0x49] {
        let byte = e.mem.u8(src + offset);
        e.mem.set_u8(dest + offset, byte);
    }
    this
}
