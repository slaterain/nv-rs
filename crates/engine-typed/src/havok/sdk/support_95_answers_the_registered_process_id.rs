use engine_core::prelude::*;
const MEMORY_VIEWER_PROCESS_ID: u32 = 0x0126_8fc8;
// Typed from 00d63420
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(MEMORY_VIEWER_PROCESS_ID)
}
