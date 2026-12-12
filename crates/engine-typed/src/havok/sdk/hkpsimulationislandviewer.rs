use engine_core::prelude::*;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
const VIEWER_PROCESS_CREATOR: u32 = 0x00d6_5180;
const VIEWER_PROCESS_NAME: u32 = 0x010d_19d0;
const VIEWER_PROCESS_TAG: u32 = 0x0126_8fdc;
// Typed from 00d651c0
pub fn hkp_simulation_island_viewer_register_viewer(e: &mut Engine) {
    let factory = e.global::<u32>(PROCESS_FACTORY);
    let tag = e
        .call(
            REGISTER_PROCESS,
            &args![factory, VIEWER_PROCESS_NAME, VIEWER_PROCESS_CREATOR],
        )
        .u32();
    e.set_global(VIEWER_PROCESS_TAG, tag);
}
