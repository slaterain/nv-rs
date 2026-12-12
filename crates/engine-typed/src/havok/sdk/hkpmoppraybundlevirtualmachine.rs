use engine_core::prelude::*;
fn ld(e: &Engine, address: u32) -> Lanes {
    std::array::from_fn(|lane| {
        e.mem
            .u32(address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")))
    })
}
fn st(e: &mut Engine, address: u32, v: Lanes) {
    for (lane, word) in v.iter().enumerate() {
        e.mem.set_u32(
            address.wrapping_add(4 * u32::try_from(lane).expect("index fits in a game word")),
            *word,
        );
    }
}
type Lanes = [u32; 4];
// Typed from 00dd4a50
pub fn copies_of_the_state_and_the_block(e: &mut Engine, dest: u32, source: u32) {
    let first = ld(e, source);
    st(e, dest, first);
    let word = e.mem.u32(source + 0x10);
    e.mem.set_u32(dest + 0x10, word);
    let scale = ld(e, source + 0x20);
    st(e, dest + 0x20, scale);
    let word = e.mem.u32(source + 0x30);
    e.mem.set_u32(dest + 0x30, word);
    let word = e.mem.u32(source + 0x34);
    e.mem.set_u32(dest + 0x34, word);
}
