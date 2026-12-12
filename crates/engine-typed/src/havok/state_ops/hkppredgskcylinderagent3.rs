use engine_core::prelude::*;

// Typed from 00d40b90
pub fn calls_the_helper_with_its_words_before_masking(
    e: &mut Engine,
    bodies: u32,
    second: u32,
    result: u32,
) -> u32 {
    let answer = e.call(0x00d4_18d0, &args![bodies, second, result]).u32();
    let kept = e.mem.u8(result + 0xb) & 0xf0;
    e.mem.set_u8(result + 0xb, kept);
    let first_body = e.mem.u32(bodies);
    let first_shape = e.mem.u32(first_body);
    if e.mem.u32(first_shape + 0xc) == 2 {
        e.mem.set_u8(result + 0xb, kept | 0x5);
    }
    let second_body = e.mem.u32(bodies + 4);
    let second_shape = e.mem.u32(second_body);
    if e.mem.u32(second_shape + 0xc) == 2 {
        let flags = e.mem.u8(result + 0xb);
        e.mem.set_u8(result + 0xb, flags | 0xa);
    }
    answer
}
