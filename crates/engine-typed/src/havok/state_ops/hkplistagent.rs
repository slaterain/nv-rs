use crate::havok::FAMILY;
use engine_core::prelude::*;
use engine_core::typed_call;
// Typed from 00d368a0
pub fn hkp_list_agent_calc_content_statistics(
    e: &mut Engine,
    this: Ptr,
    collector: Ptr,
    _unused_1: u32,
) {
    let word = e.mem.u32(collector.addr() + 8);
    typed_call!(
        FAMILY,
        0x00d9_7250,
        crate::havok::sdk::hkpagentmachineutil::hkp_agent_machine_util_calc_1n_statistics(
            e,
            this.addr() + 0x10,
            word,
            collector.addr()
        )
    );
}
