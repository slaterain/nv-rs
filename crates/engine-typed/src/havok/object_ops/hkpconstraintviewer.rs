use engine_core::prelude::*;
const PROCESS_CREATE: u32 = 0x00d6_99c0;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const PROCESS_ID: u32 = 0x0126_901c;
const PROCESS_NAME: u32 = 0x010c_b200;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
// Typed from 00d69a00
pub fn register_viewer(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, PROCESS_NAME, PROCESS_CREATE],
        )
        .u32();
    e.set_global(PROCESS_ID, id);
}
