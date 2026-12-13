use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const REGISTER_INSPECT: u32 = 0x00dd_b750;
// Typed from 00d61420
pub fn hk_process_register_util_register_all_common_processes(e: &mut Engine) -> u32 {
    typed_call!(
        FAMILY,
        0x00dd_cbc0,
        crate::havok::object_ops::hkdebugdisplayprocess::hk_debug_display_process_register_process(
            e
        )
    );
    typed_call!(
        FAMILY,
        0x00dd_c1a0,
        crate::havok::object_ops::hkstatisticsprocess::hk_statistics_process_register_process(e)
    );
    e.call(REGISTER_INSPECT, &args![]).u32()
}
