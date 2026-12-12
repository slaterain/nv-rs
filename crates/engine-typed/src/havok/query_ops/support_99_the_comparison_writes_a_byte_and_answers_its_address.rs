use engine_core::prelude::*;
fn compare_flags(a: f64, b: f64) -> u8 {
    if a.is_nan() || b.is_nan() {
        0x45
    } else if a > b {
        0
    } else if a < b {
        0x01
    } else {
        0x40
    }
}
// Typed from 00ddcda0
pub fn the_comparison_writes_a_byte_and_answers_its_address(
    e: &mut Engine,
    out: u32,
    a: u32,
    b: u32,
) -> u32 {
    let first = x87_load32(e.mem.u32(a + 8));
    let second = x87_load32(e.mem.u32(b + 8));
    let flags = compare_flags(second, first);
    e.mem.set_u8(out, u8::from(flags & 0x41 == 0));
    out
}
