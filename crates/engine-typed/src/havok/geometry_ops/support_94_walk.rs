use engine_core::prelude::*;
fn add_costs(e: &mut Engine, scheme: u32, size: u32, a: u32, b: u32) {
    add_to(e, scheme.wrapping_add(SCHEME_SIZE), size);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_A), a);
    add_to(e, scheme.wrapping_add(SCHEME_COUNT_B), b);
}
const SCHEME_COUNT_A: u32 = 0x08;
const SCHEME_COUNT_B: u32 = 0x0c;
const SCHEME_SIZE: u32 = 0x04;
fn add_to(e: &mut Engine, address: u32, amount: u32) {
    let value = e.mem.u32(address);
    e.mem.set_u32(address, value.wrapping_add(amount));
}
// Typed from 00d51760
pub fn walk(e: &mut Engine, commands: Ptr, info: Ptr) {
    let data = e.mem.u32(commands.addr());
    let size = e.mem.u32(commands.addr().wrapping_add(4));
    let end = data.wrapping_add(size.wrapping_mul(4));
    let mut cursor = data;
    if cursor >= end {
        return;
    }
    let info = info.addr();
    loop {
        let command = e.mem.u32(cursor);
        // (size, count a, count b) added, and the words the command takes.
        let (cost, words): (Option<(u32, u32, u32)>, u32) = match command {
            0 => return,
            3..=5 | 0x18 => (None, 2),
            6 | 0x11 | 0x12 => (Some((0x30, 1, 1)), 2),
            7 | 0xd => (Some((0x90, 3, 3)), 1),
            0xc => (Some((0x60, 2, 2)), 2),
            0xe => (Some((0x40, 1, 3)), 2),
            0xf => (Some((0x50, 1, 3)), 2),
            0x10 => (Some((0x40, 1, 1)), 2),
            0x13 => (Some((0x30, 1, 1)), 3),
            0x14 => (Some((0x30, 1, 2)), 2),
            0x15 => (Some((0x40, 1, 2)), 2),
            _ => (None, 1),
        };
        if let Some((size, a, b)) = cost {
            add_costs(e, info, size, a, b);
        }
        cursor = cursor.wrapping_add(4 * words);
        if cursor >= end {
            return;
        }
    }
}
