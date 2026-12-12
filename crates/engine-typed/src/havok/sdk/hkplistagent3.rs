use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
const STATISTICS_NAME: u32 = 0x010d_50a8;
// Typed from 00da6de0
pub fn hk_list_agent3_calc_statistics(
    e: &mut Engine,
    _unused_1: u32,
    first: u32,
    second: u32,
    collector: Ptr,
) {
    e.vcall(collector.addr(), 0x18, &args![STATISTICS_NAME]);
    typed_call!(
        FAMILY,
        0x00d9_7250,
        crate::havok::sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_1n_statistics(
            e,
            first,
            second,
            collector.addr()
        )
    );
    e.vcall(collector.addr(), 0x1c, &args![]);
}
