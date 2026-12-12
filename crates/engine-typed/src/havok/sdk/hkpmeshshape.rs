use engine_core::prelude::*;
const BASE_ARGUMENT: u32 = 0x0126_9198;
const BASE_CALC_STATISTICS: u32 = 0x00d2_13e0;
const BLOCK_QUERY: u32 = 0x00d0_6f80;
const ENTRY_SIZE: u32 = 0x38;
const SUBPART_ARRAY_NAME: u32 = 0x010d_7724;
// Typed from 00dcd140
pub fn hkp_mesh_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_1: u32,
) {
    let me = this.addr();
    let capacity = e.mem.u32(me + 0x3c);
    if (capacity as i32) >= 0 || e.mem.u8(collector.addr() + 0x10) != 0 {
        let data = e.mem.u32(me + 0x34);
        let capacity_bytes = (capacity & 0x3fff_ffff).wrapping_mul(ENTRY_SIZE);
        let word = e.call(BLOCK_QUERY, &args![data, capacity_bytes]).u32();
        let used = e.mem.u32(me + 0x38).wrapping_mul(ENTRY_SIZE);
        let data = e.mem.u32(me + 0x34);
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, SUBPART_ARRAY_NAME, data, used, word],
        );
    }
    e.call(BASE_CALC_STATISTICS, &args![this, collector, BASE_ARGUMENT]);
}
