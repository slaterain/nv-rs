use engine_core::prelude::*;
const PROCESS_ID: u32 = 0x0126_901c;
// Typed from 00d69ab0
pub fn viewer_process_id(e: &mut Engine) -> u32 {
    e.global(PROCESS_ID)
}
