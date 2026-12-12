use engine_core::prelude::*;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_9024;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
const VIEWER_CREATOR: u32 = 0x00d6_a810;
const VIEWER_NAME: u32 = 0x010d_22e0;
// Typed from 00d6a850
pub fn hkp_midphase_viewer_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, VIEWER_NAME, VIEWER_CREATOR],
        )
        .u32();
    e.set_global(PROCESS_ID, id);
}
