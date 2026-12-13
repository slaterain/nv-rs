use engine_core::prelude::*;
const FILL_FROM_SHAPE: u32 = 0x00cd_72a0;
// Typed from 00d390a0
pub fn clears_the_record_and_runs_the_fill(
    e: &mut Engine,
    input: u32,
    entry: u32,
    record: u32,
) -> u32 {
    let holder = e.mem.u32(input + 4);
    let base = e.mem.u32(holder);
    e.mem.set_u8(entry + 2, 0);
    e.mem.set_u16(record + 2, 0xffff);
    e.mem.set_u16(record, 0xffff);
    e.mem.set_u16(record + 4, 0xffff);
    e.call(FILL_FROM_SHAPE, &args![base + 0x20, record + 8]);
    record + 0x20
}
