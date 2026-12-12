use super::store_vec;
use engine_core::prelude::*;
const ADD_REFERENCE: u32 = 0x00c9_0510;
const REMOVE_REFERENCE: u32 = 0x00c9_05b0;
fn zero_matrix(e: &mut Engine, out: Ptr) {
    for row in [0, 0x10, 0x20] {
        store_vec(e, out.addr() + row, [0.0; 4]);
    }
}

// Typed from 00d1df70
pub fn hkp_keyframed_rigid_motion_set_stored_motion(e: &mut Engine, this: Ptr, stored: Ptr) {
    if stored.addr() != 0 {
        e.call(ADD_REFERENCE, &args![stored]);
    }
    let held = e.mem.u32(this.addr() + 0x118);
    if held != 0 {
        e.call(REMOVE_REFERENCE, &args![held]);
    }
    e.mem.set_u32(this.addr() + 0x118, stored.addr());
}

// Typed from 00d1e010
pub fn hkp_keyframed_rigid_motion_get_inertia_local(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}

// Typed from 00d1e030
pub fn hkp_keyframed_rigid_motion_get_inertia_world(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}

// Typed from 00d1e050
pub fn hkp_keyframed_rigid_motion_get_inertia_inv_local(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}

// Typed from 00d1e070
pub fn hkp_keyframed_rigid_motion_get_inertia_inv_world(e: &mut Engine, _this: Ptr, out: Ptr) {
    zero_matrix(e, out);
}
