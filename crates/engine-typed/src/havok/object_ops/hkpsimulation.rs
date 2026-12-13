use engine_core::prelude::*;
const INVALIDATE_TIM_IN_AGENT: u32 = 0x00cf_dbe0;
// Typed from 00cf87a0
pub fn invalidates_the_time_of_impact_of_the_entry(
    e: &mut Engine,
    _this: u32,
    entry: u32,
    info: u32,
    _unused_output: u32,
) {
    e.call(INVALIDATE_TIM_IN_AGENT, &args![entry, info]);
}
