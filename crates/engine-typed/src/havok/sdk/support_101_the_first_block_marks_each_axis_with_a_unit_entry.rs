use engine_core::prelude::*;

// Typed from 00df06a0
pub fn the_first_block_marks_each_axis_with_a_unit_entry(
    e: &mut Engine,
    flags: Ptr,
    second: u32,
    block_a: Ptr,
    block_b: Ptr,
) {
    let first = e.mem.u8(flags.addr());
    if first == 0 {
        return;
    }
    let both = second.to_le_bytes()[0] != 0;
    for axis in 0..3u32 {
        let byte = if axis == 0 {
            first
        } else {
            e.mem.u8(flags.addr())
        };
        if byte & (3 << (2 * axis)) == 0 {
            continue;
        }
        let column = 0x60 + 4 * axis;
        for j in 0..6u32 {
            e.mem
                .set_f32(block_a.addr().wrapping_add(column + 0x10 * j), 0.0);
        }
        e.mem
            .set_f32(block_a.addr().wrapping_add(column + 0x10 * (3 + axis)), 1.0);
        if both {
            for j in 0..6u32 {
                e.mem
                    .set_f32(block_b.addr().wrapping_add(column + 0x10 * j), 0.0);
            }
        }
    }
}

// Typed from 00df0810
pub fn the_flag_entry_copy_picks_its_float_by_the_mode(
    e: &mut Engine,
    first: u32,
    second: u32,
    flags_base: Ptr,
    rows: Ptr,
) {
    let record = flags_base.addr().wrapping_add(first << 6);
    let row = rows.addr().wrapping_add(first << 5);
    let count = (second.to_le_bytes()[0]).wrapping_add(second.to_le_bytes()[0]) & 0x1f;
    let byte = e.mem.u8(record);
    let mode = if count >= 8 { 0 } else { (byte >> count) & 3 };
    let offset = if mode == 1 { 4 } else { 8 };
    let at = record
        .wrapping_add(second.wrapping_mul(5).wrapping_mul(4))
        .wrapping_add(offset);
    let value = x87_quiet_bits(e.mem.u32(at));
    e.mem.set_u32(
        row.wrapping_add(second.wrapping_mul(4)).wrapping_add(0x10),
        value,
    );
}
