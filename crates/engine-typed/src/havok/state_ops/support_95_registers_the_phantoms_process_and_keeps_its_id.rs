use engine_core::prelude::*;
const PHANTOMS_PROCESS_ID: u32 = 0x0126_8ff0;
// Typed from 00d66b10
pub fn registers_the_phantoms_process_and_keeps_its_id(e: &mut Engine) -> u32 {
    e.global(PHANTOMS_PROCESS_ID)
}
