use engine_core::prelude::*;
const VEHICLE_VIEWER_PROCESS_ID: u32 = 0x0126_8fcc;
// Typed from 00d63dc0
pub fn answers_the_registered_process_id(e: &mut Engine) -> u32 {
    e.global(VEHICLE_VIEWER_PROCESS_ID)
}
