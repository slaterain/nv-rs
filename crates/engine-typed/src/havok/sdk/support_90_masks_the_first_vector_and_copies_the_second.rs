use engine_core::prelude::*;
const LANE_MASK: u32 = 0x010c_4c10;
fn read_words(e: &Engine, addr: u32) -> [u32; 4] {
    [0, 4, 8, 12].map(|offset| e.mem.u32(addr + offset))
}
fn write_words(e: &mut Engine, addr: u32, words: [u32; 4]) {
    for (i, word) in words.iter().enumerate() {
        e.mem.set_u32(
            addr + 4 * u32::try_from(i).expect("index fits in a game word"),
            *word,
        );
    }
}
// Typed from 00cf2280
pub fn masks_the_first_vector_and_copies_the_second(
    e: &mut Engine,
    this: Ptr,
    first: Ptr,
    second: Ptr,
) {
    let mask = read_words(e, LANE_MASK);
    let value = read_words(e, first.addr());
    write_words(e, this.addr(), [0, 1, 2, 3].map(|i| value[i] & mask[i]));
    let value = read_words(e, first.addr());
    let mask = read_words(e, LANE_MASK);
    write_words(
        e,
        this.addr() + 0x10,
        [0, 1, 2, 3].map(|i| value[i] & mask[i]),
    );
    let value = read_words(e, second.addr());
    write_words(e, this.addr() + 0x20, value);
    let value = read_words(e, second.addr());
    write_words(e, this.addr() + 0x30, value);
    write_words(e, this.addr() + 0x40, [0; 4]);
}
