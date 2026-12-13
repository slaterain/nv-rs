use engine_core::prelude::*;
const SORT_RANGE: u32 = 0x00c8_52c0;
// Typed from 00c855f0
pub fn sorts_the_whole_range_only_from_two_elements(e: &mut Engine, this: Ptr) {
    let base = this.addr();
    let count = e.mem.i32(base + 0x14);
    if count > 1 {
        let data = e.mem.u32(base + 0x10);
        e.call(
            SORT_RANGE,
            &args![data, 0u32, count.wrapping_sub(1), base & 0xffff_ff00],
        );
    }
}
