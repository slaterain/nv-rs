use engine_core::prelude::*;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_8fbc;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
const WELDING_VIEWER_CREATOR: u32 = 0x00d6_2e20;
const WELDING_VIEWER_NAME: u32 = 0x010d_15e0;
// Typed from 00d62e60
pub fn hkp_welding_viewer_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let process = e
        .call(
            REGISTER_PROCESS,
            &args![factory, WELDING_VIEWER_NAME, WELDING_VIEWER_CREATOR],
        )
        .u32();
    e.set_global(PROCESS_ID, process);
}

// Typed from 00d62e80
pub fn returns_the_process_id(e: &mut Engine) -> u32 {
    e.global(PROCESS_ID)
}
