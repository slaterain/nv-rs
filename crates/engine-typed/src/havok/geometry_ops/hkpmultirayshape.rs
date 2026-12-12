use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const CLASS_RECORD: u32 = 0x0126_8910;
const NAME_RAYS: u32 = 0x010e_ba30;
// Typed from 00e3c620
pub fn hkp_multi_ray_shape_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_2: u32,
) {
    let t = this.addr();
    let capacity_word = e.mem.u32(t + 0x18);
    if (capacity_word as i32) >= 0 || e.mem.u8(collector.addr() + 0x10) != 0 {
        let data = e.mem.u32(t + 0x10);
        let bytes = (capacity_word & 0x3fff_ffff) << 5;
        let allocated = typed_call!(FAMILY,0x00d0_6f80, crate::havok::dispatch_ops::hkstatisticscollector::hk_statistics_collector_get_allocated_size(e, data, bytes));
        let data = e.mem.u32(t + 0x10);
        let used = e.mem.u32(t + 0x14) << 5;
        e.vcall(
            collector.addr(),
            0x14,
            &args![3u32, NAME_RAYS, data, used, allocated],
        );
    }
    typed_call!(
        FAMILY,
        0x00c9_0360,
        crate::havok::sdk::hkreferencedobject::calc_content_statistics(
            e,
            this,
            collector,
            Ptr::new(CLASS_RECORD)
        )
    );
}
