use engine_core::prelude::*;
const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;
// Typed from 00d651e0
pub fn register_viewer_stores_the_process_tag(e: &mut Engine) -> u32 {
    e.global::<u32>(VIEWER_PROCESS_TAG)
}
