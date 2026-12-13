use engine_core::prelude::*;
fn write_empty_accumulator(e: &mut Engine, at: u32) {
    e.mem.set_u32(at + 8, 0);
    e.mem.set_u8(at, 1);
    for offset in [0x30, 0x10, 0x20, 0x40, 0x50, 0x60, 0x70] {
        zero_vector(e, at + offset);
    }
}
fn zero_vector(e: &mut Engine, at: u32) {
    for word in 0..4 {
        e.mem.set_u32(at + 4 * word, 0);
    }
}
// Typed from 00d883c0
pub fn calc_buffer_offsets_for_solve(
    e: &mut Engine,
    state: Ptr,
    base: u32,
    _unused_1: u32,
    out: Ptr,
) -> u32 {
    let at = state.addr();
    let record = out.addr();
    e.mem.set_u32(record + 0x14, base);
    let count = e.mem.u32(at + 0x4c);
    e.mem.set_u32(record + 0x30, base);
    let accumulators_end = base.wrapping_add(count.wrapping_shl(7)).wrapping_add(0x90);
    // IMUL by 0x38e38e39, then SAR 5 and the sign correction: a signed division by 0x90.
    let product = i64::from(e.mem.u32(at + 0x1c) as i32) * 0x38e3_8e39;
    let high = (product >> 32) as i32;
    let shifted = high >> 5;
    let quotient = shifted.wrapping_add(((shifted as u32) >> 31) as i32);
    let rows = quotient.wrapping_mul(2).wrapping_add(8) as u32;
    let vector_words = rows.wrapping_mul(3).wrapping_add(e.mem.u32(at + 0x14));
    let rows_bytes = rows.wrapping_shl(4).wrapping_add(e.mem.u32(at + 0xc));
    e.mem.set_u32(record + 0x3c, accumulators_end);
    let first = e.mem.u32(record + 0x14);
    let aligned = vector_words.wrapping_mul(4).wrapping_add(0x17) & 0xffff_fff0;
    let schemas = accumulators_end.wrapping_add(rows_bytes).wrapping_add(0x10);
    let lanes = aligned.wrapping_sub(first).wrapping_add(schemas);
    e.mem.set_u32(record + 0x40, schemas);
    e.mem.set_u32(record + 0x18, lanes);
    if first != 0 {
        let start = e.mem.u32(record + 0x30);
        write_empty_accumulator(e, start);
        e.mem
            .set_u8(start.wrapping_add(count.wrapping_add(1).wrapping_shl(7)), 3);
    }
    lanes
}
