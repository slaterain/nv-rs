use engine_core::prelude::*;
const INACTIVE_PROCESS_ID: u32 = 0x0126_9008;
// Typed from 00d68820
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(INACTIVE_PROCESS_ID)
}
