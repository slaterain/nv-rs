use engine_core::prelude::*;
const CENTRE_OF_MASS_PROCESS_ID: u32 = 0x0126_9020;
// Typed from 00d6a1a0
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(CENTRE_OF_MASS_PROCESS_ID)
}
