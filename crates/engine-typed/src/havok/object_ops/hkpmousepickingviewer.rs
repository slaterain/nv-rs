use engine_core::prelude::*;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_8ff8;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
const VIEWER_CREATOR: u32 = 0x00d6_6c50;
const VIEWER_NAME: u32 = 0x010d_1ca0;
// Typed from 00d66c90
pub fn hkp_mouse_picking_viewer_register_viewer(e: &mut Engine) {
    let factory = e.mem.u32(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, VIEWER_NAME, VIEWER_CREATOR],
        )
        .u32();
    e.mem.set_u32(PROCESS_ID, id);
}
