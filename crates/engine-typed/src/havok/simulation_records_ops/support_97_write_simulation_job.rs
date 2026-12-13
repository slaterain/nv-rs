use engine_core::prelude::*;
fn start_record(e: &mut Engine, out: u32, ty: u8, flag: u8, size: u16, source: u32) -> u32 {
    let record = out.wrapping_add(0x10);
    if record == 0 {
        return 0;
    }
    e.mem.set_u8(record, ty);
    e.mem.set_u8(record + 1, 0);
    e.mem.set_u8(record + 2, flag);
    e.mem.set_u16(record + 4, size);
    e.mem.set_u16(record + 6, 0xffff);
    let half = e.mem.u16(source.wrapping_add(0x10));
    e.mem.set_u16(record + 0x10, half);
    for offset in [0x14u32, 0x18, 0x1c] {
        let word = e.mem.u32(source.wrapping_add(offset));
        e.mem.set_u32(record + offset, word);
    }
    record
}
// Typed from 00d96870
pub fn write_simulation_job(e: &mut Engine, ecx: u32, edx: u32, edi: u32) -> u32 {
    let record = start_record(e, edi, 4, 1, 0x30, edx);
    if record != 0 {
        let word = e.mem.u32(ecx.wrapping_add(0x68));
        let second = e.mem.u32(ecx.wrapping_add(0x4c));
        e.mem.set_u32(record + 0x24, second);
        let flag = e.mem.u8(ecx.wrapping_add(0x58));
        e.mem.set_u32(record + 0x20, word);
        e.mem.set_u8(record + 0x28, flag);
    }
    let value = e.mem.u32(ecx.wrapping_add(0x6c));
    e.mem.set_u32(ecx, value);
    e.mem.set_u32(edi, 0);
    e.mem.set_u8(edi.wrapping_add(0x12), 1);
    value
}
