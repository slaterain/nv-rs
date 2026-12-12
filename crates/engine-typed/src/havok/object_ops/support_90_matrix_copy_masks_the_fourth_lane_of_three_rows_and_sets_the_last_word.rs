use engine_core::prelude::*;
fn copy_masked_matrix(e: &mut Engine, source: u32, destination: u32) {
    for row in 0..3 {
        for lane in 0..4 {
            let mask = e.mem.u32(ROW_MASK + 4 * lane);
            let word = e.mem.u32(source + 0x10 * row + 4 * lane);
            e.mem
                .set_u32(destination + 0x10 * row + 4 * lane, word & mask);
        }
    }
    for lane in 0..3 {
        let word = e.mem.u32(source + 0x30 + 4 * lane);
        e.mem.set_u32(destination + 0x30 + 4 * lane, word);
    }
    let last = e.mem.u32(LAST_ROW_CONSTANT + 12);
    e.mem.set_u32(destination + 0x3c, last);
}
const LAST_ROW_CONSTANT: u32 = 0x010c_7170;
const ROW_MASK: u32 = 0x010c_4c10;
// Typed from 00cb2050
pub fn matrix_copy_masks_the_fourth_lane_of_three_rows_and_sets_the_last_word(
    e: &mut Engine,
    this: Ptr,
    out: Ptr,
) {
    copy_masked_matrix(e, this.addr(), out.addr());
}

// Typed from 00cb20b0
pub fn matrix_copy_in_the_other_direction_is_the_same_copy(e: &mut Engine, this: Ptr, source: Ptr) {
    copy_masked_matrix(e, source.addr(), this.addr());
}
