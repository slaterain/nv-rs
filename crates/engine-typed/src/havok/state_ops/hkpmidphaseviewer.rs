use engine_core::prelude::*;
const PROCESS_ID: u32 = 0x0126_9024;
// Typed from 00d6a870
pub fn register_viewer_keeps_the_process_id_the_factory_returns(e: &mut Engine) -> u32 {
    e.global(PROCESS_ID)
}
