use engine_core::prelude::*;

// Typed from 00cd5400
pub fn largest_element_above_the_diagonal(
    e: &mut Engine,
    matrix: Ptr,
    column_out: Ptr,
    row_out: Ptr,
) {
    let mut maximum = 0.0f32.to_bits();
    for row in 0..3i32 {
        let mut consider = |e: &mut Engine, column: u32| {
            let element = e.mem.u32(matrix.addr() + 0x10 * column + 4 * row as u32);
            let absolute_bits = x87_quiet_bits(element) & 0x7fff_ffff;
            let absolute = x87_load32(absolute_bits);
            if x87_load32(maximum) <= absolute {
                e.mem.set_u32(row_out.addr(), row as u32);
                maximum = absolute_bits;
                e.mem.set_u32(column_out.addr(), column);
            }
        };
        if row < 0 {
            consider(e, 0);
        }
        if row < 1 {
            consider(e, 1);
        }
        if row < 2 {
            consider(e, 2);
        }
    }
}
