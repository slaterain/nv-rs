use engine_core::prelude::*;

// Typed from 00d2caf0
pub fn copy_words_backward(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    if bytes < 4 {
        return;
    }
    let words = bytes >> 2;
    let delta = source.wrapping_sub(destination);
    let mut address = destination
        .wrapping_add(words.wrapping_mul(4))
        .wrapping_sub(4);
    for _ in 0..words {
        let word = e.mem.u32(address.wrapping_add(delta));
        e.mem.set_u32(address, word);
        address = address.wrapping_sub(4);
    }
}

// Typed from 00d2cb20
pub fn copy_halfwords_backward(e: &mut Engine, destination: u32, source: u32, bytes: u32) {
    if bytes < 2 {
        return;
    }
    let halves = bytes >> 1;
    let delta = source.wrapping_sub(destination);
    let mut address = destination
        .wrapping_add(halves.wrapping_mul(2))
        .wrapping_sub(2);
    for _ in 0..halves {
        let half = e.mem.u16(address.wrapping_add(delta));
        e.mem.set_u16(address, half);
        address = address.wrapping_sub(2);
    }
}
