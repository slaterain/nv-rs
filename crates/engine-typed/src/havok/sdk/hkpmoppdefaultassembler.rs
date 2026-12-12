use engine_core::prelude::*;
fn generator_push(e: &mut Engine, generator: u32, byte: u8) {
    let at = e
        .mem
        .u32(generator + 0x10)
        .wrapping_sub(e.mem.u32(generator + 0xc))
        .wrapping_add(e.mem.u32(generator + 8))
        .wrapping_sub(1);
    e.mem.set_u8(at, byte);
    let used = e.mem.u32(generator + 0xc).wrapping_add(1);
    e.mem.set_u32(generator + 0xc, used);
    if used as i32 >= e.mem.i32(generator + 8) {
        e.call(GENERATOR_RESIZE, &args![generator]);
    }
}
const GENERATOR_RESIZE: u32 = 0x00e0_6490;
// Typed from 00e06780
pub fn pushing_a_byte_resizes_when_the_buffer_is_full(e: &mut Engine, this: Ptr, byte: u8) {
    generator_push(e, this.addr(), byte);
}
