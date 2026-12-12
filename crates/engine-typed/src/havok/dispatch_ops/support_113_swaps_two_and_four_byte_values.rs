use engine_core::prelude::*;
fn swap_bytes_at(e: &mut Engine, first: u32, second: u32) {
    let a = e.mem.u8(first);
    let b = e.mem.u8(second);
    e.mem.set_u8(first, b);
    e.mem.set_u8(second, a);
}
// Typed from 00e31510
pub fn swaps_two_and_four_byte_values(e: &mut Engine, size: u32, cursor: Ptr) {
    match size {
        2 => {
            let at = e.mem.u32(cursor.addr());
            swap_bytes_at(e, at, at.wrapping_add(1));
        }
        4 => {
            let at = e.mem.u32(cursor.addr());
            swap_bytes_at(e, at, at.wrapping_add(3));
            let at = e.mem.u32(cursor.addr());
            swap_bytes_at(e, at.wrapping_add(1), at.wrapping_add(2));
        }
        _ => {}
    }
    let at = e.mem.u32(cursor.addr());
    e.mem.set_u32(cursor.addr(), at.wrapping_add(size));
}
