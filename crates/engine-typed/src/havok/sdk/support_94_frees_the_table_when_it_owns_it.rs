use engine_core::prelude::*;

// Typed from 00d5f640
pub fn frees_the_table_when_it_owns_it(e: &mut Engine, this: Ptr, allocator: u32) {
    let me = this.addr();
    e.call(0x00dc_3980, &args![this]);
    if e.mem.u32(me + 4) & 0x8000_0000 == 0 {
        let mask = e.mem.u32(me + 8);
        let table = e.mem.u32(me);
        e.vcall(allocator, 8, &args![table, mask.wrapping_add(1) << 4]);
    }
}
