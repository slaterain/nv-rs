use engine_core::prelude::*;
const BASE_CALC_CONTENT_STATISTICS: u32 = 0x00d2_13e0;
const CLASS_RECORD: u32 = 0x0126_9198;
const DISPLAY_MESH_LABEL: u32 = 0x010e_c1c4;
fn report_stream(e: &mut Engine, collector: u32, array: u32) {
    let capacity = e.mem.u32(array + 8);
    if (capacity as i32) < 0 && e.mem.u8(collector + 0x10) == 0 {
        return;
    }
    let data = e.mem.u32(array);
    let allocated = e
        .call(
            GET_ALLOCATED_SIZE,
            &args![data, (capacity & 0x3fff_ffff).wrapping_mul(4)],
        )
        .u32();
    let data = e.mem.u32(array);
    let used = e.mem.u32(array + 4).wrapping_mul(4);
    e.vcall(
        collector,
        0x14,
        &args![3u32, STREAM_LABEL, data, used, allocated],
    );
}
const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;
const STREAM_LABEL: u32 = 0x010e_c1d0;
// Typed from 00e49410
pub fn calc_content_statistics(e: &mut Engine, this: Ptr, collector: Ptr, _unused_0: u32) {
    let (this, collector) = (this.addr(), collector.addr());
    for offset in [0x14, 0x20, 0x8] {
        let stream = e.mem.u32(this + 0x18);
        report_stream(e, collector, stream + offset);
    }
    let mesh = e.mem.u32(this + 0x1c);
    e.vcall(collector, 0xc, &args![DISPLAY_MESH_LABEL, mesh, 0u32]);
    e.call(
        BASE_CALC_CONTENT_STATISTICS,
        &args![this, collector, CLASS_RECORD],
    );
}
