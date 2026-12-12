use engine_core::prelude::*;
const PROCESS_CREATE: u32 = 0x00d6_87c0;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_9008;
const PROCESS_NAME: u32 = 0x010d_1f50;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
// Typed from 00d68800
pub fn hkp_inactive_contact_point_viewer_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, PROCESS_NAME, PROCESS_CREATE],
        )
        .u32();
    e.set_global(PROCESS_ID, id);
}
