use engine_core::prelude::*;
const REGISTERED_PROCESS_TAG: u32 = 0x0126_9cd8;
// Typed from 00ddc820
pub fn register_process_keeps_the_factory_answer_and_the_tag_getter_returns_it(
    e: &mut Engine,
) -> u32 {
    e.mem.u32(REGISTERED_PROCESS_TAG)
}
