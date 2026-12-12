use engine_core::prelude::*;
const ALLOCATE: u32 = 0x0040_1000;
const HEIGHT_FIELD_VTABLE: u32 = 0x010c_fb34;
fn copy_vec(e: &mut Engine, from: u32, to: u32) {
    for lane in 0..4 {
        let word = e.mem.u32(from + 4 * lane);
        e.mem.set_u32(to + 4 * lane, word);
    }
}
// Typed from 00d49750
pub fn constructor_copies_the_source_and_samples_its_heights(
    e: &mut Engine,
    this: Ptr,
    source: Ptr,
) -> Ptr {
    let object = this.addr();
    let src = source.addr();
    e.mem.set_u16(object + 6, 1);
    e.mem.set_u32(object + 8, 0);
    e.mem.set_u32(object + 0xc, 0xd);
    e.mem.set_u32(object, HEIGHT_FIELD_VTABLE);
    e.mem.set_u8(object + 0x1d, 0);
    let columns = e.mem.u32(src + 0x10);
    e.mem.set_u32(object + 0x10, columns);
    let rows = e.mem.u32(src + 0x14);
    e.mem.set_u32(object + 0x14, rows);
    let flag = e.with_stack(4, |e, byte| {
        let byte = byte.addr();
        e.vcall(src, 0x38, &args![byte]);
        e.mem.u8(byte)
    });
    e.mem.set_u8(object + 0x64, flag);
    let spacing = x87_quiet_bits(e.mem.u32(src + 0x18));
    e.mem.set_u32(object + 0x18, spacing);
    let samples = rows.wrapping_mul(columns);
    for offset in [0x20, 0x30, 0x40, 0x50] {
        copy_vec(e, src + offset, object + offset);
    }
    let bytes = u64::from(samples) * 4;
    let request = if bytes >> 32 != 0 {
        0xffff_ffff
    } else {
        u32::from_le_bytes(bytes.to_le_bytes()[..4].try_into().unwrap())
    };
    let storage = e.call(ALLOCATE, &args![request]).u32();
    e.mem.set_u32(object + 0x60, storage);
    e.mem.set_u8(object + 0x70, 1);
    let mut row = 0u32;
    if (e.mem.u32(object + 0x14) as i32) > 0 {
        loop {
            let mut column = 0u32;
            if (e.mem.u32(object + 0x10) as i32) > 0 {
                loop {
                    let height = e.vcall(src, 0x34, &args![column, row]).f32();
                    let index = e
                        .mem
                        .u32(object + 0x10)
                        .wrapping_mul(row)
                        .wrapping_add(column);
                    column = column.wrapping_add(1);
                    let base = e.mem.u32(object + 0x60);
                    e.mem
                        .set_f32(base.wrapping_add(index.wrapping_mul(4)), height);
                    if column as i32 >= e.mem.u32(object + 0x10) as i32 {
                        break;
                    }
                }
            }
            row = row.wrapping_add(1);
            if row as i32 >= e.mem.u32(object + 0x14) as i32 {
                break;
            }
        }
    }
    this
}
