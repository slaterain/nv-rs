use engine_core::prelude::*;
fn chain_end(e: &Engine, start: u32) -> u32 {
    let mut link = start;
    loop {
        let next = e.mem.u32(link + 0xc);
        if next == 0 {
            return link;
        }
        link = next;
    }
}
// Typed from 00cbd700
pub fn a_record_copy_follows_the_chains(e: &mut Engine, source: u32, destination: u32) {
    for word in 0..8 {
        let value = e.mem.u32(source + 4 * word);
        e.mem.set_u32(destination + 4 * word, value);
    }
    let first = e.mem.u32(source + 0x20);
    let second = e.mem.u32(source + 0x24);
    let first_end = chain_end(e, first);
    e.mem.set_u32(destination + 0x20, first_end);
    let second_end = chain_end(e, second);
    e.mem.set_u32(destination + 0x48, second_end);
    let first_value = e.mem.u32(first + 4);
    e.mem.set_u32(destination + 0x24, first_value);
    let second_value = e.mem.u32(second + 4);
    e.mem.set_u32(destination + 0x4c, second_value);
    let mut length = 0u32;
    let mut link = e.mem.u32(second + 0xc);
    while link != 0 {
        link = e.mem.u32(link + 0xc);
        length += 1;
    }
    e.mem.set_u32(destination + 0x50 + length * 4, 0xffff_ffff);
    let mut node = second;
    for index in (0..length).rev() {
        let value = e.mem.u32(node + 4);
        e.mem.set_u32(destination + 0x50 + index * 4, value);
        node = e.mem.u32(node + 0xc);
    }
}
