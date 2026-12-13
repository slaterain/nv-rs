use engine_core::prelude::*;
const RECORD_TINY: u32 = 0x010c_9300;
// Typed from 00dced90
pub fn a_record_of_two_vectors_is_appended_and_its_first_word_tagged(
    e: &mut Engine,
    first: u32,
    second: u32,
    cursor: u32,
) {
    let at = e.mem.u32(cursor);
    let head = [0, 1, 2, 3].map(|i| e.mem.u32(first + 4 * i));
    for (i, word) in head.into_iter().enumerate() {
        e.mem.set_u32(
            at + 4 * u32::try_from(i).expect("index fits in a game word"),
            word,
        );
    }
    let value = e.mem.u32(at);
    let tail = [0, 1, 2, 3].map(|i| e.mem.u32(second + 4 * i));
    let tiny = e.mem.f64(RECORD_TINY);
    for (i, word) in tail.into_iter().enumerate() {
        e.mem.set_u32(
            at + 0x10 + 4 * u32::try_from(i).expect("index fits in a game word"),
            word,
        );
    }
    e.mem
        .set_u32(at, store_float(rounded(x87_load32(value) + tiny)));
    e.mem.set_u8(at, 0x19);
    e.mem.set_u32(cursor, at.wrapping_add(0x20));
}

/// Round each arithmetic result to the precision selected by the current thread.
fn rounded(v: f64) -> f64 {
    if crate::native::float_precision() {
        crate::native::round_to_24_bits(v)
    } else {
        v
    }
}

fn store_float(v: f64) -> u32 {
    crate::native::to_float(v).to_bits()
}
