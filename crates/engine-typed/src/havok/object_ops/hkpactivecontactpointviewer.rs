use engine_core::prelude::*;
const REGISTER: u32 = 0x00dd_9380;
const REGISTRY: u32 = 0x0126_9cd0;
const VIEWER_CREATE: u32 = 0x00d6_8890;
const VIEWER_ID: u32 = 0x0126_900c;
const VIEWER_TAG: u32 = 0x010d_1fe0;
// Typed from 00d688d0
pub fn hkp_active_contact_point_viewer_register_viewer(e: &mut Engine) {
    let registry = e.mem.u32(REGISTRY);
    let id = e
        .call(REGISTER, &args![registry, VIEWER_TAG, VIEWER_CREATE])
        .u32();
    e.mem.set_u32(VIEWER_ID, id);
}
