use engine_core::prelude::*;
const PHANTOMS_CREATE: u32 = 0x00d6_6770;
const PHANTOMS_NAME: u32 = 0x010c_41a4;
const PHANTOMS_PROCESS_ID: u32 = 0x0126_8ff0;
const PROCESS_FACTORY: u32 = 0x0126_9cd0;
const REGISTER_PROCESS: u32 = 0x00dd_9380;
// Typed from 00d66af0
pub fn registers_the_phantoms_process_and_keeps_its_id(e: &mut Engine) {
    let factory: u32 = e.global(PROCESS_FACTORY);
    let id = e
        .call(
            REGISTER_PROCESS,
            &args![factory, PHANTOMS_NAME, PHANTOMS_CREATE],
        )
        .u32();
    e.set_global(PHANTOMS_PROCESS_ID, id);
}
