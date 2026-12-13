use engine_core::prelude::*;
const PROCESS_CREATE: u32 = 0x00d6_ad00;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_9028;
const PROCESS_NAME: u32 = 0x010c_65b0;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
// Typed from 00d6ad40
pub fn hkp_broadphase_viewer_register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, PROCESS_NAME, PROCESS_CREATE],
        )
        .u32();
    e.set_global(PROCESS_ID, id);
}
