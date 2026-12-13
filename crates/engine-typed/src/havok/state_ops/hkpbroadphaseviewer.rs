use engine_core::prelude::*;
const PROCESS_ID: u32 = 0x0126_9028;
// Typed from 00d6ad60
pub fn register_viewer_stores_the_process_id_and_it_can_be_read_back(e: &mut Engine) -> u32 {
    e.global(PROCESS_ID)
}
