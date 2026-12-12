const SWEPT_LERP2: u32 = 0x00cf_1510;
use engine_core::prelude::*;
fn store_flipped(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane) ^ e.mem.u32(SIGN_MASK + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
const SIGN_MASK: u32 = 0x010c_4c00;
// Typed from 00da4920
pub fn hk_agent1n_machine_flip_input(e: &mut Engine, destination: Ptr, source: Ptr) {
    let (dst, src) = (destination.addr(), source.addr());
    let word = e.mem.u32(src + 4);
    e.mem.set_u32(dst, word);
    let word = e.mem.u32(src);
    e.mem.set_u32(dst + 4, word);
    let word = e.mem.u32(src + 0xc);
    e.mem.set_u32(dst + 0xc, word);
    let word = e.mem.u32(src + 0x10);
    e.mem.set_u32(dst + 0x10, word);
    store_flipped(e, src + 0x70, dst + 0x70);
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_21e0,
        crate::havok::maths::set_inverse(e, Ptr::new(dst + 0x20), Ptr::new(src + 0x20))
    );
}

// Typed from 00da49b0
pub fn hk_agent1n_machine_init_input_at_time(e: &mut Engine, source: Ptr, block: Ptr, output: Ptr) {
    let (src, block, out) = (source.addr(), block.addr(), output.addr());
    let first = e.mem.u32(e.mem.u32(src) + 8) + 0x40;
    let time = x87_quiet_bits(e.mem.u32(e.mem.u32(src + 0xc) + 0x50));
    e.call(SWEPT_LERP2, &args![first, time, block + 0x20]);
    let second = e.mem.u32(e.mem.u32(src + 4) + 8) + 0x40;
    let time = x87_quiet_bits(e.mem.u32(e.mem.u32(src + 0xc) + 0x50));
    e.call(SWEPT_LERP2, &args![second, time, block + 0x60]);
    e.mem.set_u32(out, block);
    let record = block.wrapping_add(0x10);
    e.mem.set_u32(out + 4, record);
    let word = e.mem.u32(src + 0x10);
    e.mem.set_u32(out + 0x10, word);
    let word = e.mem.u32(src + 0xc);
    e.mem.set_u32(out + 0xc, word);
    let body = e.mem.u32(src);
    let low = e.mem.u32(body + 4);
    let high = e.mem.u32(body);
    e.mem.set_u32(block, high);
    e.mem.set_u32(block + 4, low);
    let word = e.mem.u32(src);
    e.mem.set_u32(block + 0xc, word);
    e.mem.set_u32(block + 8, block + 0x20);
    if record != 0 {
        let word = e.mem.u32(src + 4);
        e.mem.set_u32(record + 0xc, word);
        e.mem.set_u32(record + 8, block + 0x60);
    }
    engine_core::typed_call!(
        crate::havok::FAMILY,
        0x00cb_22f0,
        crate::havok::maths::set_mul_inverse_mul(
            e,
            Ptr::new(out + 0x20),
            Ptr::new(block + 0x20),
            Ptr::new(block + 0x60)
        )
    );
}
